//! Native master execution: run a configured agent command locally.
//!
//! This is the default backend for `1agent master run` when no Workshop prefix
//! is requested. The agent contract is the same as the Workshop adapter: the
//! profile's `runtime_command` is invoked with the task appended as the final
//! argument, in the work item's workspace.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use sha2::{Digest, Sha256};

use crate::master::{AgentProfile, ExecutionStatus, WorkItem};
use crate::master_coordination::{ExecutionReceipt, ExecutionTarget};
use crate::master_workshop::{MasterExecutionPort, WorkshopAdapterError, agent_task};

pub const LOCAL_MASTER_BACKEND: &str = "local";

const MAX_CAPTURE_BYTES: usize = 1024 * 1024;
const MAX_ERROR_CHARS: usize = 4_000;
const POLL_INTERVAL: Duration = Duration::from_millis(50);

#[derive(Debug, Clone, Default)]
pub struct LocalMasterAdapter {
    profiles: Vec<AgentProfile>,
}

impl LocalMasterAdapter {
    pub fn new(profiles: Vec<AgentProfile>) -> Self {
        Self { profiles }
    }

    pub fn merge_profiles(
        &self,
        configured: &[AgentProfile],
    ) -> Result<Vec<AgentProfile>, WorkshopAdapterError> {
        if configured.is_empty() {
            Ok(self.profiles.clone())
        } else {
            Ok(configured.to_vec())
        }
    }
}

impl MasterExecutionPort for LocalMasterAdapter {
    fn discover_agents(&self) -> Result<Vec<AgentProfile>, WorkshopAdapterError> {
        Ok(self.profiles.clone())
    }

    fn dispatch(
        &self,
        item: &WorkItem,
        profile: &AgentProfile,
        lease_generation: u64,
        idempotency_key: &str,
        now_unix_ms: u128,
    ) -> Result<ExecutionReceipt, WorkshopAdapterError> {
        if profile.runtime_command.is_empty() {
            return Err(WorkshopAdapterError::MissingRuntimeCommand(
                profile.agent_id.clone(),
            ));
        }
        if !item.workspace.is_dir() {
            return Err(WorkshopAdapterError::Spawn {
                command: profile.runtime_command[0].clone(),
                message: format!("workspace is not a directory: {}", item.workspace.display()),
            });
        }
        let task = agent_task(item);
        let temp = std::env::temp_dir();
        let suffix = uuid::Uuid::new_v4().simple().to_string();
        let stdout_path = temp.join(format!("1agent-master-{suffix}.out"));
        let stderr_path = temp.join(format!("1agent-master-{suffix}.err"));
        let stdout =
            std::fs::File::create(&stdout_path).map_err(|error| WorkshopAdapterError::Spawn {
                command: profile.runtime_command[0].clone(),
                message: format!("cannot create stdout capture: {error}"),
            })?;
        let stderr =
            std::fs::File::create(&stderr_path).map_err(|error| WorkshopAdapterError::Spawn {
                command: profile.runtime_command[0].clone(),
                message: format!("cannot create stderr capture: {error}"),
            })?;
        let mut command = Command::new(&profile.runtime_command[0]);
        command
            .args(&profile.runtime_command[1..])
            .arg(&task)
            .current_dir(&item.workspace)
            .stdin(Stdio::null())
            .stdout(Stdio::from(stdout))
            .stderr(Stdio::from(stderr));
        let mut child = command.spawn().map_err(|error| {
            let _ = std::fs::remove_file(&stdout_path);
            let _ = std::fs::remove_file(&stderr_path);
            WorkshopAdapterError::Spawn {
                command: profile.runtime_command[0].clone(),
                message: error.to_string(),
            }
        })?;
        let pid = child.id();
        let deadline = (item.budget.timeout_ms > 0)
            .then(|| Instant::now() + Duration::from_millis(item.budget.timeout_ms));
        let mut timed_out = false;
        let status = loop {
            match child.try_wait() {
                Ok(Some(status)) => break Some(status),
                Ok(None) => {
                    if deadline.is_some_and(|deadline| Instant::now() >= deadline) {
                        let _ = child.kill();
                        let _ = child.wait();
                        timed_out = true;
                        break None;
                    }
                    std::thread::sleep(POLL_INTERVAL);
                }
                Err(error) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    let _ = std::fs::remove_file(&stdout_path);
                    let _ = std::fs::remove_file(&stderr_path);
                    return Err(WorkshopAdapterError::Command {
                        command: profile.runtime_command[0].clone(),
                        exit: -1,
                        message: format!("cannot wait for agent: {error}"),
                    });
                }
            }
        };
        let stdout_bytes = read_bounded(&stdout_path).unwrap_or_default();
        let stderr_bytes = read_bounded(&stderr_path).unwrap_or_default();
        let _ = std::fs::remove_file(&stdout_path);
        let _ = std::fs::remove_file(&stderr_path);

        let exit_code = status.and_then(|status| status.code());
        let (status, error) = if timed_out {
            (
                ExecutionStatus::TimedOut,
                Some(format!(
                    "agent exceeded its {}ms budget",
                    item.budget.timeout_ms
                )),
            )
        } else if status.is_some_and(|status| status.success()) {
            (ExecutionStatus::Completed, None)
        } else {
            let message = String::from_utf8_lossy(&stderr_bytes);
            let message = message.trim();
            (
                ExecutionStatus::Failed,
                Some(if message.is_empty() {
                    format!(
                        "agent exited with {}",
                        exit_code.map_or_else(|| "a signal".into(), |code| code.to_string())
                    )
                } else {
                    message.chars().take(MAX_ERROR_CHARS).collect()
                }),
            )
        };
        Ok(ExecutionReceipt {
            task_id: item.id.clone(),
            agent_id: profile.agent_id.clone(),
            lease_generation,
            idempotency_key: idempotency_key.into(),
            execution_target: ExecutionTarget {
                session_id: None,
                pane_id: None,
                job_id: Some(format!("local-{pid}")),
            },
            status,
            exit_code,
            artifacts: expected_artifacts(item),
            result_digest: (!stdout_bytes.is_empty())
                .then(|| hex::encode(Sha256::digest(&stdout_bytes))),
            error,
            started_unix_ms: now_unix_ms,
            finished_unix_ms: now_unix_ms,
        })
    }
}

fn read_bounded(path: &Path) -> std::io::Result<Vec<u8>> {
    let file = std::fs::File::open(path)?;
    let mut bytes = Vec::new();
    file.take(MAX_CAPTURE_BYTES as u64)
        .read_to_end(&mut bytes)?;
    Ok(bytes)
}

fn expected_artifacts(item: &WorkItem) -> Vec<String> {
    let Ok(root) = item.workspace.canonicalize() else {
        return Vec::new();
    };
    item.expected_artifacts
        .iter()
        .filter_map(|artifact| {
            let path = PathBuf::from(artifact);
            let path = if path.is_absolute() {
                path
            } else {
                item.workspace.join(path)
            };
            let canonical = path.canonicalize().ok()?;
            (canonical.starts_with(&root) && canonical.is_file())
                .then(|| canonical.display().to_string())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{PermissionSet, RiskLevel};
    use crate::master::{AgentAvailability, WorkBudget, WorkItemStatus};

    fn profile(command: &[&str]) -> AgentProfile {
        AgentProfile {
            agent_id: "local".into(),
            runtime: "local".into(),
            display_name: Some("Local".into()),
            capabilities: vec!["rust".into()],
            tools: vec!["shell".into()],
            runtime_command: command.iter().map(|part| part.to_string()).collect(),
            permissions: PermissionSet {
                allow_write: true,
                ..PermissionSet::default()
            },
            availability: AgentAvailability::Idle,
            current_load: 0,
            observed_success_permille: None,
            observed_runs: 0,
            cost_micros: None,
            max_risk: RiskLevel::Low,
        }
    }

    fn item(workspace: &Path) -> WorkItem {
        WorkItem {
            id: "T1".into(),
            title: "Local task".into(),
            objective: "Write out.txt".into(),
            dependencies: Vec::new(),
            required_capabilities: vec!["rust".into()],
            required_tools: vec!["shell".into()],
            permissions: PermissionSet {
                allow_write: true,
                ..PermissionSet::default()
            },
            acceptance_criteria: vec!["out.txt exists".into()],
            expected_artifacts: vec!["out.txt".into()],
            workspace: workspace.to_path_buf(),
            budget: WorkBudget {
                timeout_ms: 5_000,
                ..WorkBudget::default()
            },
            deadline_unix_ms: None,
            risk: RiskLevel::Low,
            status: WorkItemStatus::Ready,
        }
    }

    #[test]
    fn local_dispatch_runs_the_command_and_collects_expected_artifacts() {
        let workspace = tempfile::tempdir().unwrap();
        let profile = profile(&["sh", "-c", "printf digest; printf done > out.txt"]);
        let adapter = LocalMasterAdapter::new(vec![profile.clone()]);
        let receipt = adapter
            .dispatch(&item(workspace.path()), &profile, 1, "key", 10)
            .unwrap();
        assert_eq!(receipt.status, ExecutionStatus::Completed);
        assert_eq!(receipt.exit_code, Some(0));
        assert!(
            receipt
                .artifacts
                .iter()
                .any(|path| path.ends_with("out.txt"))
        );
        assert!(workspace.path().join("out.txt").is_file());
        assert!(receipt.result_digest.is_some());
    }

    #[test]
    fn local_dispatch_reports_stderr_and_exit_code_on_failure() {
        let workspace = tempfile::tempdir().unwrap();
        let profile = profile(&["sh", "-c", "printf boom >&2; exit 3"]);
        let adapter = LocalMasterAdapter::new(vec![profile.clone()]);
        let receipt = adapter
            .dispatch(&item(workspace.path()), &profile, 1, "key", 10)
            .unwrap();
        assert_eq!(receipt.status, ExecutionStatus::Failed);
        assert_eq!(receipt.exit_code, Some(3));
        assert!(receipt.error.unwrap().contains("boom"));
        assert!(receipt.artifacts.is_empty());
    }

    #[test]
    fn local_dispatch_times_out_and_kills_the_agent() {
        let workspace = tempfile::tempdir().unwrap();
        let profile = profile(&["sh", "-c", "sleep 5"]);
        let adapter = LocalMasterAdapter::new(vec![profile.clone()]);
        let mut item = item(workspace.path());
        item.budget.timeout_ms = 100;
        let receipt = adapter.dispatch(&item, &profile, 1, "key", 10).unwrap();
        assert_eq!(receipt.status, ExecutionStatus::TimedOut);
        assert!(receipt.error.unwrap().contains("100ms budget"));
    }

    #[test]
    fn local_dispatch_requires_a_runtime_command() {
        let workspace = tempfile::tempdir().unwrap();
        let profile = profile(&[]);
        let adapter = LocalMasterAdapter::new(vec![profile.clone()]);
        let error = adapter
            .dispatch(&item(workspace.path()), &profile, 1, "key", 10)
            .unwrap_err();
        assert!(matches!(
            error,
            WorkshopAdapterError::MissingRuntimeCommand(_)
        ));
    }
}

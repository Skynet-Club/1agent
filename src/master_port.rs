//! Master execution port shared by the native backend.

use crate::master::{AgentProfile, WorkItem};

const MAX_AGENT_TASK_CHARS: usize = 8_000;

pub trait MasterExecutionPort {
    fn discover_agents(&self) -> Result<Vec<AgentProfile>, MasterExecutionError>;

    fn dispatch(
        &self,
        item: &WorkItem,
        profile: &AgentProfile,
        lease_generation: u64,
        idempotency_key: &str,
        now_unix_ms: u128,
    ) -> Result<crate::master_coordination::ExecutionReceipt, MasterExecutionError>;
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum MasterExecutionError {
    #[error("failed to start {command}: {message}")]
    Spawn { command: String, message: String },
    #[error("{command} exceeded its timeout")]
    Timeout { command: String },
    #[error("{command} failed with exit {exit}: {message}")]
    Command {
        command: String,
        exit: i32,
        message: String,
    },
    #[error("configured runtime command is empty for Agent '{0}'")]
    MissingRuntimeCommand(String),
    #[error("invalid Agent capability profile: {0}")]
    InvalidProfiles(String),
    #[error("invalid request: {0}")]
    InvalidRequest(String),
}

pub fn load_agent_profiles(
    path: &std::path::Path,
) -> Result<Vec<AgentProfile>, MasterExecutionError> {
    let bytes = std::fs::read(path).map_err(|error| MasterExecutionError::Spawn {
        command: path.display().to_string(),
        message: error.to_string(),
    })?;
    serde_json::from_slice(&bytes)
        .map_err(|error| MasterExecutionError::InvalidProfiles(error.to_string()))
}

pub(crate) fn agent_task(item: &WorkItem) -> String {
    truncate_utf8(
        &format!(
            "{}: {}. Progress protocol: print [1A:AWAITING_INPUT] followed by the question \
             when human input is required; print [1A:RUNNING] after work resumes; print \
             [1A:BLOCKED] followed by the reason when no safe progress is possible.",
            item.title, item.objective
        ),
        MAX_AGENT_TASK_CHARS,
    )
}

fn truncate_utf8(value: &str, max_bytes: usize) -> String {
    let mut end = 0;
    for character in value.chars() {
        let next = end + character.len_utf8();
        if next > max_bytes {
            break;
        }
        end = next;
    }
    value[..end].to_string()
}

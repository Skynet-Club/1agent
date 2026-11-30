//! Native master execution must run a configured agent without Workshop.

use serde_json::json;
use std::process::Command;
use tempfile::tempdir;

#[test]
fn master_run_dispatches_a_local_agent_without_workshop() {
    let root = tempdir().unwrap();
    let workspace = root.path().join("workspace");
    std::fs::create_dir_all(&workspace).unwrap();
    let plan = json!({
        "schema_version": 1,
        "plan_id": "plan-native",
        "goal_id": "goal-native",
        "version": 1,
        "summary": "native master test",
        "work_items": [{
            "id": "T1",
            "title": "Native task",
            "objective": "Write out.txt",
            "dependencies": [],
            "required_capabilities": ["rust"],
            "required_tools": ["shell"],
            "permissions": {
                "read_roots": [workspace.display().to_string()],
                "allow_network": false,
                "allow_write": true
            },
            "acceptance_criteria": ["out.txt exists"],
            "expected_artifacts": ["out.txt"],
            "workspace": workspace.display().to_string(),
            "budget": {"max_steps": 6, "timeout_ms": 120000, "max_tool_calls": 8},
            "deadline_unix_ms": null,
            "risk": "low",
            "status": "pending"
        }],
        "max_parallel": 1,
        "approved": false
    });
    let agents = json!([{
        "agent_id": "agent-1",
        "runtime": "local",
        "display_name": "Local",
        "capabilities": ["rust"],
        "tools": ["shell"],
        "runtime_command": ["sh", "-c", "printf native-master > out.txt"],
        "permissions": {
            "read_roots": [workspace.display().to_string()],
            "allow_network": false,
            "allow_write": true
        },
        "availability": "idle",
        "current_load": 0,
        "observed_success_permille": 900,
        "cost_micros": 10,
        "max_risk": "low"
    }]);
    let plan_path = root.path().join("plan.json");
    let agents_path = root.path().join("agents.json");
    let state_root = root.path().join("state");
    std::fs::write(&plan_path, serde_json::to_vec_pretty(&plan).unwrap()).unwrap();
    std::fs::write(&agents_path, serde_json::to_vec_pretty(&agents).unwrap()).unwrap();

    let binary = env!("CARGO_BIN_EXE_first-principles-agent");
    for args in [
        vec![
            "master",
            "init",
            "--plan",
            plan_path.to_str().unwrap(),
            "--agents",
            agents_path.to_str().unwrap(),
            "--state-root",
            state_root.to_str().unwrap(),
            "--trace-id",
            "trace-native",
        ],
        vec![
            "master",
            "approve",
            "--state-root",
            state_root.to_str().unwrap(),
            "--trace-id",
            "trace-native",
        ],
    ] {
        let output = Command::new(binary)
            .args(args)
            .env("PATH", "/usr/bin:/bin")
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "stderr: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    let output = Command::new(binary)
        .args([
            "master",
            "run",
            "--state-root",
            state_root.to_str().unwrap(),
            "--trace-id",
            "trace-native",
            "--runtime-profiles",
            agents_path.to_str().unwrap(),
        ])
        .env("PATH", "/usr/bin:/bin")
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success(),
        "stdout: {stdout}\nstderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(stdout.contains("T1"), "{stdout}");
    assert!(stdout.contains("Completed"), "{stdout}");
    assert!(workspace.join("out.txt").is_file());
    assert_eq!(
        std::fs::read_to_string(workspace.join("out.txt")).unwrap(),
        "native-master"
    );
}

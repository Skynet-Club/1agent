use std::process::Command;

use first_principles_agent::{ContextGraph, GoalStore, TaskGraphService};

#[test]
fn context_cli_renders_goal_and_commitment_nodes() {
    let workspace = tempfile::tempdir().unwrap();
    let goal_journal = workspace.path().join("goal-journal.jsonl");
    let task_graph = workspace.path().join("task-graph.jsonl");

    {
        let mut goals = GoalStore::open(&goal_journal).unwrap();
        goals
            .with_graph_mut(|graph| {
                graph.create_goal("goal-1", "owner-1", "ship 1Agent", None, 10)?;
                graph.add_commitment("commit-1", "goal-1", "finish release gate", None, 11)
            })
            .unwrap();
    }
    TaskGraphService::open(&task_graph).unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_first-principles-agent"))
        .args([
            "context",
            "--goal-journal",
            goal_journal.to_str().unwrap(),
            "--task-graph",
            task_graph.to_str().unwrap(),
            "--json",
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let graph: ContextGraph = serde_json::from_slice(&output.stdout).unwrap();
    assert!(graph.node("goal:goal-1").is_some());
    assert!(graph.node("commitment:commit-1").is_some());
    assert!(
        graph
            .edges
            .iter()
            .any(|edge| edge.from == "goal:goal-1" && edge.relation == "has_commitment")
    );

    let explain = Command::new(env!("CARGO_BIN_EXE_first-principles-agent"))
        .args([
            "context",
            "--goal-journal",
            goal_journal.to_str().unwrap(),
            "--task-graph",
            task_graph.to_str().unwrap(),
            "--explain",
            "commitment:commit-1",
        ])
        .output()
        .unwrap();
    assert!(
        explain.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&explain.stderr)
    );
    let text = String::from_utf8_lossy(&explain.stdout);
    assert!(text.contains("commitment:commit-1"));
    assert!(text.contains("goal:goal-1"));
}

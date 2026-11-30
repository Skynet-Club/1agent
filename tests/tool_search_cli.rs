use std::process::Command;

fn search(query: &str) -> serde_json::Value {
    let bin = env!("CARGO_BIN_EXE_first-principles-agent");
    let output = Command::new(bin)
        .args(["tools", "--query", query, "--json"])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn tool_search_ranks_name_and_description_matches() {
    let read = search("read");
    let hits = read.as_array().unwrap();
    assert!(!hits.is_empty());
    let names = hits
        .iter()
        .filter_map(|hit| hit["spec"]["name"].as_str())
        .collect::<Vec<_>>();
    assert!(names.contains(&"read_file"));
    assert!(names.contains(&"read_document"));
    assert!(
        matches!(
            hits[0]["spec"]["name"].as_str(),
            Some("read_file" | "read_document")
        ),
        "unexpected first read hit: {}",
        hits[0]["spec"]["name"]
    );
    assert!(hits.iter().any(|hit| hit["spec"]["name"] == "browser_read"));
    assert!(hits.iter().all(|hit| hit["spec"]["name"] != "write_file"));

    let shell = search("shell");
    assert!(
        matches!(
            shell[0]["spec"]["name"].as_str(),
            Some("bash" | "terminal_exec")
        ),
        "unexpected first shell hit: {}",
        shell[0]["spec"]["name"]
    );
    assert!(
        shell
            .as_array()
            .unwrap()
            .iter()
            .any(|hit| hit["spec"]["name"] == "bash")
    );
    assert!(search("zzz").as_array().unwrap().is_empty());
}

#[test]
fn tool_search_human_output_contains_score() {
    let bin = env!("CARGO_BIN_EXE_first-principles-agent");
    let output = Command::new(bin)
        .args(["tools", "--query", "read"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("read_file"));
    assert!(text.contains("score="));
}

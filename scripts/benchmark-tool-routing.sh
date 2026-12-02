#!/usr/bin/env bash
set -euo pipefail

BIN="${ONEAGENT_BIN:-$HOME/.local/bin/1agent}"
BASE="${1:-$(mktemp -d /tmp/tool-routing.XXXXXX)}"
mkdir -p "$BASE/home" "$BASE/ws"
pass=0
fail=0

run_case() {
  local name="$1" task="$2" expected="$3"
  local dir="$BASE/$name"
  mkdir -p "$dir"
  local start end ms
  start=$(date +%s%3N)
  ONEAGENT_HOME="$BASE/home" "$BIN" run --lite --provider mock --task "$task" \
    --read-root "$BASE/ws" --journal-dir "$dir/journal" --json > "$dir/out.json" 2> "$dir/err" || true
  end=$(date +%s%3N); ms=$((end-start))
  python3 - "$name" "$task" "$expected" "$dir/out.json" "$ms" <<'PY'
import json, sys
name, task, expected, out, ms = sys.argv[1:]
expected = expected.split(",") if expected else []
try:
    result = json.load(open(out))
    mode, tools = "?", []
    for line in open(result["journal_path"]):
        event = json.loads(line)["event"]
        if event["type"] == "interaction_mode_selected":
            mode = event["data"]["decision"]["mode"]
        if event["type"] == "tool_capabilities_advertised":
            tools = event["data"]["snapshot"]["tools"]
    ok = tools == expected
    print(f"{'PASS' if ok else 'FAIL'} {name} mode={mode} tools={tools} expected={expected} {ms}ms")
    raise SystemExit(0 if ok else 1)
except SystemExit:
    raise
except Exception as exc:
    print(f"FAIL {name} error={exc}")
    raise SystemExit(1)
PY
}

set +e
run_case chat "你好，介绍一下你自己" ""; [ $? -eq 0 ] && pass=$((pass+1)) || fail=$((fail+1))
run_case url "看一下 http://www.moe.gov.cn/example.html 并分析" "browser_read,fetch_url"; [ $? -eq 0 ] && pass=$((pass+1)) || fail=$((fail+1))
run_case document "读一下 /tmp/report.pdf 并总结" "read_document"; [ $? -eq 0 ] && pass=$((pass+1)) || fail=$((fail+1))
run_case search "搜索一下 2026 教育部人工智能素养框架最新解读" "fetch_url,web_search"; [ $? -eq 0 ] && pass=$((pass+1)) || fail=$((fail+1))
run_case code "修复 counter.rs 里的 off-by-one，然后运行测试" "bash,edit_file,read_file,write_file"; [ $? -eq 0 ] && pass=$((pass+1)) || fail=$((fail+1))
run_case ambiguous "优化一下" ""; [ $? -eq 0 ] && pass=$((pass+1)) || fail=$((fail+1))
set -e

echo "tool routing: $pass passed, $fail failed"
test "$fail" -eq 0

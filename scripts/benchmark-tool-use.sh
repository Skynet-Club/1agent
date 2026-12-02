#!/usr/bin/env bash
set -euo pipefail

BIN="${ONEAGENT_BIN:-$HOME/.local/bin/1agent}"
CONFIG="${ONEAGENT_CONFIG:-$HOME/.1a/config.json}"
BASE="${1:-$(mktemp -d /tmp/tool-use.XXXXXX)}"
mkdir -p "$BASE/ws" "$BASE/journal"
pass=0; fail=0

make_docx() {
  python3 - "$1" <<'PY'
import sys, zipfile
path=sys.argv[1]
doc='''<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body>
<w:p><w:r><w:t>Tool benchmark marker: MARKER-TOOL-DOC. 本文件用于验证文档读取工具。</w:t></w:r></w:p>
</w:body></w:document>'''
with zipfile.ZipFile(path,'w') as z:
    z.writestr('[Content_Types].xml','''<?xml version="1.0"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>''')
    z.writestr('_rels/.rels','''<?xml version="1.0"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>''')
    z.writestr('word/document.xml',doc)
PY
}

run_case() {
  local name="$1" task="$2" expect="$3" tool_expect="$4"
  local dir="$BASE/$name"; mkdir -p "$dir"
  local start end ms
  start=$(date +%s%3N)
  "$BIN" run --lite --config "$CONFIG" --task "$task" --read-root "$BASE/ws" \
    --journal-dir "$dir/journal" --max-steps 20 --max-tool-calls 40 --timeout-seconds 300 --json \
    > "$dir/out.json" 2> "$dir/err" || true
  end=$(date +%s%3N); ms=$((end-start))
  python3 - "$name" "$expect" "$tool_expect" "$dir/out.json" "$ms" <<'PY'
import json, sys
name, expect, tool_expect, out, ms = sys.argv[1:]
try:
    d=json.load(open(out)); answer=d['answer']['conclusion']; tools=[]
    for line in open(d['journal_path']):
        e=json.loads(line)['event']
        if e['type']=='tool_observed':
            tools.append(e['data']['observation']['tool'])
    ok = expect in answer and (not tool_expect or tool_expect in tools)
    print(f"{'PASS' if ok else 'FAIL'} {name} stop={d['stop_reason']} status={d['answer']['status']} tools={tools} {ms}ms")
    raise SystemExit(0 if ok else 1)
except SystemExit: raise
except Exception as exc:
    print(f"FAIL {name} error={exc}")
    raise SystemExit(1)
PY
}

make_docx "$BASE/ws/policy.docx"
printf '3\n5\n7\n' > "$BASE/ws/nums.txt"

set +e
run_case document "读一下 $BASE/ws/policy.docx 并回答文件里的标记" "MARKER-TOOL-DOC" "read_document"; [ $? -eq 0 ] && pass=$((pass+1)) || fail=$((fail+1))
run_case shell "读取 $BASE/ws/nums.txt 的数字并求和，然后运行命令确认结果" "15" "bash"; [ $? -eq 0 ] && pass=$((pass+1)) || fail=$((fail+1))
run_case chat "只回复 TOOL-CHAT-OK" "TOOL-CHAT-OK" ""; [ $? -eq 0 ] && pass=$((pass+1)) || fail=$((fail+1))
set -e
echo "tool use: $pass passed, $fail failed"
test "$fail" -eq 0

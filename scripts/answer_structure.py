#!/usr/bin/env python3
"""Readability-first structure scorecard for answer text.

Usage:
  python3 scripts/answer_structure.py answer.txt [answer2.txt ...] [--question TEXT] [--json]
  python3 scripts/answer_structure.py --self-test

It measures structure, not word count: headings, tables, bullets, numbered
steps, code blocks, callouts and questions, plus a wall-of-text penalty.
"""

import argparse
import json
import re
import sys
from pathlib import Path

COMPARISON_MARKERS = (
    "对比", "比较", "区别", "选型", "取舍", "利弊", "优缺点",
    " vs ", "versus", "compare",
)
CODE_MARKERS = (
    "代码", "示例", "例子", "写一个", "实现一个", "程序", "脚本", "函数", "demo",
)
CALLOUT_RE = re.compile(
    r"(\*\*(前提|风险|下一步|注意|不要|结论|建议)\*\*|⚠️|注意：|前提：|风险：|下一步：)"
)
QUESTION_RE = re.compile(r"([?？]\s*$|需要你确认|请提供|请贴|请告诉我|你希望|哪一种)")
TABLE_SEPARATOR_RE = re.compile(r"^\|?[\s:|-]+\|?$")


def analyze(text: str, question: str = "") -> dict:
    lines = text.splitlines()
    in_code = False
    code_blocks = 0
    headings = table_rows = bullets = steps = callouts = questions = 0
    paragraphs: list[str] = []
    current: list[str] = []

    for line in lines:
        stripped = line.strip()
        if stripped.startswith("```"):
            in_code = not in_code
            if in_code:
                code_blocks += 1
            continue
        if in_code:
            continue
        if stripped.startswith("#"):
            headings += 1
        if stripped.count("|") >= 2 and not TABLE_SEPARATOR_RE.match(stripped):
            table_rows += 1
        if re.match(r"^[-*+]\s+", stripped):
            bullets += 1
        if re.match(r"^\d+\.\s+", stripped):
            steps += 1
        if CALLOUT_RE.search(stripped):
            callouts += 1
        if QUESTION_RE.search(stripped):
            questions += 1
        structural = (
            not stripped
            or stripped.startswith(("#", "- ", "* ", "+ ", "|"))
            or re.match(r"^\d+\.\s+", stripped)
        )
        if structural:
            if current:
                paragraphs.append(" ".join(current))
                current = []
        else:
            current.append(stripped)
    if current:
        paragraphs.append(" ".join(current))

    longest_paragraph = max((len(p) for p in paragraphs), default=0)
    lower_question = question.lower()
    comparison = any(marker in question for marker in COMPARISON_MARKERS) or "compare" in lower_question
    code_question = any(marker in lower_question for marker in CODE_MARKERS)
    chars = len(text)

    flags: list[str] = []
    if longest_paragraph > 400:
        flags.append("wall_of_text")
    if chars > 800 and headings + table_rows + bullets + steps + code_blocks == 0:
        flags.append("long_without_structure")
    if comparison and table_rows < 2 and bullets < 3:
        flags.append("comparison_without_structure")
    if code_question and code_blocks == 0 and chars > 300:
        flags.append("code_question_without_example")

    score = 100
    for flag, penalty in (
        ("wall_of_text", 25),
        ("long_without_structure", 25),
        ("comparison_without_structure", 25),
        ("code_question_without_example", 15),
    ):
        if flag in flags:
            score -= penalty
    score = max(0, min(100, score))

    return {
        "chars": chars,
        "headings": headings,
        "table_rows": table_rows,
        "bullets": bullets,
        "steps": steps,
        "code_blocks": code_blocks,
        "callouts": callouts,
        "questions": questions,
        "paragraphs": len(paragraphs),
        "longest_paragraph": longest_paragraph,
        "structure_points": headings + table_rows + bullets + steps + code_blocks + callouts,
        "score": score,
        "flags": flags,
    }


def self_test() -> None:
    simple = analyze("Rust 用所有权管理内存。")
    assert simple["flags"] == [] and simple["score"] == 100, simple

    wall = analyze("word " * 200)
    assert "wall_of_text" in wall["flags"], wall

    table = analyze(
        "| 维度 | A | B |\n|---|---|---|\n| 速度 | 快 | 慢 |\n\n**风险**：数据出境。",
        question="对比 A 和 B",
    )
    assert table["table_rows"] == 2, table
    assert "comparison_without_structure" not in table["flags"], table
    assert table["callouts"] == 1, table

    bad = analyze("这是一段很长的比较。\n\n" + "没有结构的文字。" * 120, question="对比 A 和 B")
    assert "comparison_without_structure" in bad["flags"], bad
    assert "long_without_structure" in bad["flags"], bad

    code = analyze("```rust\nfn main() {}\n```\n\n先编译再运行。", question="给一个 Rust 示例")
    assert code["code_blocks"] == 1, code
    assert "code_question_without_example" not in code["flags"], code

    print("self-test passed")


def render(name: str, report: dict) -> str:
    flags = ",".join(report["flags"]) or "ok"
    return (
        f"{name}\t{report['chars']}\t{report['headings']}\t{report['table_rows']}\t"
        f"{report['bullets']}\t{report['steps']}\t{report['code_blocks']}\t"
        f"{report['callouts']}\t{report['questions']}\t{report['longest_paragraph']}\t"
        f"{report['paragraphs']}\t{report['structure_points']}\t{report['score']}\t{flags}"
    )


def main() -> int:
    parser = argparse.ArgumentParser(description="Measure answer structure, not word count.")
    parser.add_argument("files", nargs="*", help="UTF-8 answer files")
    parser.add_argument("--question", default="", help="optional question text for coverage checks")
    parser.add_argument("--json", action="store_true", help="emit JSON")
    parser.add_argument("--self-test", action="store_true", help="run the built-in checks")
    args = parser.parse_args()

    if args.self_test:
        self_test()
        return 0
    if not args.files:
        parser.print_usage(sys.stderr)
        return 2

    reports = []
    for path in args.files:
        text = Path(path).read_text(encoding="utf-8")
        report = analyze(text, args.question)
        report["file"] = path
        reports.append(report)

    if args.json:
        print(json.dumps(reports, ensure_ascii=False, indent=2))
    else:
        print(
            "file\tchars\thead\ttable\tbullets\tsteps\tcode\tcallouts\tquestions\t"
            "longest\tparas\tpoints\tscore\tflags"
        )
        for report in reports:
            print(render(report["file"], report))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

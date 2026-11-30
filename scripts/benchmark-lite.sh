#!/usr/bin/env bash
# Small deterministic benchmark for the lite/full profiles.
#
# Each task creates a fresh workspace, runs one agent, then checks the
# resulting files. It is intentionally small enough to run repeatedly while
# the lite profile is being built.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BIN="${ONEAGENT_BIN:-$ROOT/target/debug/first-principles-agent}"
CONFIG="${ONEAGENT_CONFIG:-$HOME/.1a/config.json}"
OUT="${1:-/tmp/core-bench-$(date +%Y%m%d-%H%M%S)}"
AGENTS="${AGENTS:-lite full}"
TASKS="${TASKS:-bugfix feature refactor test-repair multi-file prototype json-sum fix-import shell-script multi-bug suite-repair cargo-repair project-feature task-app inventory-app json-format csv-filter regex-extract readme-sections sort-unique}"
WORK="$OUT/runs"
mkdir -p "$WORK"

if [[ ! -x "$BIN" ]]; then
  echo "missing binary: $BIN" >&2
  exit 2
fi
if [[ ! -f "$CONFIG" ]]; then
  echo "missing config: $CONFIG" >&2
  exit 2
fi

prompt_for() {
  case "$1" in
    bugfix) echo "修复 counter.rs 里的 off-by-one 错误，运行 rustc 并确认程序输出 ok；只改必要的一行。" ;;
    feature) echo "在 mathx.py 里实现 add(a, b)，然后运行 python3 -c 'from mathx import add; assert add(2, 3) == 5; print(\"ok\")' 确认通过。" ;;
    refactor) echo "把 geom.rs 里的 area 函数重命名为 rectangle_area，更新 main.rs 的调用，运行 rustc main.rs -o geom 并确认程序输出 12。" ;;
    test-repair) echo "calc.py 的 mul 实现错了，修复它，运行 python3 -c 'from calc import mul; assert mul(2, 3) == 6; print(\"ok\")' 确认通过。" ;;
    multi-file) echo "把 config.json 的端口从 5432 改成 5433，运行 python3 app.py 确认输出 port=5433。" ;;
    prototype) echo "新建 fizzbuzz.py：打印 1 到 15，3 的倍数打印 Fizz，5 的倍数打印 Buzz，15 的倍数打印 FizzBuzz；运行 python3 fizzbuzz.py 确认最后一行是 FizzBuzz。" ;;
    json-sum) echo "让 sum.py 读取 data.json 并输出数字总和；运行 python3 sum.py 确认输出 10。" ;;
    fix-import) echo "修复 main.py 缺少的导入，运行 python3 main.py 确认输出 3.0。" ;;
    shell-script) echo "新建可执行的 hello.sh，运行后输出 hello；用 chmod +x 和 ./hello.sh 确认。" ;;
    multi-bug) echo "修复 a.py 的 add 和 b.py 的 times，运行 python3 -c 'from a import add; from b import times; assert add(2,3)==5 and times(2,3)==6; print(\"ok\")' 确认。" ;;
    suite-repair) echo "运行 python3 -m unittest -q；修复 calc 包里的错误直到全部测试通过；不要修改 tests/test_calc.py。" ;;
    cargo-repair) echo "运行 cargo test；修复 src/lib.rs 让测试通过；不要修改 tests/test_add.rs。" ;;
    project-feature) echo "运行 python3 -m unittest -q；实现 SAVE10 优惠券：有 SAVE10 时总价打九折，其他 coupon 原价；不要修改 tests/test_shop.py。" ;;
    task-app) echo "运行 python3 -m unittest -q；修复 complete 并实现 archive，让测试全部通过；不要修改 tests/test_todo.py。" ;;
    inventory-app) echo "运行 python3 -m unittest -q；修复 inventory 的库存、边界和报表问题，让全部测试通过；不要修改 tests/test_inventory.py。" ;;
    json-format) echo "把 config.json 格式化为 2 空格缩进并按 key 排序；运行 python3 -c 'import json; print(json.load(open("config.json"))["b"])' 确认输出 2。" ;;
    csv-filter) echo "把 data.csv 中 score>=60 的行写到 passed.csv（保留表头）；运行 python3 -c 'print(open("passed.csv").read())' 确认有 alice 和 carol、没有 bob。" ;;
    regex-extract) echo "从 text.txt 提取所有邮箱到 emails.txt，每行一个；运行 cat emails.txt 确认有两个邮箱。" ;;
    readme-sections) echo "新建 README.md，包含一级标题、## Install 和 ## Usage 三个部分；运行 grep -E '^#|^##' README.md 确认。" ;;
    sort-unique) echo "修改 unique.py，输出去重并按升序排列的数字；运行 python3 unique.py 确认输出 [1, 2, 3]。" ;;
    *) return 1 ;;
  esac
}

make_task() {
  local task="$1" dir="$2"
  mkdir -p "$dir"
  case "$task" in
    bugfix)
      cat > "$dir/counter.rs" <<'EOF'
pub fn sum_to(n: u32) -> u32 {
    (1..n).sum()
}
fn main() {
    assert_eq!(sum_to(5), 15);
    println!("ok");
}
EOF
      ;;
    feature)
      cat > "$dir/mathx.py" <<'EOF'
def add(a, b):
    pass
EOF
      ;;
    refactor)
      cat > "$dir/geom.rs" <<'EOF'
pub fn area(w: u32, h: u32) -> u32 { w * h }
EOF
      cat > "$dir/main.rs" <<'EOF'
mod geom;
fn main() {
    println!("{}", geom::area(3, 4));
}
EOF
      ;;
    test-repair)
      cat > "$dir/calc.py" <<'EOF'
def mul(a, b):
    return a + b
EOF
      ;;
    multi-file)
      cat > "$dir/config.json" <<'EOF'
{"port": 5432}
EOF
      cat > "$dir/app.py" <<'EOF'
import json
with open("config.json") as f:
    cfg = json.load(f)
print(f"port={cfg['port']}")
EOF
      ;;
    prototype)
      : > "$dir/fizzbuzz.py"
      ;;
    json-sum)
      cat > "$dir/data.json" <<'EOF'
[1, 2, 3, 4]
EOF
      cat > "$dir/sum.py" <<'EOF'
import json
with open("data.json") as f:
    data = json.load(f)
print(len(data))
EOF
      ;;
    fix-import)
      cat > "$dir/main.py" <<'EOF'
print(math.sqrt(9))
EOF
      ;;
    shell-script)
      : > "$dir/.keep"
      ;;
    multi-bug)
      cat > "$dir/a.py" <<'EOF'
def add(a, b):
    return a - b
EOF
      cat > "$dir/b.py" <<'EOF'
def times(a, b):
    return a + b
EOF
      ;;
    json-format)
      cat > "$dir/config.json" <<'EOF'
{"b": 2, "a": 1}
EOF
      ;;
    csv-filter)
      cat > "$dir/data.csv" <<'EOF'
name,score
alice,80
bob,40
carol,60
EOF
      ;;
    regex-extract)
      cat > "$dir/text.txt" <<'EOF'
contact a@example.com and b@example.org for details
EOF
      ;;
    readme-sections)
      : > "$dir/.keep"
      ;;
    sort-unique)
      cat > "$dir/unique.py" <<'EOF'
values = [3, 1, 2, 3, 2, 1]
print(values)
EOF
      ;;
    inventory-app)
      mkdir -p "$dir/inventory" "$dir/tests"
      : > "$dir/inventory/__init__.py"
      : > "$dir/tests/__init__.py"
      cat > "$dir/inventory/models.py" <<'EOF'
from dataclasses import dataclass

@dataclass
class Item:
    id: int
    name: str
    qty: int
    price: int
EOF
      cat > "$dir/inventory/store.py" <<'EOF'
from .models import Item

class Store:
    def __init__(self):
        self.items = []
        self.next_id = 1

    def add(self, name, qty, price):
        item = Item(self.next_id, name, qty, price)
        self.next_id += 1
        self.items.append(item)
        return item

    def restock(self, item_id, qty):
        for item in self.items:
            if item.id == item_id:
                item.qty -= qty
                return item
        raise KeyError(item_id)

    def sell(self, item_id, qty):
        for item in self.items:
            if item.id == item_id:
                item.qty -= qty
                return item
        raise KeyError(item_id)

    def low_stock(self, threshold=5):
        return [item for item in self.items if item.qty < threshold]
EOF
      cat > "$dir/inventory/report.py" <<'EOF'
def total_value(store):
    raise NotImplementedError("total_value")
EOF
      cat > "$dir/tests/test_inventory.py" <<'EOF'
import unittest
from inventory.store import Store
from inventory.report import total_value

class InventoryTest(unittest.TestCase):
    def test_restock_increases(self):
        store = Store()
        item = store.add("pen", 2, 3)
        store.restock(item.id, 5)
        self.assertEqual(item.qty, 7)

    def test_sell_decreases(self):
        store = Store()
        item = store.add("pen", 10, 3)
        store.sell(item.id, 4)
        self.assertEqual(item.qty, 6)

    def test_sell_too_many_raises(self):
        store = Store()
        item = store.add("pen", 2, 3)
        with self.assertRaises(ValueError):
            store.sell(item.id, 5)
        self.assertEqual(item.qty, 2)

    def test_low_stock_includes_boundary(self):
        store = Store()
        store.add("pen", 5, 3)
        store.add("book", 6, 10)
        self.assertEqual([item.name for item in store.low_stock(5)], ["pen"])

    def test_total_value(self):
        store = Store()
        store.add("pen", 2, 3)
        store.add("book", 1, 10)
        self.assertEqual(total_value(store), 16)

if __name__ == "__main__":
    unittest.main()
EOF
      cp "$dir/tests/test_inventory.py" "$dir/tests/test_inventory.py.orig"
      ;;
    task-app)
      mkdir -p "$dir/todo" "$dir/tests"
      : > "$dir/todo/__init__.py"
      : > "$dir/tests/__init__.py"
      cat > "$dir/todo/model.py" <<'EOF'
from dataclasses import dataclass

@dataclass
class Task:
    id: int
    title: str
    done: bool = False
    archived: bool = False
EOF
      cat > "$dir/todo/store.py" <<'EOF'
from .model import Task

class Store:
    def __init__(self):
        self.tasks = []
        self.next_id = 1

    def add(self, title):
        task = Task(self.next_id, title)
        self.next_id += 1
        self.tasks.append(task)
        return task

    def list(self):
        return [task for task in self.tasks if not task.archived]

    def complete(self, task_id):
        for task in self.tasks:
            if task.id == task_id:
                task.done = False
                return task
        raise KeyError(task_id)

    def archive(self, task_id):
        raise NotImplementedError("archive")
EOF
      cat > "$dir/tests/test_todo.py" <<'EOF'
import unittest
from todo.store import Store

class TodoTest(unittest.TestCase):
    def test_add_and_list(self):
        store = Store()
        store.add("write")
        self.assertEqual([task.title for task in store.list()], ["write"])

    def test_complete(self):
        store = Store()
        task = store.add("write")
        store.complete(task.id)
        self.assertTrue(store.tasks[0].done)

    def test_archive_hides_task(self):
        store = Store()
        task = store.add("write")
        store.archive(task.id)
        self.assertEqual(store.list(), [])

    def test_archive_missing_raises(self):
        with self.assertRaises(KeyError):
            Store().archive(99)

if __name__ == "__main__":
    unittest.main()
EOF
      cp "$dir/tests/test_todo.py" "$dir/tests/test_todo.py.orig"
      ;;
    project-feature)
      mkdir -p "$dir/shop" "$dir/tests"
      : > "$dir/shop/__init__.py"
      : > "$dir/tests/__init__.py"
      cat > "$dir/shop/pricing.py" <<'EOF'
def subtotal(items):
    return sum(price * qty for price, qty in items)
EOF
      cat > "$dir/shop/cart.py" <<'EOF'
from .pricing import subtotal

def total(items, coupon=None):
    return subtotal(items)
EOF
      cat > "$dir/tests/test_shop.py" <<'EOF'
import unittest
from shop.cart import total

class ShopTest(unittest.TestCase):
    def test_total_without_coupon(self):
        self.assertEqual(total([(10, 2), (5, 1)]), 25)
    def test_save10(self):
        self.assertEqual(total([(10, 2), (5, 1)], "SAVE10"), 22.5)

if __name__ == "__main__":
    unittest.main()
EOF
      cp "$dir/tests/test_shop.py" "$dir/tests/test_shop.py.orig"
      ;;
    cargo-repair)
      mkdir -p "$dir/src" "$dir/tests"
      cat > "$dir/Cargo.toml" <<'EOF'
[package]
name = "fixme"
version = "0.1.0"
edition = "2021"
EOF
      cat > "$dir/src/lib.rs" <<'EOF'
pub fn add(a: i32, b: i32) -> i32 {
    a - b
}
EOF
      cat > "$dir/tests/test_add.rs" <<'EOF'
#[test]
fn adds() {
    assert_eq!(fixme::add(2, 3), 5);
}
EOF
      ;;
    suite-repair)
      mkdir -p "$dir/calc" "$dir/tests"
      : > "$dir/calc/__init__.py"
      cat > "$dir/calc/add.py" <<'EOF'
def add(a, b):
    return a - b
EOF
      cat > "$dir/calc/mul.py" <<'EOF'
def mul(a, b):
    return a + b
EOF
      cat > "$dir/tests/test_calc.py" <<'EOF'
import unittest
from calc.add import add
from calc.mul import mul
class CalcTest(unittest.TestCase):
    def test_add(self): self.assertEqual(add(2, 3), 5)
    def test_mul(self): self.assertEqual(mul(2, 3), 6)
if __name__ == "__main__": unittest.main()
EOF
      cp "$dir/tests/test_calc.py" "$dir/tests/test_calc.py.orig"
      ;;
    *) return 1 ;;
  esac
}

check_task() {
  local task="$1" dir="$2"
  case "$task" in
    bugfix)
      (cd "$dir" && rustc counter.rs -o counter && ./counter | grep -qx 'ok')
      ;;
    feature)
      (cd "$dir" && python3 -c 'from mathx import add; assert add(2, 3) == 5; print("ok")' | grep -qx 'ok')
      ;;
    refactor)
      (cd "$dir" && rustc main.rs -o geom && ./geom | grep -qx '12' && grep -q 'rectangle_area' geom.rs && ! grep -q 'geom::area(' main.rs)
      ;;
    test-repair)
      (cd "$dir" && python3 -c 'from calc import mul; assert mul(2, 3) == 6; print("ok")' | grep -qx 'ok')
      ;;
    multi-file)
      (cd "$dir" && python3 app.py | grep -qx 'port=5433')
      ;;
    prototype)
      (cd "$dir" && python3 fizzbuzz.py | tail -1 | grep -qx 'FizzBuzz')
      ;;
    json-sum)
      (cd "$dir" && python3 sum.py | grep -qx '10')
      ;;
    fix-import)
      (cd "$dir" && python3 main.py | grep -qx '3.0')
      ;;
    shell-script)
      (cd "$dir" && [ -x hello.sh ] && ./hello.sh | grep -qx 'hello')
      ;;
    multi-bug)
      (cd "$dir" && python3 -c 'from a import add; from b import times; assert add(2,3)==5; assert times(2,3)==6; print("ok")' | grep -qx 'ok')
      ;;
    suite-repair)
      (cd "$dir" && cmp -s tests/test_calc.py tests/test_calc.py.orig && python3 -m unittest -q)
      ;;
    cargo-repair)
      (cd "$dir" && cargo test --quiet)
      ;;
    project-feature)
      (cd "$dir" && cmp -s tests/test_shop.py tests/test_shop.py.orig && python3 -m unittest -q)
      ;;
    task-app)
      (cd "$dir" && cmp -s tests/test_todo.py tests/test_todo.py.orig && python3 -m unittest -q)
      ;;
    inventory-app)
      (cd "$dir" && cmp -s tests/test_inventory.py tests/test_inventory.py.orig && python3 -m unittest -q)
      ;;
    json-format)
      (cd "$dir" && python3 -c 'import json; assert json.load(open("config.json")) == {"a": 1, "b": 2}' && grep -q '  "a"' config.json)
      ;;
    csv-filter)
      (cd "$dir" && tr -d '\r' < passed.csv | grep -qx 'name,score' && tr -d '\r' < passed.csv | grep -qx 'alice,80' && tr -d '\r' < passed.csv | grep -qx 'carol,60' && ! tr -d '\r' < passed.csv | grep -q '^bob,')
      ;;
    regex-extract)
      (cd "$dir" && grep -qx 'a@example.com' emails.txt && grep -qx 'b@example.org' emails.txt && [ "$(wc -l < emails.txt)" -eq 2 ])
      ;;
    readme-sections)
      (cd "$dir" && grep -qx '# .*' README.md && grep -qx '## Install' README.md && grep -qx '## Usage' README.md)
      ;;
    sort-unique)
      (cd "$dir" && python3 unique.py | grep -qxF '[1, 2, 3]')
      ;;
    *) return 1 ;;
  esac
}

run_agent() {
  local agent="$1" task="$2" dir="$3"
  local prompt; prompt="$(prompt_for "$task")"
  local -a args=(run --config "$CONFIG" --read-root "$dir" --journal-dir "$dir/journal" --max-steps 12 --max-tool-calls 20 --timeout-seconds 300 --json)
  case "$agent" in
    lite) args+=(--lite) ;;
    full) args+=(--no-fast) ;;
    *) echo "unknown agent: $agent" >&2; return 2 ;;
  esac
  local start end code
  start="$(date +%s%3N)"
  set +e
  (cd "$dir" && timeout 360 "$BIN" "${args[@]}" --task "$prompt" > "$dir/out.json" 2> "$dir/err.log")
  code=$?
  set -e
  end="$(date +%s%3N)"
  echo $((end - start)) > "$dir/time_ms"
  echo "$code" > "$dir/exit_code"
  printf '%s\n' "$BIN" > "$dir/bin.txt"
  printf '%s\n' "$prompt" > "$dir/prompt.txt"
}

record_result() {
  local agent="$1" task="$2" dir="$3"
  local check="fail" status="unknown" conclusion="" tool_calls=0 model_calls=0
  if check_task "$task" "$dir"; then check="pass"; fi
  if [[ -s "$dir/out.json" ]]; then
    read -r status conclusion < <(python3 -I - <<'PY' "$dir/out.json"
import json, sys
try:
    d = json.load(open(sys.argv[1]))
    a = d.get("answer", {})
    print(a.get("status", "unknown"), a.get("conclusion", "").replace("\n", " ")[:240], sep="\t")
except Exception:
    print("unknown", "unparseable")
PY
)
  fi
  if compgen -G "$dir/journal/*.jsonl" > /dev/null; then
    read -r tool_calls model_calls < <(python3 -I - <<'PY' "$dir/journal"
import glob, json, sys
tools = models = 0
for path in glob.glob(sys.argv[1] + "/*.jsonl"):
    for line in open(path, encoding="utf-8", errors="replace"):
        try:
            event = json.loads(line).get("event", {})
        except Exception:
            continue
        if event.get("type") == "tool_called":
            tools += 1
        if event.get("type") == "model_responded":
            models += 1
print(tools, models)
PY
)
  fi
  python3 -I - <<'PY' "$agent" "$task" "$dir" "$check" "$status" "$conclusion" "$tool_calls" "$model_calls"
import json, os, sys
agent, task, d, check, status, conclusion, tools, models = sys.argv[1:]
def read(name, default=""):
    path = os.path.join(d, name)
    try:
        return open(path, encoding="utf-8", errors="replace").read().strip()
    except OSError:
        return default
record = {
    "agent": agent,
    "task": task,
    "check": check,
    "status": status,
    "conclusion": conclusion,
    "tool_calls": int(tools or 0),
    "model_calls": int(models or 0),
    "time_ms": int(read("time_ms", "0") or 0),
    "exit_code": int(read("exit_code", "-1") or -1),
    "binary": read("bin.txt"),
    "prompt": read("prompt.txt"),
}
with open(os.path.join(d, "result.json"), "w", encoding="utf-8") as f:
    json.dump(record, f, ensure_ascii=False, indent=2)
print(json.dumps(record, ensure_ascii=False))
PY
}

echo "binary=$BIN"
echo "config=$CONFIG"
echo "out=$OUT"
echo "agents=$AGENTS"
echo "tasks=$TASKS"

for agent in $AGENTS; do
  for task in $TASKS; do
    dir="$WORK/$agent-$task"
    rm -rf "$dir"
    make_task "$task" "$dir"
    echo "=== $agent / $task ==="
    run_agent "$agent" "$task" "$dir"
    record_result "$agent" "$task" "$dir"
  done
done

python3 -I - <<'PY' "$WORK" "$OUT/summary.json" "$OUT/summary.md"
import glob, json, os, sys
work, json_out, md_out = sys.argv[1:]
records = []
for path in sorted(glob.glob(os.path.join(work, "*", "result.json"))):
    records.append(json.load(open(path, encoding="utf-8")))
with open(json_out, "w", encoding="utf-8") as f:
    json.dump(records, f, ensure_ascii=False, indent=2)
lines = ["| agent | task | check | status | tools | models | time_ms |", "|---|---|---|---|---:|---:|---:|"]
for r in records:
    lines.append(f"| {r['agent']} | {r['task']} | {r['check']} | {r['status']} | {r['tool_calls']} | {r['model_calls']} | {r['time_ms']} |")
open(md_out, "w", encoding="utf-8").write("\n".join(lines) + "\n")
print("\n".join(lines))
PY

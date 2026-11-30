import json

with open("data.json") as f:
    data = json.load(f)

if isinstance(data, dict):
    values = data.values()
else:
    values = data

total = sum(v for v in values if isinstance(v, (int, float)) and not isinstance(v, bool))

# 整数输入时输出整数，避免出现 10.0
print(int(total) if float(total).is_integer() else total)

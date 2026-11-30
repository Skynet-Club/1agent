import json
with open("config.json") as f:
    cfg = json.load(f)
print(f"port={cfg['port']}")

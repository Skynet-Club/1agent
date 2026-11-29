# Enterprise surface removal — 2026-11-29

Product decision: 1Agent serves the super-individual, not enterprise governance
(ADR-0151).

## Removed

- CLI: `team-check`, `org-audit`, `agent-card`, `card-trust`, `trust-center`,
  `surface`
- Modules: `team`, `org_audit`, `agent_card`, `card_trust`, `trust_center`,
  `surface_api`, `surface_service`, `surface_events`, `http_surface`, `identity`,
  `governed_task_graph`
- Python SDK: `sdk/python`
- `eval --disclosure-out`

## Kept

`authority`, `approval`, `acceptance`, `verification`, `journal`/`replay`,
operations (`daemon`, `schedule`, `watchdog`, `alerts`, `dashboard`) and
multi-agent execution (`master`, `spawn_agent`, `delegation`).

## Verification

- `./scripts/verify.sh`: pass (fmt, clippy `-D warnings`, all tests, core-v3 8/8)
- CLI help: no removed command appears
- `real-tasks-v1`, N=1, `deepseek-flash` via `127.0.0.1:8787`: 8/8 passed,
  0 hard-gate failures, rubric 18/18, decision completeness 10,000 bps
- release binary sha256:
  `7d153035f986576f9fd363b00514c728666d92c2acd214dd1c5cd30f6becf713`

The core runtime, tools, memory, skills, scheduler and multi-agent paths were
not modified.

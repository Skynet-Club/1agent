# ADR 0151: Super-individual product cut removes enterprise surfaces

- Status: accepted
- Date: 2026-11-29
- Supersedes: 0047, 0051, 0058, 0059, 0065, 0067, 0074, 0076, 0078, 0110, 0112

## Context

1Agent is positioned as a super-agent for the super-individual: one person sets
the goal, and the agent finishes the work. Enterprise governance, organization
audit, agent-market interoperability and external ticket/approval APIs are not
part of that product line. They add CLI, HTTP, SDK, tests and docs without
strengthening the core loop.

## Decision

1. Remove the CLI commands `team-check`, `org-audit`, `agent-card`,
   `card-trust`, `trust-center` and `surface`.
2. Delete the matching modules: `team`, `org_audit`, `agent_card`,
   `card_trust`, `trust_center`, `surface_api`, `surface_service`,
   `surface_events`, `http_surface`, `identity` and `governed_task_graph`.
3. Remove the read-only Python SDK under `sdk/python`; it only wrapped the
   removed HTTP routes.
4. Remove `eval --disclosure-out`; it only fed the removed Trust Center.
5. Keep `authority`, `approval`, `acceptance`, `verification`, `journal` and
   `replay` as the personal reliability floor. Keep operations (`daemon`,
   `schedule`, `watchdog`, `alerts`, `dashboard`) and multi-agent execution
   (`master`, `spawn_agent`, `delegation`); multi-agent remains a means, not a
   governance product.

## Consequences

- No organization audit chain, Agent Card/A2A discovery, Trust Center,
  external ticket/approval HTTP API or Python HTTP SDK.
- The core runtime, tools, memory, skills, scheduler and multi-agent paths are
  unchanged.
- About 8,600 source lines and eight integration tests leave the tree; the CLI
  help surface is smaller.
- Historical 0.9x release notes and ADRs remain as history. A future enterprise
  request needs a new ADR and must not re-enter the core by default.

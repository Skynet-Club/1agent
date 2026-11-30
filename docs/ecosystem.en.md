# Ecosystem & Platforms

> 1Agent is an independent product, not an attached UI for another component.  
> Components below are labeled optional, independent or R&D; unfinished capabilities are not promised.

[简体中文](ecosystem.md) · **English**

## 1. Overview

| Component | Role | Relationship to 1Agent | Status |
|---|---|---|---|
| **1Agent** | Core agent runtime | The product | **R1 candidate**, Linux x86_64 |
| **Skynet Workshop** | External execution project | Removed from 1Agent; no dependency or calls | **N/A** |
| **skyget** | Local large-file transfer: resume, SHA-256, content cache | Independent tool, not a hard dependency | **Independently usable**, versioned by skyget |
| **1A Bot** | Persona and companion layer: Web/IM/Voice, Companion Contract | Future consumer of the 1Agent API | **R&D, not released** |

```text
1A Bot (persona/channels, R&D)
        │
        ▼
1Agent (tasks/memory/skills/authority/audit)  ← independent product
        │
        └─ skyget (optional large-file transfer, independent)
```

## 2. Skynet Workshop (removed)

1Agent previously integrated Skynet Workshop in `master_workshop` and the
terminal backend. That integration was fully removed on 2026-11-30:

- the `master_workshop` adapter, `--workshop-prefix`, detached sessions,
  `master agents/jobs/events` and TUI Workshop execution paths are deleted;
- the terminal uses a local PTY and `master run` uses the local
  `LocalMasterAdapter`;
- 1Agent no longer starts, calls or depends on a Workshop binary, daemon or
  registry.

Workshop may exist as an external project, but it is not a prerequisite or an
execution backend for 1Agent.

## 3. skyget

### What it is

`skyget` is an independent large-file transfer tool for:

- models, datasets, images and build artifacts;
- downloads/uploads that need resume, background execution and SHA-256 verification;
- shared content cache across agents/processes;
- avoiding large files in chat context or ordinary shell pipes.

### Current status

**Independently usable, not a hard dependency of 1Agent.**

- verified version in the current environment: `0.24.x`;
- has its own daemon, CLI, cache and ledger;
- the 1Agent package does not include skyget;
- small files and metadata can still use ordinary HTTP tools;
- large transfers should use `check` / `get` / `watch` / `pause` / `resume`.

```bash
skyget check <URL> -o <dir>
skyget get <URL> -o <dir> --sha256 <hex> --detach
skyget watch <job-id> --since 0
```

> skyget's version, daemon status and platform support follow its own release notes.  
> “skyget is available” does not mean “1Agent has a browser or network tool.”

## 4. 1A Bot

### What it is

1A Bot is the future persona/companion layer:

- Persona / SOUL / tone;
- Web / IM / Voice;
- Companion Contract;
- onboarding, privacy and data pages;
- “one voice” outward expression.

### Current status

**R&D, not released.**

- 1Agent does not depend on Bot;
- Bot does not own an authoritative copy of memory, skills or authority;
- Bot is not implemented; future integration uses the local CLI/stdio host protocol, not the enterprise Surface API;
- without Bot, 1Agent remains a standalone Super-Agent;
- Bot does not change 1Agent's audit, authority or memory ownership.

## 5. Platform status

| Platform | Status | Notes |
|---|---|---|
| **Linux x86_64** | **Validated platform** | Release archive, installer, SHA256SUMS, provenance, TUI, CLI |
| **Windows x86_64** | **Internal build, not published** | Untested; no download; not a supported platform |
| **macOS** | **Planned** | After Linux stabilizes |
| **Android** | **Planned** | With the Bot/mobile companion |
| **iOS** | **Planned** | With the Bot/mobile companion |
| **Linux ARM64** | **Not released** | Separate build/validation needed |

Current release is **Linux-first**. Windows follows only after testing; macOS later; Android/iOS with Bot.

## 6. Release channels

- **GitHub Releases**: Linux archive, SHA256SUMS, Linux provenance; no Windows asset;
- **Source build**: Rust toolchain + `cargo build --release`;
- **Installer**: package `scripts/install.sh`;
- **Upgrade**: `1agent upgrade` / `1agent upgrade --rollback`;
- **Data migration**: `1agent export` / `restore` / `doctor`.

There is no auto-updater, system service installer or mobile installer yet.

## 7. Common misconceptions

- **Workshop integration is removed**; execution, analysis and planning run locally.
- **skyget is not a browser tool**; it only transfers large files.
- **Bot is not a frontend shell**; it is the future persona/companion layer.
- **A Windows build existing does not mean Windows is downloadable or supported.**
- **There is no Android/iOS package today**; do not offer unofficial downloads.

---

[Back to README](../README.en.md) · [Features](features.en.md) · [Status](status.en.md)


# 配套设施与平台

[简体中文](ecosystem.md) · [English](ecosystem.en.md)

> 1Agent 是独立产品，不是任何其他设施的附属界面。  
> 下列设施按“可选/独立/研发中”标注，未完成的能力不对外承诺。

## 1. 设施总览

| 设施 | 角色 | 与 1Agent 的关系 | 当前状态 |
|---|---|---|---|
| **1Agent** | 核心 Agent 运行时 | 主体 | **R1 候选**，Linux x86_64 |
| **Skynet Workshop** | 外部执行项目 | 已从 1Agent 移除，不再依赖或调用 | **不适用** |
| **skyget** | 本地大文件传输工具：断点续传、SHA-256、内容缓存 | 独立工具，不是硬依赖 | **独立可用**，版本以 skyget 自身发布为准 |
| **1A Bot** | 人格化伙伴层：Web/IM/Voice、Companion Contract | 未来消费 1Agent API | **研发中，未发布** |

```text
1A Bot（人格/通道，研发中）
        │
        ▼
1Agent（任务/记忆/技能/授权/审计/本地执行）  ← 独立产品
        └─ skyget（可选大文件传输，独立工具）
```

## 2. Skynet Workshop（已移除）

1Agent 曾在 `master_workshop` 和终端后端中集成 Skynet Workshop。该集成已于
2026-11-30 全部移除：

- 删除 `master_workshop` 适配器、`--workshop-prefix`、detached Session、
  `master agents/jobs/events` 和 TUI Workshop 执行路径；
- 终端改为本地 PTY，`master run` 使用本地 `LocalMasterAdapter`；
- 1Agent 不再启动、调用或依赖 Workshop 二进制、daemon 或注册表。

Workshop 作为外部项目可以独立存在，但不是 1Agent 的前置条件或执行后端。

## 3. skyget

### 它是什么

`skyget` 是一个独立的大文件传输工具，适合：

- 大模型、数据集、镜像、构建产物；
- 需要断点续传、后台执行、SHA-256 硬校验的下载/上传；
- 多 Agent/多进程共享同一份内容缓存；
- 不希望把大文件塞进聊天上下文或普通 shell 管道。

### 当前状态

**独立可用，但不是 1Agent 的硬依赖。**

- 当前环境验证版本为 `0.24.x`；
- 有独立的 daemon、CLI 和缓存/ledger；
- 1Agent 的安装包不包含 skyget；
- 小文件和元数据仍可用普通 HTTP 工具处理；
- 大文件传输建议使用 skyget 的 `check` / `get` / `watch` / `pause` / `resume`。

```bash
skyget check <URL> -o <dir>
skyget get <URL> -o <dir> --sha256 <hex> --detach
skyget watch <job-id> --since 0
```

> skyget 的版本、daemon 状态和平台支持以它自己的发布说明为准。  
> 不要把“skyget 可用”理解为“1Agent 已内置浏览器或网络工具”。

## 4. 1A Bot

### 它是什么

1A Bot 是最终的人格化伙伴层：

- Persona / SOUL / 语气；
- Web / IM / Voice；
- Companion Contract；
- Onboarding、隐私和数据页面；
- “一个声音”的对外表达。

### 当前状态

**研发中，未发布。**

- 1Agent 不依赖 Bot 即可运行；
- Bot 不拥有 memory/skill/authority 的权威副本；
- Bot 未实现；未来接入走本地 CLI/stdio host 协议，不复用企业 Surface API；
- 没有 Bot 之前，1Agent 仍可作为独立 Super-Agent 使用；
- Bot 不改变 1Agent 的审计、权限或记忆所有权。

Bot 计划见 III-03-1A-Bot-开发计划；长期演进见 III-03-1A-Bot-长期演进。

## 5. 平台状态

| 平台 | 当前状态 | 说明 |
|---|---|---|
| **Linux x86_64** | **当前正式验证平台** | 发布包、安装脚本、SHA256SUMS、provenance、TUI、CLI |
| **Windows x86_64** | **内部构建，不发布** | 尚未测试；不提供下载，不作为支持平台 |
| **macOS** | **规划中** | 依赖跨平台验证；后续发布 |
| **Android** | **规划中** | 与 Bot/移动伙伴一起推进 |
| **iOS** | **规划中** | 与 Bot/移动伙伴一起推进 |
| **Linux ARM64** | **未发布** | 需要单独构建/验证 |

当前版本是 **Linux 优先**：  
Linux 先稳定；Windows 测试通过后再跟进，macOS 后续；Android/iOS 随 Bot 发布。

## 6. 发布渠道

- **GitHub Releases**：仅 Linux 归档、SHA256SUMS、provenance；Windows 不附带；
- **源码构建**：Rust 工具链 + `cargo build --release`；
- **安装脚本**：包内 `scripts/install.sh`；
- **升级**：`1agent upgrade` / `1agent upgrade --rollback`；
- **数据迁移**：`1agent export` / `restore` / `doctor`。

当前没有自动更新器、系统级服务安装器或移动端安装包。  
这些能力在后续版本中按平台逐步提供。

## 7. 不要误解的地方

- **1Agent 已移除 Workshop 集成**；执行、分析、规划全部在本机完成。
- **skyget 不是 1Agent 的浏览器工具**；它只负责大文件传输。
- **Bot 不是 1Agent 的前端壳**；它是未来的人格化伙伴层。
- **Windows 有内部构建产物 ≠ Windows 可下载**；当前未测试，不发布。
- **Android/iOS 没有当前安装包**；不要提供非官方下载。

---

[返回 README](../README.md) · [产品功能](features.md) · [发布状态](status.md)

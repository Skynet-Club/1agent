//! Terminal tools backed by a native PTY.
//!
//! These tools create and drive a persistent PTY. They are high-risk and the
//! registry denies them unless the run has write permission. The session id and
//! every other argument are passed as separate argv elements; no shell is used
//! to build the command line.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

#[cfg(unix)]
use std::os::unix::io::{AsRawFd, FromRawFd};

use async_trait::async_trait;
use serde_json::{Value, json};
use tokio::io::AsyncReadExt;
use tokio_util::sync::CancellationToken;

use super::{AgentTool, ToolError, ToolOutcome};
use crate::domain::{PermissionSet, RiskLevel, ToolSpec};
use crate::safety::{contains_disallowed_control, is_disallowed_control};

static NATIVE_SESSIONS: LazyLock<Mutex<BTreeMap<String, PathBuf>>> =
    LazyLock::new(|| Mutex::new(BTreeMap::new()));

#[cfg(unix)]
struct NativePty {
    master: std::fs::File,
    child: std::process::Child,
    buffer: Vec<u8>,
    base: usize,
}

#[cfg(unix)]
static NATIVE_PTYS: LazyLock<Mutex<BTreeMap<String, NativePty>>> =
    LazyLock::new(|| Mutex::new(BTreeMap::new()));

#[cfg(unix)]
const MAX_PTY_BUFFER: usize = 1024 * 1024;

#[cfg(unix)]
fn shell_path() -> PathBuf {
    std::env::var_os("SHELL")
        .map(PathBuf::from)
        .filter(|path| path.is_file())
        .or_else(|| {
            Path::new("/bin/bash")
                .is_file()
                .then(|| PathBuf::from("/bin/bash"))
        })
        .unwrap_or_else(|| PathBuf::from("/bin/sh"))
}

#[cfg(unix)]
fn spawn_pty(cwd: &Path, rows: u16, cols: u16) -> Result<NativePty, ToolError> {
    use std::os::unix::process::CommandExt;

    let mut master_fd = 0;
    let mut slave_fd = 0;
    let winsize = libc::winsize {
        ws_row: rows,
        ws_col: cols,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    let rc = unsafe {
        libc::openpty(
            &mut master_fd,
            &mut slave_fd,
            std::ptr::null_mut(),
            std::ptr::null(),
            &winsize,
        )
    };
    if rc != 0 {
        return Err(ToolError::Failed(format!(
            "cannot allocate a native PTY: {}",
            std::io::Error::last_os_error()
        )));
    }
    let master = unsafe { std::fs::File::from_raw_fd(master_fd) };
    let slave = unsafe { std::fs::File::from_raw_fd(slave_fd) };
    let shell = shell_path();
    let clone_slave = || {
        slave.try_clone().map_err(|error| {
            ToolError::Failed(format!("cannot clone the native PTY slave: {error}"))
        })
    };
    let mut command = std::process::Command::new(&shell);
    command
        .arg("-i")
        .current_dir(cwd)
        .env("TERM", "xterm-256color")
        .stdin(std::process::Stdio::from(clone_slave()?))
        .stdout(std::process::Stdio::from(clone_slave()?))
        .stderr(std::process::Stdio::from(clone_slave()?));
    unsafe {
        command.pre_exec(|| {
            if libc::setsid() == -1 {
                return Err(std::io::Error::last_os_error());
            }
            if libc::ioctl(0, libc::TIOCSCTTY as libc::c_ulong, 0) == -1 {
                return Err(std::io::Error::last_os_error());
            }
            // Do not leave an interactive shell behind when 1agent exits.
            #[cfg(target_os = "linux")]
            if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL) == -1 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let child = command.spawn().map_err(|error| {
        ToolError::Failed(format!(
            "cannot start interactive shell {}: {error}",
            shell.display()
        ))
    })?;
    drop(slave);
    let flags = unsafe { libc::fcntl(master.as_raw_fd(), libc::F_GETFL) };
    if flags >= 0 {
        unsafe {
            libc::fcntl(master.as_raw_fd(), libc::F_SETFL, flags | libc::O_NONBLOCK);
        }
    }
    Ok(NativePty {
        master,
        child,
        buffer: Vec::new(),
        base: 0,
    })
}

#[cfg(unix)]
fn drain_pty(pty: &mut NativePty) {
    let fd = pty.master.as_raw_fd();
    loop {
        let mut bytes = [0u8; 8192];
        let read = unsafe { libc::read(fd, bytes.as_mut_ptr().cast(), bytes.len()) };
        if read > 0 {
            pty.buffer.extend_from_slice(&bytes[..read as usize]);
        } else if read == 0 {
            break;
        } else {
            let error = std::io::Error::last_os_error();
            if error.kind() == std::io::ErrorKind::WouldBlock
                || error.raw_os_error() == Some(libc::EIO)
            {
                break;
            }
            break;
        }
    }
    if pty.buffer.len() > MAX_PTY_BUFFER {
        let excess = pty.buffer.len() - MAX_PTY_BUFFER;
        pty.buffer.drain(..excess);
        pty.base += excess;
    }
}

#[cfg(unix)]
fn write_pty(pty: &mut NativePty, bytes: &[u8]) -> Result<(), ToolError> {
    let fd = pty.master.as_raw_fd();
    let mut written = 0;
    while written < bytes.len() {
        let count =
            unsafe { libc::write(fd, bytes[written..].as_ptr().cast(), bytes.len() - written) };
        if count > 0 {
            written += count as usize;
        } else {
            let error = std::io::Error::last_os_error();
            if error.kind() == std::io::ErrorKind::WouldBlock {
                std::thread::sleep(Duration::from_millis(5));
                continue;
            }
            return Err(ToolError::Failed(format!(
                "cannot write to native PTY: {error}"
            )));
        }
    }
    Ok(())
}

#[cfg(unix)]
fn pty_status(session_id: &str) -> Result<serde_json::Value, ToolError> {
    let mut sessions = NATIVE_PTYS
        .lock()
        .map_err(|_| ToolError::Failed("native PTY session lock poisoned".into()))?;
    let pty = sessions
        .get_mut(session_id)
        .ok_or_else(|| ToolError::Failed(format!("unknown native PTY session {session_id}")))?;
    drain_pty(pty);
    Ok(json!({
        "session_id": session_id,
        "output_bytes": (pty.base + pty.buffer.len()) as u64,
        "running": pty.child.try_wait().map(|status| status.is_none()).unwrap_or(false),
        "native": true
    }))
}

#[cfg(unix)]
fn pty_output(session_id: &str, offset: usize) -> Result<Vec<u8>, ToolError> {
    let mut sessions = NATIVE_PTYS
        .lock()
        .map_err(|_| ToolError::Failed("native PTY session lock poisoned".into()))?;
    let pty = sessions
        .get_mut(session_id)
        .ok_or_else(|| ToolError::Failed(format!("unknown native PTY session {session_id}")))?;
    drain_pty(pty);
    let start = offset.saturating_sub(pty.base).min(pty.buffer.len());
    let end = (start + MAX_OUTPUT_BYTES).min(pty.buffer.len());
    Ok(pty.buffer[start..end].to_vec())
}
const MAX_OUTPUT_BYTES: usize = 64 * 1024;
const DEFAULT_OUTPUT_BYTES: usize = 16 * 1024;
const MAX_TEXT_CHARS: usize = 8 * 1024;
const MAX_SESSION_ID_CHARS: usize = 128;
const MAX_NAME_CHARS: usize = 64;
const MAX_EXEC_TIMEOUT_SECS: u64 = 300;
const DEFAULT_EXEC_TIMEOUT_SECS: u64 = 60;
const MAX_WAIT_MS: u64 = 30_000;

#[derive(Debug, Clone)]
struct TerminalCli;

impl TerminalCli {
    fn from_env() -> Self {
        Self
    }

    async fn run(
        &self,
        args: &[String],
        timeout: Duration,
    ) -> Result<std::process::Output, ToolError> {
        native_run(args, timeout).await
    }
}

fn parse_response(output: &std::process::Output) -> Result<Value, ToolError> {
    ensure_success(output)?;
    serde_json::from_slice(&output.stdout)
        .map_err(|error| ToolError::Failed(format!("invalid native terminal response: {error}")))
}

/// Native terminal backend. Sessions own a local PTY; `terminal_exec` runs a
/// non-interactive `sh -c` command in the session directory.
async fn native_run(args: &[String], timeout: Duration) -> Result<std::process::Output, ToolError> {
    let operation = args
        .first()
        .map(String::as_str)
        .ok_or_else(|| ToolError::Failed("native terminal: missing operation".into()))?;
    let value = match operation {
        "create" => {
            let cwd = args
                .get(1)
                .ok_or_else(|| ToolError::Failed("native terminal: cwd is required".into()))?;
            let rows = arg_value(args, "--rows")
                .and_then(|value| value.parse::<u16>().ok())
                .unwrap_or(24)
                .clamp(1, 500);
            let cols = arg_value(args, "--cols")
                .and_then(|value| value.parse::<u16>().ok())
                .unwrap_or(80)
                .clamp(1, 500);
            let session_id = format!("term-native-{}", uuid::Uuid::new_v4().simple());
            NATIVE_SESSIONS
                .lock()
                .map_err(|_| ToolError::Failed("native terminal session lock poisoned".into()))?
                .insert(session_id.clone(), PathBuf::from(cwd));
            #[cfg(unix)]
            {
                let pty = match spawn_pty(Path::new(cwd), rows, cols) {
                    Ok(pty) => pty,
                    Err(error) => {
                        let _ = NATIVE_SESSIONS
                            .lock()
                            .map(|mut sessions| sessions.remove(&session_id));
                        return Err(error);
                    }
                };
                let pid = pty.child.id();
                NATIVE_PTYS
                    .lock()
                    .map_err(|_| ToolError::Failed("native PTY session lock poisoned".into()))?
                    .insert(session_id.clone(), pty);
                json!({
                    "session_id": session_id,
                    "cwd": cwd,
                    "shell": shell_path().display().to_string(),
                    "status": "ready",
                    "native": true,
                    "interactive": true,
                    "pid": pid
                })
            }
            #[cfg(not(unix))]
            {
                json!({
                    "session_id": session_id,
                    "cwd": cwd,
                    "shell": shell_path().display().to_string(),
                    "status": "ready",
                    "native": true,
                    "interactive": false
                })
            }
        }
        "exec" => {
            let session_id = args.get(1).ok_or_else(|| {
                ToolError::Failed("native terminal: session_id is required".into())
            })?;
            let command = args
                .last()
                .ok_or_else(|| ToolError::Failed("native terminal: command is required".into()))?;
            if command.chars().count() > MAX_TEXT_CHARS {
                return Err(ToolError::InvalidArguments(format!(
                    "command must be at most {MAX_TEXT_CHARS} characters"
                )));
            }
            let cwd = NATIVE_SESSIONS
                .lock()
                .map_err(|_| ToolError::Failed("native terminal session lock poisoned".into()))?
                .get(session_id)
                .cloned()
                .ok_or_else(|| ToolError::Failed(format!("unknown native session {session_id}")))?;
            let mut command_builder = tokio::process::Command::new("sh");
            command_builder
                .arg("-c")
                .arg(command)
                .current_dir(&cwd)
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::piped())
                .kill_on_drop(true);
            let started = Instant::now();
            let (status, exit, text) =
                match tokio::time::timeout(timeout, command_builder.output()).await {
                    Ok(Ok(output)) => {
                        let mut text = String::from_utf8_lossy(&output.stdout).to_string();
                        text.push_str(&String::from_utf8_lossy(&output.stderr));
                        let code = output.status.code().unwrap_or(-1);
                        (
                            if output.status.success() {
                                "ok"
                            } else {
                                "failed"
                            },
                            code,
                            text,
                        )
                    }
                    Ok(Err(error)) => {
                        return Err(ToolError::Failed(format!(
                            "native terminal cannot run command: {error}"
                        )));
                    }
                    Err(_) => (
                        "timeout",
                        -1,
                        format!("command timed out after {}ms", timeout.as_millis()),
                    ),
                };
            let bounded: String = text.chars().take(MAX_OUTPUT_BYTES).collect();
            let output_path = std::env::temp_dir().join(format!(
                "1agent-term-{}-{}.log",
                std::process::id(),
                uuid::Uuid::new_v4().simple()
            ));
            tokio::fs::write(&output_path, bounded.as_bytes())
                .await
                .map_err(|error| ToolError::Failed(format!("cannot write exec output: {error}")))?;
            json!({
                "status": status,
                "exit": exit,
                "duration_ms": started.elapsed().as_millis() as u64,
                "output": output_path.display().to_string(),
                "native": true
            })
        }
        "write" => {
            let session_id = args.get(1).ok_or_else(|| {
                ToolError::Failed("native terminal: session_id is required".into())
            })?;
            let text = args
                .last()
                .ok_or_else(|| ToolError::Failed("native terminal: text is required".into()))?;
            let raw = args.iter().any(|arg| arg == "--raw");
            let require_idle = args.iter().any(|arg| arg == "--require-idle");
            #[cfg(unix)]
            {
                let mut sessions = NATIVE_PTYS
                    .lock()
                    .map_err(|_| ToolError::Failed("native PTY session lock poisoned".into()))?;
                let pty = sessions.get_mut(session_id).ok_or_else(|| {
                    ToolError::Failed(format!("unknown native PTY session {session_id}"))
                })?;
                if require_idle {
                    // shortcut: idle means "no new bytes for 100 ms"; upgrade if a
                    // silent long-running foreground command must be detected.
                    drain_pty(pty);
                    let before = pty.buffer.len();
                    std::thread::sleep(Duration::from_millis(100));
                    drain_pty(pty);
                    if pty.buffer.len() > before {
                        return Err(ToolError::Failed(
                            "terminal is still producing output; retry when idle".into(),
                        ));
                    }
                }
                let mut bytes = text.as_bytes().to_vec();
                if !raw {
                    bytes.push(b'\r');
                }
                write_pty(pty, &bytes)?;
                json!({
                    "session_id": session_id,
                    "chars": text.chars().count(),
                    "submitted": !raw,
                    "native": true
                })
            }
            #[cfg(not(unix))]
            {
                return Err(ToolError::Failed(
                    "interactive PTY is not available on this platform".into(),
                ));
            }
        }
        "status" => {
            let session_id = args.get(1).ok_or_else(|| {
                ToolError::Failed("native terminal: session_id is required".into())
            })?;
            #[cfg(unix)]
            {
                pty_status(session_id)?
            }
            #[cfg(not(unix))]
            {
                return Err(ToolError::Failed(
                    "interactive PTY is not available on this platform".into(),
                ));
            }
        }
        "output" => {
            let session_id = args.get(1).ok_or_else(|| {
                ToolError::Failed("native terminal: session_id is required".into())
            })?;
            let offset = arg_value(args, "--offset")
                .and_then(|value| value.parse::<usize>().ok())
                .unwrap_or(0);
            #[cfg(unix)]
            {
                let bytes = pty_output(session_id, offset)?;
                return Ok(std::process::Output {
                    status: success_status()?,
                    stdout: bytes,
                    stderr: Vec::new(),
                });
            }
            #[cfg(not(unix))]
            {
                return Err(ToolError::Failed(
                    "interactive PTY is not available on this platform".into(),
                ));
            }
        }
        "destroy" => {
            let session_id = args.get(1).ok_or_else(|| {
                ToolError::Failed("native terminal: session_id is required".into())
            })?;
            NATIVE_SESSIONS
                .lock()
                .map_err(|_| ToolError::Failed("native terminal session lock poisoned".into()))?
                .remove(session_id)
                .ok_or_else(|| ToolError::Failed(format!("unknown native session {session_id}")))?;
            #[cfg(unix)]
            {
                let pty = NATIVE_PTYS
                    .lock()
                    .map_err(|_| ToolError::Failed("native PTY session lock poisoned".into()))?
                    .remove(session_id);
                if let Some(mut pty) = pty {
                    let _ = pty.child.kill();
                    let _ = pty.child.wait();
                }
            }
            json!({"session_id": session_id, "destroyed": true, "native": true})
        }
        other => {
            return Err(ToolError::Failed(format!(
                "native terminal: unknown operation {other}"
            )));
        }
    };
    Ok(std::process::Output {
        status: success_status()?,
        stdout: serde_json::to_vec(&value).unwrap_or_default(),
        stderr: Vec::new(),
    })
}

fn arg_value<'a>(args: &'a [String], flag: &str) -> Option<&'a str> {
    args.iter()
        .position(|arg| arg == flag)
        .and_then(|index| args.get(index + 1))
        .map(String::as_str)
}

fn success_status() -> Result<std::process::ExitStatus, ToolError> {
    std::process::Command::new("sh")
        .args(["-c", "exit 0"])
        .status()
        .map_err(|error| ToolError::Failed(format!("native terminal status: {error}")))
}

#[cfg(not(unix))]
fn shell_path() -> PathBuf {
    PathBuf::from("/bin/sh")
}

fn parse_exec_response(output: &std::process::Output) -> Result<Value, ToolError> {
    serde_json::from_slice(&output.stdout).map_err(|error| {
        let stderr = String::from_utf8_lossy(&output.stderr);
        ToolError::Failed(format!(
            "native terminal returned no JSON (exit {}): {error}; stderr: {}",
            output.status,
            bounded_text(stderr.trim(), 2_000)
        ))
    })
}

fn ensure_success(output: &std::process::Output) -> Result<(), ToolError> {
    if output.status.success() {
        return Ok(());
    }
    let stderr = String::from_utf8_lossy(&output.stderr);
    let detail = stderr.trim();
    Err(ToolError::Failed(if detail.is_empty() {
        format!("native terminal exited {}", output.status)
    } else {
        format!(
            "native terminal exited {}: {}",
            output.status,
            bounded_text(detail, 2_000)
        )
    }))
}

fn bounded_text(value: &str, max_chars: usize) -> String {
    let mut bounded: String = value.chars().take(max_chars).collect();
    if value.chars().nth(max_chars).is_some() {
        bounded.push('…');
    }
    bounded
}

fn validate_session_id(value: &str) -> Result<(), ToolError> {
    if value.is_empty()
        || value.len() > MAX_SESSION_ID_CHARS
        || !value.starts_with("term-")
        || !value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
    {
        return Err(ToolError::InvalidArguments(
            "session_id must look like term-<session> and contain only letters, digits, '-' or '_'"
                .into(),
        ));
    }
    Ok(())
}

fn required_session_id(arguments: &Value) -> Result<String, ToolError> {
    let value = arguments
        .get("session_id")
        .and_then(Value::as_str)
        .ok_or_else(|| ToolError::InvalidArguments("session_id is required".into()))?;
    validate_session_id(value)?;
    Ok(value.to_string())
}

fn optional_u64(arguments: &Value, key: &str) -> Result<Option<u64>, ToolError> {
    match arguments.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(value) => value.as_u64().map(Some).ok_or_else(|| {
            ToolError::InvalidArguments(format!("{key} must be a non-negative integer"))
        }),
    }
}

async fn resolve_cwd(arguments: &Value, permissions: &PermissionSet) -> Result<PathBuf, ToolError> {
    let requested = match arguments.get("cwd").and_then(Value::as_str) {
        Some(cwd) => PathBuf::from(cwd),
        None => permissions
            .read_roots
            .first()
            .cloned()
            .unwrap_or_else(|| PathBuf::from(".")),
    };
    let canonical = tokio::fs::canonicalize(&requested)
        .await
        .map_err(|error| ToolError::InvalidArguments(format!("cwd is not accessible: {error}")))?;
    let metadata = tokio::fs::metadata(&canonical)
        .await
        .map_err(|error| ToolError::InvalidArguments(format!("cwd is not accessible: {error}")))?;
    if !metadata.is_dir() {
        return Err(ToolError::InvalidArguments(
            "cwd must point to a directory".into(),
        ));
    }
    if !permissions.read_roots.is_empty() {
        let mut allowed = false;
        for root in &permissions.read_roots {
            if let Ok(root) = tokio::fs::canonicalize(root).await
                && canonical.starts_with(&root)
            {
                allowed = true;
                break;
            }
        }
        if !allowed {
            return Err(ToolError::PermissionDenied(
                "cwd is outside the allowed read roots".into(),
            ));
        }
    }
    Ok(canonical)
}

fn validate_terminal_text(value: &str) -> Result<(), ToolError> {
    if value.is_empty() {
        return Err(ToolError::InvalidArguments("text must not be empty".into()));
    }
    if value.chars().count() > MAX_TEXT_CHARS {
        return Err(ToolError::InvalidArguments(format!(
            "text must be at most {MAX_TEXT_CHARS} characters"
        )));
    }
    if contains_disallowed_control(value) {
        return Err(ToolError::InvalidArguments(
            "text contains hidden or disallowed control characters".into(),
        ));
    }
    Ok(())
}

fn validate_name(value: &str) -> Result<(), ToolError> {
    if value.is_empty()
        || value.len() > MAX_NAME_CHARS
        || !value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
    {
        return Err(ToolError::InvalidArguments(
            "name must contain only letters, digits, '-', '_' or '.'".into(),
        ));
    }
    Ok(())
}

/// Strip ANSI/VT escape sequences and control characters from a PTY stream.
///
/// Newlines and tabs are preserved; carriage returns are dropped so CRLF input
/// becomes LF. This keeps tool observations safe to journal and render.
fn sanitize_terminal_output(input: &str) -> String {
    let mut output = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(character) = chars.next() {
        match character {
            '\u{001b}' => match chars.peek().copied() {
                Some('[') => {
                    chars.next();
                    for next in chars.by_ref() {
                        if ('\u{0040}'..='\u{007e}').contains(&next) {
                            break;
                        }
                    }
                }
                Some(']') => {
                    chars.next();
                    while let Some(next) = chars.next() {
                        if next == '\u{0007}' {
                            break;
                        }
                        if next == '\u{001b}' && chars.peek() == Some(&'\\') {
                            chars.next();
                            break;
                        }
                    }
                }
                Some(_) => {
                    chars.next();
                }
                None => {}
            },
            '\r' => {}
            '\n' | '\t' => output.push(character),
            character if character.is_control() || is_disallowed_control(character) => {}
            character => output.push(character),
        }
    }
    output
}

async fn read_artifact(path: &Path, max_bytes: usize) -> Result<(String, bool), ToolError> {
    if !path.is_absolute() {
        return Err(ToolError::Failed(
            "exec output path must be absolute".into(),
        ));
    }
    let metadata = tokio::fs::symlink_metadata(path)
        .await
        .map_err(|error| ToolError::Failed(format!("cannot stat exec output: {error}")))?;
    if !metadata.is_file() || metadata.file_type().is_symlink() {
        return Err(ToolError::Failed(
            "exec output is not a regular file".into(),
        ));
    }
    let file = tokio::fs::File::open(path)
        .await
        .map_err(|error| ToolError::Failed(format!("cannot open exec output: {error}")))?;
    let mut bytes = Vec::new();
    file.take(max_bytes as u64 + 1)
        .read_to_end(&mut bytes)
        .await
        .map_err(|error| ToolError::Failed(format!("cannot read exec output: {error}")))?;
    let truncated = bytes.len() > max_bytes;
    bytes.truncate(max_bytes);
    Ok((
        sanitize_terminal_output(&String::from_utf8_lossy(&bytes)),
        truncated,
    ))
}

fn session_metadata(session_id: &str) -> BTreeMap<String, String> {
    let mut metadata = BTreeMap::new();
    metadata.insert("session_id".into(), session_id.into());
    metadata
}

/// Create a persistent terminal session.
pub struct TerminalCreateTool {
    cli: TerminalCli,
}

impl TerminalCreateTool {
    pub fn new(_bin: impl Into<PathBuf>) -> Self {
        Self { cli: TerminalCli }
    }

    pub fn from_env() -> Self {
        Self {
            cli: TerminalCli::from_env(),
        }
    }
}

#[async_trait]
impl AgentTool for TerminalCreateTool {
    fn spec(&self) -> ToolSpec {
        ToolSpec {
            name: "terminal_create".into(),
            description: "Create a native terminal session with an interactive PTY. Returns a session_id. Use terminal_exec for non-interactive commands, or terminal_write/terminal_output to drive an interactive shell or login prompt. Requires write permission.".into(),
            parameters: json!({
                "type": "object",
                "additionalProperties": false,
                "properties": {
                    "cwd": {
                        "type": "string",
                        "description": "Working directory. Must be inside an allowed read root."
                    },
                    "name": {
                        "type": "string",
                        "maxLength": MAX_NAME_CHARS,
                        "description": "Optional session name."
                    },
                    "rows": {
                        "type": "integer",
                        "minimum": 1,
                        "maximum": 500,
                        "description": "Terminal rows, default 24."
                    },
                    "cols": {
                        "type": "integer",
                        "minimum": 1,
                        "maximum": 500,
                        "description": "Terminal columns, default 80."
                    }
                }
            }),
        }
    }

    fn risk(&self) -> RiskLevel {
        RiskLevel::High
    }

    fn requires_write(&self) -> bool {
        true
    }

    fn executes(&self) -> bool {
        true
    }

    async fn execute(
        &self,
        arguments: Value,
        permissions: &PermissionSet,
        _cancellation: &CancellationToken,
    ) -> Result<ToolOutcome, ToolError> {
        let cwd = resolve_cwd(&arguments, permissions).await?;
        let name = match arguments.get("name").and_then(Value::as_str) {
            Some(name) => {
                validate_name(name)?;
                Some(name.to_string())
            }
            None => None,
        };
        let rows = optional_u64(&arguments, "rows")?
            .unwrap_or(24)
            .clamp(1, 500);
        let cols = optional_u64(&arguments, "cols")?
            .unwrap_or(80)
            .clamp(1, 500);

        let mut args = vec!["create".to_string(), cwd.display().to_string()];
        if let Some(name) = &name {
            args.push("--name".into());
            args.push(name.clone());
        }
        args.push("--rows".into());
        args.push(rows.to_string());
        args.push("--cols".into());
        args.push(cols.to_string());

        let output = self.cli.run(&args, Duration::from_secs(30)).await?;
        let value = parse_response(&output)?;
        let session_id = value
            .get("session_id")
            .and_then(Value::as_str)
            .ok_or_else(|| {
                ToolError::Failed("native terminal response is missing session_id".into())
            })?;
        validate_session_id(session_id)?;

        let content = json!({
            "session_id": session_id,
            "cwd": cwd.display().to_string(),
            "shell": value.get("shell").cloned().unwrap_or(Value::Null),
            "status": value.get("status").cloned().unwrap_or(Value::Null),
            "native": true,
            "interactive": value
                .get("interactive")
                .cloned()
                .unwrap_or(Value::Bool(false)),
            "pid": value.get("pid").cloned().unwrap_or(Value::Null),
            "attach": Value::Null,
        });
        let mut metadata = session_metadata(session_id);
        metadata.insert("cwd".into(), cwd.display().to_string());
        Ok(ToolOutcome {
            summary: format!("终端会话已创建：{session_id}"),
            content: content.to_string(),
            metadata,
        })
    }
}

/// Type text into an existing terminal session.
pub struct TerminalWriteTool {
    cli: TerminalCli,
}

impl TerminalWriteTool {
    pub fn new(_bin: impl Into<PathBuf>) -> Self {
        Self { cli: TerminalCli }
    }

    pub fn from_env() -> Self {
        Self {
            cli: TerminalCli::from_env(),
        }
    }
}

#[async_trait]
impl AgentTool for TerminalWriteTool {
    fn spec(&self) -> ToolSpec {
        ToolSpec {
            name: "terminal_write".into(),
            description: "Type text into an existing terminal session. By default Enter is appended, so the text runs as a command. Set submit=false to type without pressing Enter, for example when an interactive prompt asks for a value. Requires write permission.".into(),
            parameters: json!({
                "type": "object",
                "additionalProperties": false,
                "required": ["session_id", "text"],
                "properties": {
                    "session_id": {
                        "type": "string",
                        "description": "Session id returned by terminal_create."
                    },
                    "text": {
                        "type": "string",
                        "maxLength": MAX_TEXT_CHARS,
                        "description": "Text to type into the session."
                    },
                    "submit": {
                        "type": "boolean",
                        "description": "Append Enter. Default true."
                    },
                    "require_idle": {
                        "type": "boolean",
                        "description": "Refuse to write while the session is busy. Default false."
                    }
                }
            }),
        }
    }

    fn risk(&self) -> RiskLevel {
        RiskLevel::High
    }

    fn requires_write(&self) -> bool {
        true
    }

    fn executes(&self) -> bool {
        true
    }

    async fn execute(
        &self,
        arguments: Value,
        _permissions: &PermissionSet,
        _cancellation: &CancellationToken,
    ) -> Result<ToolOutcome, ToolError> {
        let session_id = required_session_id(&arguments)?;
        let text = arguments
            .get("text")
            .and_then(Value::as_str)
            .ok_or_else(|| ToolError::InvalidArguments("text is required".into()))?;
        validate_terminal_text(text)?;
        let submit = arguments
            .get("submit")
            .and_then(Value::as_bool)
            .unwrap_or(true);
        let require_idle = arguments
            .get("require_idle")
            .and_then(Value::as_bool)
            .unwrap_or(false);

        let mut args = vec!["write".to_string(), session_id.clone()];
        if !submit {
            args.push("--raw".into());
        }
        if require_idle {
            args.push("--require-idle".into());
        }
        args.push(text.to_string());

        let output = self.cli.run(&args, Duration::from_secs(30)).await?;
        ensure_success(&output)?;

        let content = json!({
            "session_id": session_id,
            "chars": text.chars().count(),
            "submitted": submit
        });
        Ok(ToolOutcome {
            summary: format!("已向 {session_id} 写入 {} 个字符", text.chars().count()),
            content: content.to_string(),
            metadata: session_metadata(&session_id),
        })
    }
}

/// Read bounded output from a terminal session.
pub struct TerminalOutputTool {
    cli: TerminalCli,
}

impl TerminalOutputTool {
    pub fn new(_bin: impl Into<PathBuf>) -> Self {
        Self { cli: TerminalCli }
    }

    pub fn from_env() -> Self {
        Self {
            cli: TerminalCli::from_env(),
        }
    }
}

#[async_trait]
impl AgentTool for TerminalOutputTool {
    fn spec(&self) -> ToolSpec {
        ToolSpec {
            name: "terminal_output".into(),
            description: "Read bounded output from a terminal session. Use wait_ms to wait for a prompt or login code. Output is sanitized (ANSI escapes and control characters removed) and capped. Requires write permission.".into(),
            parameters: json!({
                "type": "object",
                "additionalProperties": false,
                "required": ["session_id"],
                "properties": {
                    "session_id": {
                        "type": "string",
                        "description": "Session id returned by terminal_create."
                    },
                    "offset": {
                        "type": "integer",
                        "minimum": 0,
                        "description": "Byte offset into the session output. Defaults to the tail."
                    },
                    "max_bytes": {
                        "type": "integer",
                        "minimum": 1,
                        "maximum": MAX_OUTPUT_BYTES,
                        "description": "Maximum bytes to return, default 16384."
                    },
                    "wait_ms": {
                        "type": "integer",
                        "minimum": 0,
                        "maximum": MAX_WAIT_MS,
                        "description": "Wait before reading, default 0."
                    }
                }
            }),
        }
    }

    fn risk(&self) -> RiskLevel {
        RiskLevel::High
    }

    fn requires_write(&self) -> bool {
        true
    }

    fn executes(&self) -> bool {
        true
    }

    fn timeout(&self) -> Duration {
        Duration::from_secs(40)
    }

    async fn execute(
        &self,
        arguments: Value,
        _permissions: &PermissionSet,
        _cancellation: &CancellationToken,
    ) -> Result<ToolOutcome, ToolError> {
        let session_id = required_session_id(&arguments)?;
        let wait_ms = optional_u64(&arguments, "wait_ms")?.unwrap_or(0);
        if wait_ms > MAX_WAIT_MS {
            return Err(ToolError::InvalidArguments(format!(
                "wait_ms must be at most {MAX_WAIT_MS}"
            )));
        }
        if wait_ms > 0 {
            tokio::time::sleep(Duration::from_millis(wait_ms)).await;
        }
        let max_bytes = optional_u64(&arguments, "max_bytes")?
            .unwrap_or(DEFAULT_OUTPUT_BYTES as u64)
            .clamp(1, MAX_OUTPUT_BYTES as u64) as usize;

        let status_args = vec!["status".to_string(), session_id.clone()];
        let status_output = self.cli.run(&status_args, Duration::from_secs(15)).await?;
        let status = parse_response(&status_output)?;
        let output_bytes = status
            .get("output_bytes")
            .and_then(Value::as_u64)
            .unwrap_or(0);

        let offset = match optional_u64(&arguments, "offset")? {
            Some(offset) if offset <= output_bytes => offset,
            Some(_) => {
                return Err(ToolError::InvalidArguments(
                    "offset is beyond the current session output".into(),
                ));
            }
            None => output_bytes.saturating_sub(max_bytes as u64),
        };

        let args = vec![
            "output".to_string(),
            session_id.clone(),
            "--offset".to_string(),
            offset.to_string(),
        ];
        let output = self.cli.run(&args, Duration::from_secs(20)).await?;
        ensure_success(&output)?;

        let raw = String::from_utf8_lossy(&output.stdout);
        let sanitized = sanitize_terminal_output(&raw);
        let truncated = sanitized.chars().count() > max_bytes;
        let text = bounded_text(&sanitized, max_bytes);
        let mut metadata = session_metadata(&session_id);
        metadata.insert("offset".into(), offset.to_string());
        metadata.insert("output_bytes".into(), output_bytes.to_string());
        metadata.insert("truncated".into(), truncated.to_string());

        let summary = if text.trim().is_empty() {
            format!("终端 {session_id} 暂无新输出")
        } else {
            format!(
                "终端输出：{} 个字符（offset {offset}）",
                text.chars().count()
            )
        };
        Ok(ToolOutcome {
            summary,
            content: text,
            metadata,
        })
    }
}

/// Run a non-interactive command in an existing terminal session.
pub struct TerminalExecTool {
    cli: TerminalCli,
}

impl TerminalExecTool {
    pub fn new(_bin: impl Into<PathBuf>) -> Self {
        Self { cli: TerminalCli }
    }

    pub fn from_env() -> Self {
        Self {
            cli: TerminalCli::from_env(),
        }
    }
}

#[async_trait]
impl AgentTool for TerminalExecTool {
    fn spec(&self) -> ToolSpec {
        ToolSpec {
            name: "terminal_exec".into(),
            description: "Run a non-interactive shell command in an existing native terminal session and return its bounded output and exit code. Create a session with terminal_create first. Requires write permission.".into(),
            parameters: json!({
                "type": "object",
                "additionalProperties": false,
                "required": ["session_id", "command"],
                "properties": {
                    "session_id": {
                        "type": "string",
                        "description": "Session id returned by terminal_create."
                    },
                    "command": {
                        "type": "string",
                        "maxLength": MAX_TEXT_CHARS,
                        "description": "Shell command to execute in the session."
                    },
                    "timeout_seconds": {
                        "type": "integer",
                        "minimum": 1,
                        "maximum": MAX_EXEC_TIMEOUT_SECS,
                        "description": "Command timeout, default 60 seconds."
                    }
                }
            }),
        }
    }

    fn risk(&self) -> RiskLevel {
        RiskLevel::High
    }

    fn requires_write(&self) -> bool {
        true
    }

    fn executes(&self) -> bool {
        true
    }

    fn timeout(&self) -> Duration {
        Duration::from_secs(MAX_EXEC_TIMEOUT_SECS + 15)
    }

    async fn execute(
        &self,
        arguments: Value,
        _permissions: &PermissionSet,
        _cancellation: &CancellationToken,
    ) -> Result<ToolOutcome, ToolError> {
        let session_id = required_session_id(&arguments)?;
        let command = arguments
            .get("command")
            .and_then(Value::as_str)
            .ok_or_else(|| ToolError::InvalidArguments("command is required".into()))?;
        validate_terminal_text(command)?;
        let timeout_seconds =
            optional_u64(&arguments, "timeout_seconds")?.unwrap_or(DEFAULT_EXEC_TIMEOUT_SECS);
        if timeout_seconds == 0 || timeout_seconds > MAX_EXEC_TIMEOUT_SECS {
            return Err(ToolError::InvalidArguments(format!(
                "timeout_seconds must be 1..={MAX_EXEC_TIMEOUT_SECS}"
            )));
        }

        let args = vec![
            "exec".to_string(),
            session_id.clone(),
            "--timeout".to_string(),
            timeout_seconds.to_string(),
            command.to_string(),
        ];
        let output = self
            .cli
            .run(&args, Duration::from_secs(timeout_seconds + 10))
            .await?;
        let value = parse_exec_response(&output)?;

        let status = value
            .get("status")
            .and_then(Value::as_str)
            .unwrap_or("unknown");
        let exit = value.get("exit").and_then(Value::as_i64);
        let duration_ms = value
            .get("duration_ms")
            .and_then(Value::as_u64)
            .unwrap_or(0);
        let artifact_sha256 = value
            .get("artifact")
            .and_then(|artifact| artifact.get("sha256"))
            .and_then(Value::as_str)
            .unwrap_or_default();
        let artifact_path = value
            .get("artifact")
            .and_then(|artifact| artifact.get("path"))
            .and_then(Value::as_str)
            .or_else(|| value.get("output").and_then(Value::as_str))
            .ok_or_else(|| {
                ToolError::Failed("native terminal exec response is missing the output path".into())
            })?;

        let (text, truncated) = read_artifact(Path::new(artifact_path), MAX_OUTPUT_BYTES).await?;
        let mut metadata = session_metadata(&session_id);
        metadata.insert("status".into(), status.into());
        if let Some(exit) = exit {
            metadata.insert("exit".into(), exit.to_string());
        }
        metadata.insert("duration_ms".into(), duration_ms.to_string());
        metadata.insert("write".into(), command_requires_write(command).to_string());
        if !artifact_sha256.is_empty() {
            metadata.insert("artifact_sha256".into(), artifact_sha256.into());
        }
        metadata.insert("truncated".into(), truncated.to_string());

        let summary = match status {
            "ok" => format!("命令完成（exit {}）", exit.unwrap_or(0)),
            "timeout" => "命令超时".to_string(),
            other => format!("命令状态 {other}（exit {}）", exit.unwrap_or(-1)),
        };
        Ok(ToolOutcome {
            summary,
            content: text,
            metadata,
        })
    }
}

/// Conservative shell command classifier for the completion gate. A command is
/// read-only only when every segment starts with a known read-only command and
/// there is no redirection or substitution. Unknown syntax counts as a write so
/// the gate keeps requiring an acceptance receipt.
fn command_requires_write(command: &str) -> bool {
    let text = command
        .replace("2>&1", " ")
        .replace("1>&2", " ")
        .replace("2>/dev/null", " ")
        .replace("1>/dev/null", " ")
        .replace(">/dev/null", " ")
        .replace("< /dev/null", " ")
        .replace("</dev/null", " ");
    if text.trim().is_empty() {
        return false;
    }
    if text.contains('>')
        || text.contains('<')
        || text.contains('`')
        || text.contains("$(")
        || text.replace("&&", " ").contains('&')
    {
        return true;
    }
    let segments = text
        .split([';', '|', '\n'])
        .flat_map(|part| part.split("&&"))
        .map(|segment| segment.trim().trim_matches(|c| c == '{' || c == '}').trim())
        .filter(|segment| !segment.is_empty());
    for segment in segments {
        let mut words = segment.split_whitespace();
        let Some(first) = words.next() else { continue };
        let first = first.trim_start_matches('!');
        if matches!(first, "cd" | "true" | "false" | ":") {
            continue;
        }
        let rest = words.collect::<Vec<_>>();
        let read_only = match first {
            "ls" | "cat" | "head" | "tail" | "grep" | "egrep" | "fgrep" | "rg" | "stat"
            | "file" | "wc" | "jq" | "sha256sum" | "sha1sum" | "md5sum" | "shasum" | "cksum"
            | "od" | "hexdump" | "cmp" | "diff" | "comm" | "sort" | "cut" | "tr" | "nl" | "rev"
            | "paste" | "join" | "basename" | "dirname" | "realpath" | "readlink" | "pwd"
            | "echo" | "printf" | "test" | "[" | "date" | "uname" | "id" | "whoami" | "groups"
            | "seq" | "expr" | "which" | "type" | "sleep" | "ps" | "df" | "du" | "lsof" | "ss"
            | "netstat" | "printenv" | "locale" | "tty" => !writes_option(first, &rest),
            "find" => !rest.iter().any(|argument| {
                matches!(
                    *argument,
                    "-exec"
                        | "-execdir"
                        | "-delete"
                        | "-ok"
                        | "-okdir"
                        | "-fprint"
                        | "-fprint0"
                        | "-fprintf"
                        | "-fls"
                )
            }),
            "command" => rest
                .first()
                .is_some_and(|argument| *argument == "-v" || *argument == "-V"),
            _ => false,
        };
        if !read_only {
            return true;
        }
    }
    false
}

fn short_option_contains(argument: &str, flag: char) -> bool {
    argument.starts_with('-')
        && !argument.starts_with("--")
        && argument[1..].chars().any(|value| value == flag)
}

fn writes_option(command: &str, arguments: &[&str]) -> bool {
    match command {
        "sort" => arguments.iter().any(|argument| {
            argument.starts_with("--output")
                || argument.starts_with("--compress-program")
                || short_option_contains(argument, 'o')
        }),
        "file" => arguments.iter().any(|argument| {
            *argument == "--compile"
                || argument.starts_with("--compile=")
                || *argument == "--uncompress"
                || *argument == "--uncompress-noreport"
                || short_option_contains(argument, 'C')
                || short_option_contains(argument, 'z')
                || short_option_contains(argument, 'Z')
        }),
        "date" => arguments
            .iter()
            .any(|argument| argument.starts_with("--set") || short_option_contains(argument, 's')),
        "rg" => arguments
            .iter()
            .any(|argument| *argument == "--pre" || argument.starts_with("--pre=")),
        _ => false,
    }
}

/// Destroy a terminal session.
pub struct TerminalDestroyTool {
    cli: TerminalCli,
}

impl TerminalDestroyTool {
    pub fn new(_bin: impl Into<PathBuf>) -> Self {
        Self { cli: TerminalCli }
    }

    pub fn from_env() -> Self {
        Self {
            cli: TerminalCli::from_env(),
        }
    }
}

#[async_trait]
impl AgentTool for TerminalDestroyTool {
    fn spec(&self) -> ToolSpec {
        ToolSpec {
            name: "terminal_destroy".into(),
            description:
                "Destroy a terminal session and release its PTY. Requires write permission.".into(),
            parameters: json!({
                "type": "object",
                "additionalProperties": false,
                "required": ["session_id"],
                "properties": {
                    "session_id": {
                        "type": "string",
                        "description": "Session id returned by terminal_create."
                    }
                }
            }),
        }
    }

    fn risk(&self) -> RiskLevel {
        RiskLevel::High
    }

    fn requires_write(&self) -> bool {
        true
    }

    fn executes(&self) -> bool {
        true
    }

    async fn execute(
        &self,
        arguments: Value,
        _permissions: &PermissionSet,
        _cancellation: &CancellationToken,
    ) -> Result<ToolOutcome, ToolError> {
        let session_id = required_session_id(&arguments)?;
        let args = vec!["destroy".to_string(), session_id.clone()];
        let output = self.cli.run(&args, Duration::from_secs(15)).await?;
        ensure_success(&output)?;
        Ok(ToolOutcome {
            summary: format!("终端会话已销毁：{session_id}"),
            content: json!({"session_id": session_id, "destroyed": true}).to_string(),
            metadata: session_metadata(&session_id),
        })
    }
}

/// Run one non-interactive shell command in the task workspace.
///
/// Lite mode exposes this instead of the four session tools. It is the same
/// execution primitive (`sh -c`) that `terminal_exec` uses, without requiring
/// the model to create and destroy a session first.
pub struct BashTool;

#[async_trait]
impl AgentTool for BashTool {
    fn spec(&self) -> ToolSpec {
        ToolSpec {
            name: "bash".into(),
            description: "Run a shell command in the task workspace and return bounded stdout/stderr with the exit code. Read-only commands work without write permission; write-capable commands require it.".into(),
            parameters: json!({
                "type": "object",
                "additionalProperties": false,
                "required": ["command"],
                "properties": {
                    "command": {
                        "type": "string",
                        "maxLength": MAX_TEXT_CHARS,
                        "description": "Shell command to run in the task workspace."
                    },
                    "timeout_seconds": {
                        "type": "integer",
                        "minimum": 1,
                        "maximum": MAX_EXEC_TIMEOUT_SECS,
                        "description": "Command timeout, default 120 seconds."
                    }
                }
            }),
        }
    }

    fn risk(&self) -> RiskLevel {
        RiskLevel::High
    }

    fn requires_write(&self) -> bool {
        false
    }

    fn executes(&self) -> bool {
        true
    }

    fn timeout(&self) -> Duration {
        Duration::from_secs(MAX_EXEC_TIMEOUT_SECS + 15)
    }

    async fn execute(
        &self,
        arguments: Value,
        permissions: &PermissionSet,
        cancellation: &CancellationToken,
    ) -> Result<ToolOutcome, ToolError> {
        let command = arguments
            .get("command")
            .and_then(Value::as_str)
            .ok_or_else(|| ToolError::InvalidArguments("command is required".into()))?;
        validate_terminal_text(command)?;
        if !permissions.allow_write && command_requires_write(command) {
            return Err(ToolError::PermissionDenied(
                "command may write; enable write permission".into(),
            ));
        }
        let timeout_seconds = optional_u64(&arguments, "timeout_seconds")?.unwrap_or(120);
        if timeout_seconds == 0 || timeout_seconds > MAX_EXEC_TIMEOUT_SECS {
            return Err(ToolError::InvalidArguments(format!(
                "timeout_seconds must be 1..={MAX_EXEC_TIMEOUT_SECS}"
            )));
        }
        let cwd = permissions
            .read_roots
            .first()
            .cloned()
            .unwrap_or_else(|| PathBuf::from("."));
        if !cwd.is_dir() {
            return Err(ToolError::Failed(format!(
                "task workspace is not a directory: {}",
                cwd.display()
            )));
        }

        let mut child = tokio::process::Command::new("sh");
        child
            .arg("-c")
            .arg(command)
            .current_dir(&cwd)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .kill_on_drop(true);
        let output = tokio::select! {
            _ = cancellation.cancelled() => return Err(ToolError::Cancelled),
            result = tokio::time::timeout(
                Duration::from_secs(timeout_seconds),
                child.output(),
            ) => match result {
                Ok(Ok(output)) => output,
                Ok(Err(error)) => {
                    return Err(ToolError::Failed(format!("cannot run bash: {error}")));
                }
                Err(_) => return Err(ToolError::TimedOut),
            },
        };

        let exit = output.status.code().unwrap_or(-1);
        let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
        let stderr = String::from_utf8_lossy(&output.stderr);
        if !stderr.trim().is_empty() {
            if !text.is_empty() && !text.ends_with('\n') {
                text.push('\n');
            }
            text.push_str("[stderr]\n");
            text.push_str(&stderr);
        }
        let sanitized = sanitize_terminal_output(&text);
        let truncated = sanitized.chars().count() > MAX_OUTPUT_BYTES;
        let content = bounded_text(&sanitized, MAX_OUTPUT_BYTES);
        let mut metadata = BTreeMap::new();
        metadata.insert("cwd".into(), cwd.display().to_string());
        metadata.insert("exit".into(), exit.to_string());
        metadata.insert(
            "status".into(),
            if output.status.success() {
                "ok".into()
            } else {
                "failed".into()
            },
        );
        metadata.insert("truncated".into(), truncated.to_string());
        Ok(ToolOutcome {
            summary: if output.status.success() {
                format!("命令完成（exit {exit}）")
            } else {
                format!("命令失败（exit {exit}）")
            },
            content,
            metadata,
        })
    }
}

#[cfg(test)]
mod tests {
    #[cfg(unix)]
    use std::sync::Arc;

    use super::*;
    #[cfg(unix)]
    use crate::domain::{ToolCall, ToolStatus};
    #[cfg(unix)]
    use crate::tools::ToolRegistry;

    fn write_permissions(root: &Path) -> PermissionSet {
        PermissionSet {
            read_roots: vec![std::fs::canonicalize(root).unwrap()],
            allow_network: false,
            allow_write: true,
        }
    }

    #[tokio::test]
    async fn bash_runs_command_and_returns_output() {
        let dir = tempfile::tempdir().unwrap();
        let permissions = write_permissions(dir.path());
        let cancellation = CancellationToken::new();
        let outcome = BashTool
            .execute(
                json!({"command": "printf bash-ok"}),
                &permissions,
                &cancellation,
            )
            .await
            .unwrap();
        assert!(outcome.content.contains("bash-ok"));
        assert_eq!(outcome.metadata.get("exit").map(String::as_str), Some("0"));
        assert_eq!(
            outcome.metadata.get("status").map(String::as_str),
            Some("ok")
        );
    }

    #[tokio::test]
    async fn bash_returns_failure_output_for_self_fix() {
        let dir = tempfile::tempdir().unwrap();
        let permissions = write_permissions(dir.path());
        let cancellation = CancellationToken::new();
        let outcome = BashTool
            .execute(
                json!({"command": "echo boom >&2; exit 3"}),
                &permissions,
                &cancellation,
            )
            .await
            .unwrap();
        assert!(outcome.content.contains("boom"));
        assert_eq!(outcome.metadata.get("exit").map(String::as_str), Some("3"));
        assert_eq!(
            outcome.metadata.get("status").map(String::as_str),
            Some("failed")
        );
    }

    #[tokio::test]
    async fn bash_allows_read_only_commands_without_write_permission() {
        let dir = tempfile::tempdir().unwrap();
        let mut permissions = write_permissions(dir.path());
        permissions.allow_write = false;
        let outcome = BashTool
            .execute(
                json!({"command": "printf read-only-ok"}),
                &permissions,
                &CancellationToken::new(),
            )
            .await
            .unwrap();
        assert!(outcome.content.contains("read-only-ok"));
        for command in [
            "date +%s",
            "file .",
            "find . -maxdepth 1 -print",
            "head -c 1 /dev/null",
        ] {
            BashTool
                .execute(
                    json!({"command": command}),
                    &permissions,
                    &CancellationToken::new(),
                )
                .await
                .unwrap_or_else(|error| panic!("{command} should be allowed: {error}"));
        }
    }

    #[tokio::test]
    async fn bash_blocks_read_only_commands_that_can_execute_another_program() {
        let dir = tempfile::tempdir().unwrap();
        let mut permissions = write_permissions(dir.path());
        permissions.allow_write = false;
        for command in [
            "rg --pre 'rm -rf /' pattern .",
            "find . -exec rm {} +",
            "sort --compress-program='rm -rf /' file",
            "sort -o/tmp/out file",
            "date -s2026-01-01",
            "file -C -m magic",
            "file -z archive.gz",
        ] {
            let error = BashTool
                .execute(
                    json!({"command": command}),
                    &permissions,
                    &CancellationToken::new(),
                )
                .await
                .unwrap_err();
            assert!(
                matches!(error, ToolError::PermissionDenied(_)),
                "{command} should be blocked"
            );
        }
    }

    #[tokio::test]
    async fn bash_blocks_a_write_command_without_write_permission() {
        let dir = tempfile::tempdir().unwrap();
        let mut permissions = write_permissions(dir.path());
        permissions.allow_write = false;
        let error = BashTool
            .execute(
                json!({"command": "echo nope > out.txt"}),
                &permissions,
                &CancellationToken::new(),
            )
            .await
            .unwrap_err();
        assert!(matches!(error, ToolError::PermissionDenied(_)));
    }

    #[test]
    fn sanitizer_strips_ansi_carriage_returns_and_controls() {
        let raw = "\u{1b}]0;title\u{7}\u{1b}[31mred\u{1b}[0m\r\nline\u{8}\u{2}";
        assert_eq!(sanitize_terminal_output(raw), "red\nline");
    }

    #[test]
    fn session_ids_reject_option_like_values() {
        for value in ["", "--help", "../term-1", "term-1/2", "term-1 2"] {
            assert!(validate_session_id(value).is_err(), "{value:?}");
        }
        assert!(validate_session_id("term-1794224805342-6602-65").is_ok());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn create_returns_a_session_and_rejects_cwd_outside_roots() {
        let dir = tempfile::tempdir().unwrap();
        let tool = TerminalCreateTool::from_env();
        let permissions = write_permissions(dir.path());
        let cancellation = CancellationToken::new();

        let outcome = tool
            .execute(
                json!({"cwd": dir.path(), "name": "probe"}),
                &permissions,
                &cancellation,
            )
            .await
            .unwrap();
        let content: Value = serde_json::from_str(&outcome.content).unwrap();
        assert!(
            content["session_id"]
                .as_str()
                .unwrap()
                .starts_with("term-native-")
        );
        assert_eq!(content["interactive"], true);

        let outside = tempfile::tempdir().unwrap();
        let error = tool
            .execute(json!({"cwd": outside.path()}), &permissions, &cancellation)
            .await
            .unwrap_err();
        assert!(matches!(error, ToolError::PermissionDenied(_)));
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn native_backend_creates_and_executes() {
        let dir = tempfile::tempdir().unwrap();
        let permissions = write_permissions(dir.path());
        let cancellation = CancellationToken::new();

        let create = TerminalCreateTool::from_env();
        let outcome = create
            .execute(json!({"cwd": dir.path()}), &permissions, &cancellation)
            .await
            .unwrap();
        let content: Value = serde_json::from_str(&outcome.content).unwrap();
        let session_id = content["session_id"].as_str().unwrap();
        assert!(session_id.starts_with("term-native-"));
        assert_eq!(content["native"], true);

        let exec = TerminalExecTool::from_env();
        let outcome = exec
            .execute(
                json!({"session_id": session_id, "command": "printf native-ok"}),
                &permissions,
                &cancellation,
            )
            .await
            .unwrap();
        assert!(outcome.content.contains("native-ok"));
        assert_eq!(outcome.metadata.get("exit").map(String::as_str), Some("0"));

        let destroy = TerminalDestroyTool::from_env();
        destroy
            .execute(
                json!({"session_id": session_id}),
                &permissions,
                &cancellation,
            )
            .await
            .unwrap();
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn native_pty_write_and_output_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let permissions = write_permissions(dir.path());
        let cancellation = CancellationToken::new();

        let create = TerminalCreateTool::from_env();
        let outcome = create
            .execute(json!({"cwd": dir.path()}), &permissions, &cancellation)
            .await
            .unwrap();
        let content: Value = serde_json::from_str(&outcome.content).unwrap();
        let session_id = content["session_id"].as_str().unwrap().to_string();
        assert_eq!(content["interactive"], true);

        let write = TerminalWriteTool::from_env();
        write
            .execute(
                json!({"session_id": session_id, "text": "printf 'pty-%s\\n' ok"}),
                &permissions,
                &cancellation,
            )
            .await
            .unwrap();

        let output = TerminalOutputTool::from_env();
        let mut text = String::new();
        for _ in 0..20 {
            let outcome = output
                .execute(
                    json!({"session_id": session_id, "wait_ms": 100}),
                    &permissions,
                    &cancellation,
                )
                .await
                .unwrap();
            text.push_str(&outcome.content);
            if text.contains("pty-ok") {
                break;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        assert!(text.contains("pty-ok"), "native PTY output: {text:?}");

        let destroy = TerminalDestroyTool::from_env();
        destroy
            .execute(
                json!({"session_id": session_id}),
                &permissions,
                &cancellation,
            )
            .await
            .unwrap();
    }

    #[cfg(unix)]
    async fn read_pty_until(
        output: &TerminalOutputTool,
        session_id: &str,
        permissions: &PermissionSet,
        cancellation: &CancellationToken,
        needle: &str,
    ) -> String {
        let mut text = String::new();
        for _ in 0..30 {
            let outcome = output
                .execute(
                    json!({"session_id": session_id, "wait_ms": 100}),
                    permissions,
                    cancellation,
                )
                .await
                .unwrap();
            text.push_str(&outcome.content);
            if text.contains(needle) {
                break;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        text
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn native_pty_resize_submit_false_and_require_idle() {
        let dir = tempfile::tempdir().unwrap();
        let permissions = write_permissions(dir.path());
        let cancellation = CancellationToken::new();
        let create = TerminalCreateTool::from_env();
        let outcome = create
            .execute(
                json!({"cwd": dir.path(), "rows": 30, "cols": 100}),
                &permissions,
                &cancellation,
            )
            .await
            .unwrap();
        let content: Value = serde_json::from_str(&outcome.content).unwrap();
        let session_id = content["session_id"].as_str().unwrap().to_string();
        let write = TerminalWriteTool::from_env();
        let output = TerminalOutputTool::from_env();

        write
            .execute(
                json!({"session_id": session_id, "text": "stty size"}),
                &permissions,
                &cancellation,
            )
            .await
            .unwrap();
        let text =
            read_pty_until(&output, &session_id, &permissions, &cancellation, "30 100").await;
        assert!(text.contains("30 100"), "resize output: {text:?}");

        write
            .execute(
                json!({
                    "session_id": session_id,
                    "text": "printf no-submit-ok > out.txt",
                    "submit": false
                }),
                &permissions,
                &cancellation,
            )
            .await
            .unwrap();
        tokio::time::sleep(Duration::from_millis(300)).await;
        assert!(
            !dir.path().join("out.txt").exists(),
            "submit=false must not execute the line"
        );
        write
            .execute(
                json!({"session_id": session_id, "text": " "}),
                &permissions,
                &cancellation,
            )
            .await
            .unwrap();
        for _ in 0..30 {
            if dir.path().join("out.txt").is_file() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        assert_eq!(
            std::fs::read_to_string(dir.path().join("out.txt")).unwrap(),
            "no-submit-ok"
        );

        write
            .execute(
                json!({
                    "session_id": session_id,
                    "text": "while true; do printf x; sleep 0.02; done"
                }),
                &permissions,
                &cancellation,
            )
            .await
            .unwrap();
        tokio::time::sleep(Duration::from_millis(300)).await;
        let error = write
            .execute(
                json!({
                    "session_id": session_id,
                    "text": "probe",
                    "require_idle": true
                }),
                &permissions,
                &cancellation,
            )
            .await
            .unwrap_err();
        assert!(
            error.to_string().contains("still producing output"),
            "{error}"
        );

        TerminalDestroyTool::from_env()
            .execute(
                json!({"session_id": session_id}),
                &permissions,
                &cancellation,
            )
            .await
            .unwrap();
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn pty_shell_exits_when_parent_process_exits() {
        if std::env::var("ONEAGENT_PTY_HELPER").as_deref() == Ok("1") {
            return;
        }
        let exe = std::env::current_exe().unwrap();
        let output = std::process::Command::new(exe)
            .args([
                "--exact",
                "tools::terminal::tests::pty_helper_process",
                "--nocapture",
            ])
            .env("ONEAGENT_PTY_HELPER", "1")
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "helper failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let stdout = String::from_utf8_lossy(&output.stdout);
        let pid: i32 = stdout
            .lines()
            .find_map(|line| line.strip_prefix("pty_pid="))
            .expect("helper must print the PTY shell pid")
            .trim()
            .parse()
            .unwrap();
        for _ in 0..40 {
            if unsafe { libc::kill(pid, 0) } != 0 {
                return;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        unsafe {
            libc::kill(pid, libc::SIGKILL);
        }
        panic!("PTY shell {pid} survived parent exit");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn pty_helper_process() {
        if std::env::var("ONEAGENT_PTY_HELPER").as_deref() != Ok("1") {
            return;
        }
        let dir = tempfile::tempdir().unwrap();
        let runtime = tokio::runtime::Runtime::new().unwrap();
        let output = runtime
            .block_on(native_run(
                &["create".into(), dir.path().display().to_string()],
                Duration::from_secs(5),
            ))
            .unwrap();
        let value: Value = serde_json::from_slice(&output.stdout).unwrap();
        println!("pty_pid={}", value["pid"].as_i64().unwrap());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn registry_denies_terminal_tools_without_write_permission() {
        let _dir = tempfile::tempdir().unwrap();
        let mut registry = ToolRegistry::default();
        registry.register(Arc::new(TerminalExecTool::from_env()));
        let call = ToolCall {
            id: "call-1".into(),
            name: "terminal_exec".into(),
            arguments: json!({"session_id": "term-1-2-3", "command": "true"}),
        };
        let observation = registry
            .execute(&call, &PermissionSet::default(), &CancellationToken::new())
            .await;
        assert_eq!(observation.status, ToolStatus::PermissionDenied);
        assert_eq!(observation.error_code.as_deref(), Some("write_not_allowed"));
    }

    #[test]
    fn command_write_detection_is_conservative() {
        for command in [
            "ls -la",
            "jq . broken.json",
            "sha256sum notes/a.txt",
            "echo ok && ls",
            "{ jq . broken.json; echo ok; }",
            "command -v rustc || echo missing",
            "find . -name '*.rs'",
            "printf 'evidence' | sha256sum",
            "sort notes/a.txt",
        ] {
            assert!(!command_requires_write(command), "read-only: {command}");
        }
        for command in [
            "rm probe.txt",
            "cp a b",
            "jq . broken.json > out.json",
            "sed -i s/a/b/ agent.conf",
            "python3 - <<'PY'",
            "find . -delete",
            "sort -o out.txt in.txt",
            "echo hi &",
            "date -s 2026-01-01",
            "mkdir out",
            "ls && rm probe.txt",
            "uniq in.txt out.txt",
            "xxd -r in.hex out.bin",
            "find . -fprintf out.txt '%p'",
        ] {
            assert!(command_requires_write(command), "write: {command}");
        }
    }
}

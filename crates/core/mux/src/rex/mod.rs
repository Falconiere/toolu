//! The Rex driver: sessions and blocks through the `rex` CLI.
//!
//! One labeled Rex session plays herdr's workspace. Its first block plays the
//! root pane. The block's label stores the session's start directory, because
//! a shell's later `cd` would otherwise hide the worktree path. Worktrees are
//! plain `git worktree` calls, so the engines parse the same `result` objects
//! they already parse for herdr and tmux.

mod worktree;

use std::path::Path;
use std::time::{Duration, Instant};

use serde_json::Value;
use toolu_runtime::env::Env;
use toolu_runtime::process::{Spec, run};

use crate::status::{self, AgentStatus};

pub use worktree::{Worktree, WorktreeRow, session_name_for};

/// A Rex failure carrying a herdr-compatible error code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RexError {
  /// The herdr-compatible code the caller branches on.
  pub code: &'static str,
  /// What failed.
  pub message: String,
}

impl RexError {
  pub(crate) fn new(code: &'static str, message: impl Into<String>) -> RexError {
    RexError {
      code,
      message: message.into(),
    }
  }
}

/// A Rex client bound to one server address.
pub struct Rex {
  /// The `-S` address, or `None` for the default server.
  server: Option<String>,
  env: Env,
}

/// The default timeout for one `rex` command.
const TIMEOUT: Duration = Duration::from_secs(30);

/// The wait between two status polls.
const WAIT_POLL: Duration = Duration::from_millis(200);

impl Rex {
  /// A client for `env`. `TOOLU_EPIC_REX_SERVER` pins the server address and
  /// disables autostart, so a test socket cannot launch the user's server.
  #[must_use]
  pub fn new(env: &Env) -> Rex {
    Rex {
      server: env.get("TOOLU_EPIC_REX_SERVER").map(str::to_owned),
      env: env.clone(),
    }
  }

  /// Run `rex args…` and return its trimmed stdout.
  ///
  /// # Errors
  /// The command fails to start, times out, or exits non-zero.
  fn run(&self, args: &[&str]) -> Result<String, RexError> {
    let mut command = vec!["rex".to_owned(), "--color=never".to_owned()];
    if let Some(server) = &self.server {
      command.push("-S".to_owned());
      command.push(server.clone());
      command.push("--autostart=false".to_owned());
    }
    command.extend(args.iter().map(|arg| (*arg).to_owned()));
    let mut spec = Spec::new(command);
    spec.env = Some(self.env.clone());
    spec.timeout = TIMEOUT;
    let output = run(&spec).map_err(|err| RexError::new("rex", format!("{err:?}")))?;
    if output.timed_out {
      return Err(RexError::new("timeout", "rex command timed out"));
    }
    if output.exit_code != 0 {
      return Err(exit_error(output.exit_code, &output.stderr, &output.stdout));
    }
    Ok(output.stdout.trim().to_owned())
  }
}

/// Sessions: a label is the workspace id the engines store.
impl Rex {
  /// Whether a session labeled `name` exists.
  #[must_use]
  pub fn session_exists(&self, name: &str) -> bool {
    self
      .list_sessions()
      .is_ok_and(|names| names.iter().any(|label| label == name))
  }

  /// Every session label.
  ///
  /// # Errors
  /// Rex fails or its listing is not the expected JSON.
  pub fn list_sessions(&self) -> Result<Vec<String>, RexError> {
    session_labels(&self.run(&["ls", "--json"])?)
  }

  /// Create session `name` in `cwd` and return its root block id.
  ///
  /// # Errors
  /// The label already exists or Rex fails.
  pub fn create_session(&self, name: &str, cwd: &Path) -> Result<String, RexError> {
    if self.session_exists(name) {
      return Err(RexError::new(
        "workspace_exists",
        format!("session {name} exists"),
      ));
    }
    let cwd_text = cwd.to_string_lossy();
    let created = self.run(&[
      "new",
      name,
      "-c",
      cwd_text.as_ref(),
      "--json",
      "--keep-open",
      "--window",
      "main",
    ])?;
    let block = block_id_from_created(&created)?;
    let stored = std::fs::canonicalize(cwd).unwrap_or_else(|_| cwd.to_path_buf());
    self.remember_dir(&block, &stored)?;
    Ok(block)
  }

  /// Kill the session labeled `name`, ignoring a missing session.
  ///
  /// # Errors
  /// Rex fails for a reason other than the session being absent.
  pub fn kill_session(&self, name: &str) -> Result<(), RexError> {
    if !self.session_exists(name) {
      return Ok(());
    }
    self.run(&["kill", name]).map(|_| ())
  }

  /// Store `dir` on `block` so a later `cd` does not hide the start directory.
  fn remember_dir(&self, block: &str, dir: &Path) -> Result<(), RexError> {
    let text = dir.to_string_lossy();
    self
      .run(&["block", "rename", block, text.as_ref()])
      .map(|_| ())
      .map_err(|err| as_pane(block, err))
  }
}

/// Reading and writing one block.
impl Rex {
  /// The first block id of the session labeled `name`.
  ///
  /// # Errors
  /// The session is missing or Rex fails.
  pub fn first_block(&self, name: &str) -> Result<String, RexError> {
    Ok(self.block_row(name)?.0)
  }

  /// The start directory recorded on the session's root block.
  ///
  /// # Errors
  /// The session is missing or Rex fails.
  pub fn session_cwd(&self, name: &str) -> Result<String, RexError> {
    let (block, label) = self.block_row(name)?;
    if label.starts_with('/') {
      return Ok(label);
    }
    Ok(self.foreground(&block)?.cwd)
  }

  /// The process id of the program in the foreground of `block`.
  ///
  /// # Errors
  /// The block is missing or Rex fails.
  pub fn block_pid(&self, block: &str) -> Result<u32, RexError> {
    Ok(self.foreground(block)?.pid)
  }

  /// The foreground program name in `block`.
  ///
  /// # Errors
  /// The block is missing or Rex fails.
  pub fn foreground_name(&self, block: &str) -> Result<String, RexError> {
    Ok(self.foreground(block)?.name)
  }

  /// `(block id, label)` of the first block in session `name`.
  fn block_row(&self, name: &str) -> Result<(String, String), RexError> {
    let text = self
      .run(&["block", "ls", "-s", name, "--json"])
      .map_err(|err| as_pane(name, err))?;
    first_block(&text)
  }

  fn foreground(&self, block: &str) -> Result<Foreground, RexError> {
    let text = self
      .run(&["block", "call", "-b", block, "process"])
      .map_err(|err| as_pane(block, err))?;
    foreground_of(&text)
  }
}

/// Typing into a block and reading its screen.
impl Rex {
  /// Send `text` to `block`, then Enter.
  ///
  /// # Errors
  /// The block is missing or Rex fails.
  pub fn send_literal(&self, block: &str, text: &str) -> Result<(), RexError> {
    self
      .run(&["send", "-b", block, "--", text])
      .map_err(|err| as_pane(block, err))?;
    self
      .run(&["send-key", "-b", block, "enter"])
      .map(|_| ())
      .map_err(|err| as_pane(block, err))
  }

  /// Send named keys to `block`. tmux names such as `esc` are translated.
  ///
  /// # Errors
  /// The block is missing or Rex fails.
  pub fn send_keys(&self, block: &str, keys: &[&str]) -> Result<(), RexError> {
    if keys.is_empty() {
      return Ok(());
    }
    let owned: Vec<String> = keys.iter().map(|key| rex_key(key).to_owned()).collect();
    let mut args = vec!["send-key", "-b", block];
    let refs: Vec<&str> = owned.iter().map(String::as_str).collect();
    args.extend(refs);
    self
      .run(&args)
      .map(|_| ())
      .map_err(|err| as_pane(block, err))
  }

  /// The last `lines` of `block`'s screen.
  ///
  /// # Errors
  /// The block is missing or Rex fails.
  pub fn capture(&self, block: &str, lines: usize) -> Result<String, RexError> {
    let text = self
      .run(&["capture", "-b", block, "--trim", "--unwrap"])
      .map_err(|err| as_pane(block, err))?;
    Ok(last_lines(&text, lines))
  }
}

/// Agent lifecycle: start, prompt, and the fallback status.
impl Rex {
  /// Start `argv` in `block` by typing it into the block's shell.
  ///
  /// # Errors
  /// `argv` is empty, the block is missing, or Rex fails.
  pub fn start_agent(&self, block: &str, argv: &[&str]) -> Result<(), RexError> {
    if argv.is_empty() {
      return Err(RexError::new("agent_not_ready", "empty command"));
    }
    self.send_literal(block, &argv.join(" "))
  }

  /// Send `text` to the agent in `block`, then Enter.
  ///
  /// # Errors
  /// The block is missing or Rex fails.
  pub fn prompt(&self, block: &str, text: &str) -> Result<(), RexError> {
    self.send_literal(block, text)
  }

  /// The fallback status of `block`.
  ///
  /// # Errors
  /// The block is missing or Rex fails.
  pub fn block_status(&self, block: &str) -> Result<AgentStatus, RexError> {
    let foreground = self.foreground(block)?;
    let screen = self.capture(block, 40).unwrap_or_default();
    Ok(status::derive(&foreground.name, &screen))
  }

  /// Poll `block` until its status is one of `until`.
  ///
  /// # Errors
  /// The block is missing, Rex fails, or `timeout` passes first.
  pub fn wait(
    &self,
    block: &str,
    until: &[AgentStatus],
    timeout: Duration,
  ) -> Result<AgentStatus, RexError> {
    let deadline = Instant::now() + timeout;
    loop {
      let status = self.block_status(block)?;
      if until.contains(&status) {
        return Ok(status);
      }
      if Instant::now() >= deadline {
        return Err(RexError::new(
          "timeout",
          format!("block {block} did not reach the wanted status in time"),
        ));
      }
      std::thread::sleep(WAIT_POLL.min(deadline.saturating_duration_since(Instant::now())));
    }
  }
}

/// The foreground program Rex reports for a block.
struct Foreground {
  name: String,
  pid: u32,
  cwd: String,
}

fn exit_error(status: i32, stderr: &str, stdout: &str) -> RexError {
  let message = if stderr.trim().is_empty() {
    stdout.trim()
  } else {
    stderr.trim()
  };
  let code = match status {
    3 => "not_found",
    4 => "unreachable",
    _ => "rex",
  };
  RexError::new(code, message.to_owned())
}

fn as_pane(target: &str, err: RexError) -> RexError {
  if err.code == "not_found" {
    return RexError::new(
      "pane_not_found",
      format!("no pane for {target}: {}", err.message),
    );
  }
  err
}

/// Rex key name for a tmux-style or engine key name.
fn rex_key(key: &str) -> &str {
  match key {
    "enter" | "Enter" | "Return" | "C-m" => "enter",
    "esc" | "escape" | "Escape" => "escape",
    "C-c" | "ctrl-c" => "ctrl+c",
    other => other,
  }
}

fn last_lines(text: &str, lines: usize) -> String {
  let kept: Vec<&str> = text.lines().rev().take(lines).collect();
  kept.into_iter().rev().collect::<Vec<_>>().join("\n")
}

fn parse_json(text: &str) -> Result<Value, RexError> {
  serde_json::from_str(text).map_err(|err| {
    RexError::new(
      "rex",
      format!(
        "JSON: {err}: {}",
        text.chars().take(200).collect::<String>()
      ),
    )
  })
}

pub(crate) fn block_id_from_created(text: &str) -> Result<String, RexError> {
  let value = parse_json(text)?;
  value
    .pointer("/initial_windows/0/block_ids/0")
    .and_then(Value::as_str)
    .map(str::to_owned)
    .ok_or_else(|| RexError::new("rex", "session JSON has no block id"))
}

pub(crate) fn session_labels(text: &str) -> Result<Vec<String>, RexError> {
  let value = parse_json(text)?;
  let rows = value
    .get("sessions")
    .and_then(Value::as_array)
    .ok_or_else(|| RexError::new("rex", "session list has no sessions array"))?;
  Ok(
    rows
      .iter()
      .filter_map(|row| row.get("label").and_then(Value::as_str).map(str::to_owned))
      .collect(),
  )
}

pub(crate) fn first_block(text: &str) -> Result<(String, String), RexError> {
  let value = parse_json(text)?;
  let row = value
    .get("blocks")
    .and_then(Value::as_array)
    .and_then(|rows| rows.first())
    .ok_or_else(|| RexError::new("pane_not_found", "session has no block"))?;
  let id = row
    .get("block_id")
    .and_then(Value::as_str)
    .ok_or_else(|| RexError::new("rex", "block list has no block id"))?;
  let label = row.get("label").and_then(Value::as_str).unwrap_or("");
  Ok((id.to_owned(), label.to_owned()))
}

fn foreground_of(text: &str) -> Result<Foreground, RexError> {
  let value = parse_json(text)?;
  let node = value
    .get("foreground")
    .or_else(|| value.get("child"))
    .ok_or_else(|| RexError::new("rex", "process JSON has no foreground"))?;
  let pid = node
    .get("pid")
    .and_then(Value::as_u64)
    .and_then(|pid| u32::try_from(pid).ok())
    .ok_or_else(|| RexError::new("rex", "process JSON has no pid"))?;
  Ok(Foreground {
    name: node
      .get("name")
      .and_then(Value::as_str)
      .unwrap_or("")
      .to_owned(),
    pid,
    cwd: node
      .get("cwd")
      .and_then(Value::as_str)
      .unwrap_or("")
      .to_owned(),
  })
}

#[cfg(test)]
#[path = "tests/parse_test.rs"]
mod parse_tests;

#[cfg(test)]
#[path = "tests/live_test.rs"]
mod live_tests;

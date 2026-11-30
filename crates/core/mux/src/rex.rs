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

use toolu_runtime::env::Env;
use toolu_runtime::process::{Spec, run};

use crate::status::{self, AgentStatus};
use parse::{
  Foreground, address_from_created, as_pane, exit_error, first_block as parse_first_block,
  foreground_of, last_lines, rex_key, sessions,
};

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

/// An engine must address workers independently of the Rex pane that started it.
pub fn unscoped_env(env: &Env) -> Env {
  Env::from_pairs(
    env
      .vars()
      .filter(|(key, _)| !matches!(*key, "REX_BLOCK" | "REX_SESSION")),
  )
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
      env: unscoped_env(env),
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
      .session_rows()
      .is_ok_and(|rows| rows.iter().any(|(id, label)| id == name || label == name))
  }

  /// Every session label.
  ///
  /// # Errors
  /// Rex fails or its listing is not the expected JSON.
  pub fn list_sessions(&self) -> Result<Vec<String>, RexError> {
    Ok(
      self
        .session_rows()?
        .into_iter()
        .map(|(_, label)| label)
        .collect(),
    )
  }

  /// Immutable session IDs and their current display labels.
  ///
  /// # Errors
  /// Rex fails or returns malformed session data.
  pub fn session_rows(&self) -> Result<Vec<(String, String)>, RexError> {
    sessions(&self.run(&["ls", "--json"])?)
  }

  /// Create session `name` in `cwd` and return its root block id.
  ///
  /// # Errors
  /// The label already exists or Rex fails.
  pub fn create_session(&self, name: &str, cwd: &Path) -> Result<String, RexError> {
    self.create_address(name, cwd).map(|(_, block)| block)
  }

  fn create_address(&self, name: &str, cwd: &Path) -> Result<(String, String), RexError> {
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
    let (session, block) = address_from_created(&created)?;
    let stored = std::fs::canonicalize(cwd).unwrap_or_else(|_| cwd.to_path_buf());
    self.remember_dir(&block, &stored)?;
    Ok((session, block))
  }

  /// Kill the session labeled `name`, ignoring a missing session.
  ///
  /// # Errors
  /// Rex fails for a reason other than the session being absent.
  pub fn kill_session(&self, name: &str) -> Result<(), RexError> {
    match self.run(&["kill", name]) {
      Err(err) if err.code == "not_found" => Ok(()),
      result => result.map(|_| ()),
    }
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

  /// Candidate foreground executable names in invocation order: argv0, process name, invoked path basename.
  ///
  /// # Errors
  /// The block is missing or Rex fails.
  pub fn foreground_names(&self, block: &str) -> Result<[String; 3], RexError> {
    let fg = self.foreground(block)?;
    Ok([fg.argv0, fg.name, fg.invoked_as])
  }

  /// `(block id, label)` of the first block in session `name`.
  fn block_row(&self, name: &str) -> Result<(String, String), RexError> {
    let text = self
      .run(&["block", "ls", "-s", name, "--json"])
      .map_err(|err| as_pane(name, err))?;
    parse_first_block(&text)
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

mod parse;

#[cfg(test)]
#[path = "tests/rex_live_test.rs"]
mod live_tests;

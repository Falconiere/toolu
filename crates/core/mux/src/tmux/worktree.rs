//! Worktree operations: plain `git worktree` plus one tmux session each.

use std::path::Path;

use serde_json::{Value, json};

use super::{Tmux, TmuxError};
use crate::git_worktree;

/// A worktree row, as `worktree.list` returns it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorktreeRow {
  /// The branch checked out, or empty for a detached worktree.
  pub branch: String,
  /// The worktree path.
  pub path: String,
  /// The tmux session name, when one is open for this worktree.
  pub open_workspace_id: Option<String>,
}

/// A created or opened worktree, as `worktree.create` / `worktree.open` return it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Worktree {
  /// The worktree path.
  pub path: String,
  /// The tmux session name (the "workspace id").
  pub workspace_id: String,
  /// The first pane id (the "root pane").
  pub pane_id: String,
}

impl Worktree {
  /// The herdr `result` object for a create/open reply.
  #[must_use]
  pub fn to_value(&self) -> Value {
    json!({
      "worktree": {"path": self.path},
      "workspace": {"workspace_id": self.workspace_id},
      "root_pane": {"pane_id": self.pane_id},
    })
  }
}

impl Tmux {
  /// Create a worktree for `branch` under `cwd` and open a session for it.
  ///
  /// # Errors
  /// git or tmux fails.
  pub fn create_worktree(
    &self,
    cwd: &Path,
    branch: &str,
    base: &str,
    label: &str,
  ) -> Result<Worktree, TmuxError> {
    let path = git_worktree::add(&self.env, cwd, branch, base, label)
      .map_err(|err| TmuxError::new("git", err))?;
    self.open_session_at(&path, label)
  }

  /// Open a session for an existing worktree at `path`.
  ///
  /// # Errors
  /// The worktree is missing or tmux fails.
  pub fn open_worktree(&self, path: &Path, label: &str) -> Result<Worktree, TmuxError> {
    let path = std::fs::canonicalize(path).map_err(|err| {
      TmuxError::new(
        "worktree_not_found",
        format!("no worktree at {}: {err}", path.display()),
      )
    })?;
    self.open_session_at(&path, label)
  }

  /// A new session for `label` at the already-canonical `path`, as a [`Worktree`].
  fn open_session_at(&self, path: &Path, label: &str) -> Result<Worktree, TmuxError> {
    let session = session_name_for(label);
    self.create_session(&session, path)?;
    let pane_id = self.first_pane(&session)?;
    Ok(Worktree {
      path: path.to_string_lossy().into_owned(),
      workspace_id: session,
      pane_id,
    })
  }

  /// Remove the session for `workspace_id` and its worktree. `git worktree
  /// remove` is run from the worktree itself, so no repository root is needed.
  ///
  /// # Errors
  /// git or tmux fails.
  pub fn remove_worktree(&self, workspace_id: &str, force: bool) -> Result<(), TmuxError> {
    let path = self.session_cwd(workspace_id)?;
    self.kill_session(workspace_id)?;
    git_worktree::remove(&self.env, &path, force).map_err(|err| TmuxError::new("git", err))
  }

  /// The worktrees of the repository at `cwd`, with their open sessions.
  ///
  /// # Errors
  /// git or tmux fails.
  pub fn list_worktrees(&self, cwd: &Path) -> Result<Vec<WorktreeRow>, TmuxError> {
    let text = git_worktree::run_git(&self.env, cwd, &["worktree", "list", "--porcelain"])
      .map_err(|err| TmuxError::new("git", err))?;
    Ok(
      text
        .split("\n\n")
        .filter_map(|block| self.parse_worktree_block(block))
        .collect(),
    )
  }

  /// One `worktree list --porcelain` entry, blank lines stripped by the caller.
  fn parse_worktree_block(&self, block: &str) -> Option<WorktreeRow> {
    let (path, branch) = git_worktree::porcelain(block)?;
    Some(WorktreeRow {
      branch,
      path: path.clone(),
      open_workspace_id: self.session_for_path(&path),
    })
  }

  /// The session whose start directory is `path`, when one exists.
  fn session_for_path(&self, path: &str) -> Option<String> {
    let text = self
      .run(&["list-sessions", "-F", "#{session_name}@#{session_path}"])
      .ok()?;
    text.lines().find_map(|line| {
      let (name, dir) = line.split_once('@')?;
      (dir == path).then(|| name.to_owned())
    })
  }

  /// The start directory of session `name`.
  ///
  /// # Errors
  /// The session is missing or tmux fails.
  pub fn session_cwd(&self, name: &str) -> Result<String, TmuxError> {
    let text = self.run(&["list-sessions", "-F", "#{session_name}@#{session_path}"])?;
    text
      .lines()
      .find_map(|line| {
        let (session, dir) = line.split_once('@')?;
        (session == name).then(|| dir.to_owned())
      })
      .ok_or_else(|| TmuxError::new("workspace_not_found", format!("no session {name}")))
  }
}

/// A tmux session name for a worktree label, safe for tmux (no `.` or `:`).
fn session_name_for(label: &str) -> String {
  git_worktree::session_label(label)
}

#[cfg(test)]
#[path = "tests/worktree_test.rs"]
mod tests;

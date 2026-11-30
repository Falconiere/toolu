//! Worktree operations: plain `git worktree` plus one Rex session each.

use std::path::Path;

use serde_json::{Value, json};

use super::{Rex, RexError};
use crate::git_worktree;

/// A worktree row, as `worktree.list` returns it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorktreeRow {
  /// The branch checked out, or empty for a detached worktree.
  pub branch: String,
  /// The worktree path.
  pub path: String,
  /// The immutable Rex session ID, when one is open for this worktree.
  pub open_workspace_id: Option<String>,
}

/// A created or opened worktree, as `worktree.create` / `worktree.open` return it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Worktree {
  /// The worktree path.
  pub path: String,
  /// The immutable Rex session ID (the workspace id).
  pub workspace_id: String,
  /// The root block id (the root pane).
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

impl Rex {
  /// Create a worktree for `branch` under `cwd` and open a session for it.
  ///
  /// # Errors
  /// git or Rex fails.
  pub fn create_worktree(
    &self,
    cwd: &Path,
    branch: &str,
    base: &str,
    label: &str,
  ) -> Result<Worktree, RexError> {
    let path = git_worktree::add(&self.env, cwd, branch, base, label)
      .map_err(|err| RexError::new("git", err))?;
    self.open_session_at(&path, label)
  }

  /// Open a session for an existing worktree at `path`.
  ///
  /// # Errors
  /// The worktree is missing or Rex fails.
  pub fn open_worktree(&self, path: &Path, label: &str) -> Result<Worktree, RexError> {
    let path = std::fs::canonicalize(path).map_err(|err| {
      RexError::new(
        "worktree_not_found",
        format!("no worktree at {}: {err}", path.display()),
      )
    })?;
    self.open_session_at(&path, label)
  }

  /// Remove the session for `workspace_id` and its worktree.
  ///
  /// # Errors
  /// git or Rex fails.
  pub fn remove_worktree(&self, workspace_id: &str, force: bool) -> Result<(), RexError> {
    let path = self.session_cwd(workspace_id).map_err(|err| {
      if err.code == "pane_not_found" {
        return RexError::new("workspace_not_found", format!("no session {workspace_id}"));
      }
      err
    })?;
    self.kill_session(workspace_id)?;
    git_worktree::remove(&self.env, &path, force).map_err(|err| RexError::new("git", err))
  }

  /// The worktrees of the repository at `cwd`, with their open sessions.
  ///
  /// # Errors
  /// git or Rex fails.
  pub fn list_worktrees(&self, cwd: &Path) -> Result<Vec<WorktreeRow>, RexError> {
    let text = git_worktree::run_git(&self.env, cwd, &["worktree", "list", "--porcelain"])
      .map_err(|err| RexError::new("git", err))?;
    Ok(
      text
        .split("\n\n")
        .filter_map(|block| self.parse_worktree_block(block))
        .collect(),
    )
  }

  fn open_session_at(&self, path: &Path, label: &str) -> Result<Worktree, RexError> {
    let session = session_name_for(label);
    let (workspace_id, pane_id) = self.create_address(&session, path)?;
    Ok(Worktree {
      path: path.to_string_lossy().into_owned(),
      workspace_id,
      pane_id,
    })
  }

  fn parse_worktree_block(&self, block: &str) -> Option<WorktreeRow> {
    let (path, branch) = git_worktree::porcelain(block)?;
    Some(WorktreeRow {
      branch,
      path: path.clone(),
      open_workspace_id: self.session_for_path(&path),
    })
  }

  /// The session whose recorded start directory is `path`.
  fn session_for_path(&self, path: &str) -> Option<String> {
    let rows = self.session_rows().ok()?;
    rows.into_iter().map(|(id, _)| id).find(|name| {
      self
        .session_cwd(name)
        .is_ok_and(|dir| same_path(&dir, path))
    })
  }
}

fn same_path(left: &str, right: &str) -> bool {
  match (std::fs::canonicalize(left), std::fs::canonicalize(right)) {
    (Ok(left), Ok(right)) => left == right,
    _ => left == right,
  }
}

/// A immutable Rex session ID for a worktree label.
pub fn session_name_for(label: &str) -> String {
  git_worktree::session_label(label)
}

#[cfg(test)]
#[path = "tests/name_test.rs"]
mod tests;

//! Shapes both pane-manager backends return for the same herdr call.

use serde_json::{Value, json};
use toolu_mux::status::AgentStatus;

use crate::herdr::Call;

/// An agent-level call, borrowed from [`Call`].
pub(crate) enum AgentCall<'a> {
  /// `agent.start`.
  Start {
    /// Host kind.
    kind: &'a str,
    /// Pane or block id.
    pane_id: &'a str,
    /// Arguments after the host binary.
    args: &'a [String],
  },
  /// `agent.prompt` with no wait.
  Prompt {
    /// Issue key or pane id.
    target: &'a str,
    /// Text to send.
    text: &'a str,
  },
  /// `agent.read`.
  Read {
    /// Issue key or pane id.
    target: &'a str,
  },
  /// `agent.send_keys`.
  SendKeys {
    /// Issue key or pane id.
    target: &'a str,
    /// Key names.
    keys: &'a [String],
  },
  /// `agent.wait`.
  Wait {
    /// Issue key or pane id.
    target: &'a str,
    /// Status words to wait for.
    until: &'a [String],
    /// Deadline in milliseconds.
    timeout_ms: u64,
  },
  /// `agent.prompt` that also waits.
  PromptWait {
    /// Issue key or pane id.
    target: &'a str,
    /// Text to send.
    text: &'a str,
    /// Status words to wait for.
    until: &'a [String],
    /// Deadline in milliseconds.
    timeout_ms: u64,
  },
}

/// The agent-level view of `call`, or `None` when a workspace call should run.
pub(crate) fn as_agent(call: &Call) -> Option<AgentCall<'_>> {
  Some(match call {
    Call::Start {
      kind,
      pane_id,
      args,
      ..
    } => AgentCall::Start {
      kind,
      pane_id,
      args,
    },
    Call::Prompt { target, text } => AgentCall::Prompt { target, text },
    Call::Read { target } => AgentCall::Read { target },
    Call::SendKeys { target, keys } => AgentCall::SendKeys { target, keys },
    Call::Wait {
      target,
      until,
      timeout_ms,
    } => AgentCall::Wait {
      target,
      until,
      timeout_ms: *timeout_ms,
    },
    Call::PromptWait {
      target,
      text,
      until,
      timeout_ms,
    } => AgentCall::PromptWait {
      target,
      text,
      until,
      timeout_ms: *timeout_ms,
    },
    Call::Create { .. }
    | Call::Remove { .. }
    | Call::Notify { .. }
    | Call::WorkspaceList
    | Call::WorktreeList { .. }
    | Call::WorktreeOpen { .. }
    | Call::PaneList { .. }
    | Call::PaneInfo { .. }
    | Call::AgentList => return None,
  })
}

/// A worktree create call has every field the drivers need.
pub(crate) struct NewWorktree<'a> {
  /// Repository the worktree is added beside.
  pub cwd: &'a str,
  /// Branch to create.
  pub branch: &'a str,
  /// Branch the new branch starts from.
  pub base: &'a str,
  /// Worktree directory name and session label.
  pub label: &'a str,
}

/// The four create fields, or which one is missing.
///
/// # Errors
/// A required field is absent.
pub(crate) fn new_worktree<'a>(
  cwd: Option<&'a String>,
  branch: Option<&'a String>,
  base: Option<&'a String>,
  label: Option<&'a String>,
) -> Result<NewWorktree<'a>, String> {
  let need = |field: &str| format!("worktree.create needs {field}");
  Ok(NewWorktree {
    cwd: cwd.map(String::as_str).ok_or_else(|| need("cwd"))?,
    branch: branch.map(String::as_str).ok_or_else(|| need("branch"))?,
    base: base.map(String::as_str).ok_or_else(|| need("base"))?,
    label: label.map(String::as_str).ok_or_else(|| need("label"))?,
  })
}

/// The herdr `worktrees` array.
pub(crate) fn worktree_rows(rows: Vec<(String, String, Option<String>)>) -> Value {
  let worktrees: Vec<Value> = rows
    .into_iter()
    .map(|(branch, path, open_workspace_id)| {
      json!({
        "branch": branch,
        "path": path,
        "open_workspace_id": open_workspace_id,
      })
    })
    .collect();
  json!({"worktrees": worktrees})
}

/// A herdr status word the engines already use.
pub(crate) fn parse_status(status: &str) -> Option<AgentStatus> {
  match status {
    "idle" => Some(AgentStatus::Idle),
    "working" => Some(AgentStatus::Working),
    "blocked" => Some(AgentStatus::Blocked),
    "done" => Some(AgentStatus::Done),
    _ => None,
  }
}
// Muse's launcher execs the versioned binary, so even argv0 has the release suffix.
fn foreground_host(name: &str) -> Option<crate::hosts::HostKind> {
  static MUSE_RELEASE: std::sync::LazyLock<Option<regex::Regex>> = std::sync::LazyLock::new(|| {
    regex::Regex::new(r"^muse-bin-[0-9]+\.[0-9]+\.[0-9]+-R[0-9]+(?:\.[0-9]+)?$").ok()
  });
  crate::hosts::parse_host_kind(name).or_else(|| {
    MUSE_RELEASE
      .as_ref()?
      .is_match(name)
      .then_some(crate::hosts::HostKind::Muse)
  })
}

/// A launch row. A shell is not an agent. A known host is idle unless blocked.
pub(crate) fn listed_row<'a>(
  session: &str,
  foreground: impl IntoIterator<Item = &'a str>,
  screen: &str,
  pane_id: &str,
  cwd: &str,
) -> Option<Value> {
  let name = session
    .strip_prefix("toolu-")
    .filter(|name| !name.is_empty())?;
  let kind = foreground.into_iter().find_map(foreground_host)?;
  let derived = toolu_mux::status::derive(kind.name(), screen);
  let status = if derived == AgentStatus::Blocked {
    AgentStatus::Blocked
  } else {
    AgentStatus::Idle
  };
  Some(json!({
    "name": name,
    "agent": kind.name(),
    "pane_id": pane_id,
    "cwd": cwd,
    "agent_status": status.as_str(),
    "terminal_title_stripped": Value::Null,
  }))
}

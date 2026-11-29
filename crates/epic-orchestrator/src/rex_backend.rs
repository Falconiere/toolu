//! Maps one herdr [`Call`] onto the Rex driver, answering with the same
//! `result`/`error` JSON shapes the herdr socket and the tmux backend return.

use std::path::Path;
use std::time::Duration;

use serde_json::{Value, json};
use toolu_mux::rex::{Rex, RexError};
use toolu_mux::status::AgentStatus;
use toolu_runtime::env::Env;

use crate::herdr::Call;
use crate::hosts::{HostKind, parse_host_kind};

/// Run `call` against Rex and return herdr-shaped reply text.
pub(crate) fn execute(call: &Call, env: &Env) -> String {
  render(dispatch(&Rex::new(env), call))
}

enum Reply {
  Object(Value),
  Text(String),
}

fn dispatch(rex: &Rex, call: &Call) -> Result<Reply, RexError> {
  dispatch_agent(rex, call).unwrap_or_else(|| dispatch_workspace(rex, call))
}

fn dispatch_agent(rex: &Rex, call: &Call) -> Option<Result<Reply, RexError>> {
  use crate::pane_call::AgentCall;
  let agent = crate::pane_call::as_agent(call)?;
  Some(match agent {
    AgentCall::Start {
      kind,
      pane_id,
      args,
    } => start(rex, kind, pane_id, args).map(Reply::Object),
    AgentCall::Prompt { target, text } => {
      prompt(rex, target, text).map(|()| Reply::Object(json!({})))
    }
    AgentCall::Read { target } => read(rex, target).map(Reply::Text),
    AgentCall::SendKeys { target, keys } => send_keys(rex, target, keys).map(Reply::Object),
    AgentCall::Wait {
      target,
      until,
      timeout_ms,
    } => wait(rex, target, until, timeout_ms).map(|_| Reply::Object(json!({}))),
    AgentCall::PromptWait {
      target,
      text,
      until,
      timeout_ms,
    } => prompt_wait(rex, target, text, until, timeout_ms).map(|_| Reply::Object(json!({}))),
  })
}

fn dispatch_workspace(rex: &Rex, call: &Call) -> Result<Reply, RexError> {
  match call {
    Call::Create {
      cwd,
      branch,
      base,
      label,
      ..
    } => create(
      rex,
      cwd.as_ref(),
      branch.as_ref(),
      base.as_ref(),
      label.as_ref(),
    )
    .map(Reply::Object),
    Call::Remove {
      workspace_id,
      force,
    } => rex
      .remove_worktree(workspace_id, *force)
      .map(|()| Reply::Object(json!({}))),
    Call::Notify { .. } => Ok(Reply::Object(json!({}))),
    Call::WorkspaceList => Ok(Reply::Object(json!({"workspaces": []}))),
    Call::WorktreeList { cwd } => list_worktrees(rex, cwd).map(Reply::Object),
    Call::WorktreeOpen { path, label, .. } => rex
      .open_worktree(Path::new(path), label)
      .map(|worktree| Reply::Object(worktree.to_value())),
    Call::PaneList { workspace_id } => pane_list(rex, workspace_id).map(Reply::Object),
    Call::PaneInfo { pane_id } => rex
      .block_pid(pane_id)
      .map(|pid| Reply::Object(json!({"process_info": {"shell_pid": pid}}))),
    Call::AgentList => agent_list(rex).map(Reply::Object),
    Call::Start { .. }
    | Call::Prompt { .. }
    | Call::Read { .. }
    | Call::SendKeys { .. }
    | Call::Wait { .. }
    | Call::PromptWait { .. } => Err(RexError {
      code: "rex",
      message: "internal: an agent-level call reached dispatch_workspace".to_owned(),
    }),
  }
}

fn send_keys(rex: &Rex, target: &str, keys: &[String]) -> Result<Value, RexError> {
  let block = block_of(rex, target)?;
  let keys: Vec<&str> = keys.iter().map(String::as_str).collect();
  rex
    .send_keys(&block, &keys)
    .map(|()| json!({}))
    .map_err(agent_scoped)
}

fn prompt(rex: &Rex, target: &str, text: &str) -> Result<(), RexError> {
  let block = block_of(rex, target)?;
  rex.prompt(&block, text).map_err(agent_scoped)
}

fn read(rex: &Rex, target: &str) -> Result<String, RexError> {
  let block = block_of(rex, target)?;
  rex.capture(&block, 15).map_err(agent_scoped)
}

fn prompt_wait(
  rex: &Rex,
  target: &str,
  text: &str,
  until: &[String],
  timeout_ms: u64,
) -> Result<AgentStatus, RexError> {
  prompt(rex, target, text)?;
  wait(rex, target, until, timeout_ms)
}

/// An issue key names the session `toolu-{key}`. A `block:` id is already a pane.
fn block_of(rex: &Rex, target: &str) -> Result<String, RexError> {
  if target.starts_with("block:") {
    return Ok(target.to_owned());
  }
  rex
    .first_block(&toolu_mux::rex::session_name_for(target))
    .map_err(agent_scoped)
}

fn start(rex: &Rex, kind: &str, pane_id: &str, args: &[String]) -> Result<Value, RexError> {
  let mut command = vec![host_binary(kind)];
  command.extend(args.iter().map(String::as_str));
  rex
    .start_agent(pane_id, &command)
    .map(|()| json!({}))
    .map_err(agent_scoped)
}

fn host_binary(kind: &str) -> &str {
  match parse_host_kind(kind) {
    Some(HostKind::Cursor) => "cursor-agent",
    Some(HostKind::Claude | HostKind::Codex | HostKind::Muse | HostKind::Grok) | None => kind,
  }
}

fn create(
  rex: &Rex,
  cwd: Option<&String>,
  branch: Option<&String>,
  base: Option<&String>,
  label: Option<&String>,
) -> Result<Value, RexError> {
  let fields =
    crate::pane_call::new_worktree(cwd, branch, base, label).map_err(|message| RexError {
      code: "worktree_not_found",
      message,
    })?;
  rex
    .create_worktree(
      Path::new(fields.cwd),
      fields.branch,
      fields.base,
      fields.label,
    )
    .map(|worktree| worktree.to_value())
}

fn list_worktrees(rex: &Rex, cwd: &str) -> Result<Value, RexError> {
  let rows = rex.list_worktrees(Path::new(cwd))?;
  let rows = rows
    .into_iter()
    .map(|row| (row.branch, row.path, row.open_workspace_id))
    .collect();
  Ok(crate::pane_call::worktree_rows(rows))
}

fn pane_list(rex: &Rex, workspace_id: &str) -> Result<Value, RexError> {
  let pane_id = rex.first_block(workspace_id)?;
  Ok(json!({"panes": [{"pane_id": pane_id}]}))
}

fn agent_list(rex: &Rex) -> Result<Value, RexError> {
  let sessions = rex.list_sessions()?;
  let agents: Vec<Value> = sessions
    .iter()
    .filter_map(|name| agent_row(rex, name))
    .collect();
  Ok(json!({"agents": agents}))
}

fn agent_row(rex: &Rex, session: &str) -> Option<Value> {
  let pane_id = rex.first_block(session).ok()?;
  let cwd = rex.session_cwd(session).ok()?;
  let foreground = rex.foreground_name(&pane_id).ok()?;
  let screen = rex.capture(&pane_id, 40).unwrap_or_default();
  listed_row(session, &foreground, &screen, &pane_id, &cwd)
}

/// A launch row. A shell is not an agent. A known host is idle unless blocked.
fn listed_row(
  session: &str,
  foreground: &str,
  screen: &str,
  pane_id: &str,
  cwd: &str,
) -> Option<Value> {
  let name = session
    .strip_prefix("toolu-")
    .filter(|name| !name.is_empty())?;
  let kind = parse_host_kind(foreground)?;
  let derived = toolu_mux::status::derive(foreground, screen);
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

fn wait(
  rex: &Rex,
  target: &str,
  until: &[String],
  timeout_ms: u64,
) -> Result<AgentStatus, RexError> {
  let block = block_of(rex, target)?;
  let wanted: Vec<AgentStatus> = until
    .iter()
    .filter_map(|status| crate::pane_call::parse_status(status))
    .collect();
  rex
    .wait(&block, &wanted, Duration::from_millis(timeout_ms))
    .map_err(agent_scoped)
}

fn agent_scoped(err: RexError) -> RexError {
  if err.code == "pane_not_found" {
    return RexError {
      code: "agent_not_found",
      message: err.message,
    };
  }
  err
}

fn render(result: Result<Reply, RexError>) -> String {
  match result {
    Ok(Reply::Text(text)) => text,
    Ok(Reply::Object(value)) => value.to_string(),
    Err(err) => json!({"error": {"code": err.code, "message": err.message}}).to_string(),
  }
}

#[cfg(test)]
#[path = "tests/rex_backend_test.rs"]
mod tests;

use serde_json::Value;

use super::RexError;

/// The foreground program Rex reports for a block.
pub(super) struct Foreground {
  pub(super) argv0: String,
  pub(super) name: String,
  pub(super) invoked_as: String,
  pub(super) pid: u32,
  pub(super) cwd: String,
}

pub(super) fn exit_error(status: i32, stderr: &str, stdout: &str) -> RexError {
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

pub(super) fn as_pane(target: &str, err: RexError) -> RexError {
  if err.code == "not_found" {
    return RexError::new(
      "pane_not_found",
      format!("no pane for {target}: {}", err.message),
    );
  }
  err
}

/// Rex key name for a tmux-style or engine key name.
pub(super) fn rex_key(key: &str) -> &str {
  match key {
    "enter" | "Enter" | "Return" | "C-m" => "enter",
    "esc" | "escape" | "Escape" => "escape",
    "C-c" | "ctrl-c" => "ctrl+c",
    other => other,
  }
}

pub(super) fn last_lines(text: &str, lines: usize) -> String {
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

pub(crate) fn address_from_created(text: &str) -> Result<(String, String), RexError> {
  let value = parse_json(text)?;
  let session = value
    .get("session_id")
    .and_then(Value::as_str)
    .ok_or_else(|| RexError::new("rex", "session JSON has no session id"))?;
  value
    .pointer("/initial_windows/0/block_ids/0")
    .and_then(Value::as_str)
    .map(|block| (session.to_owned(), block.to_owned()))
    .ok_or_else(|| RexError::new("rex", "session JSON has no block id"))
}

pub(crate) fn sessions(text: &str) -> Result<Vec<(String, String)>, RexError> {
  let value = parse_json(text)?;
  let rows = value
    .get("sessions")
    .and_then(Value::as_array)
    .ok_or_else(|| RexError::new("rex", "session list has no sessions array"))?;
  Ok(
    rows
      .iter()
      .filter_map(|row| {
        Some((
          row.get("session_id")?.as_str()?.to_owned(),
          row.get("label")?.as_str()?.to_owned(),
        ))
      })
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

pub(super) fn foreground_of(text: &str) -> Result<Foreground, RexError> {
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
  let basename = |key| {
    node
      .get(key)
      .and_then(Value::as_str)
      .and_then(|s| std::path::Path::new(s).file_name()?.to_str())
      .unwrap_or_default()
      .to_owned()
  };
  Ok(Foreground {
    argv0: basename("argv0"),
    invoked_as: basename("invoked_path"),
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
mod tests;

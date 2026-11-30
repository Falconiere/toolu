//! Confirm a turn in the active composer before reporting delivery.

use std::time::Duration;

use serde_json::{Value, json};

use super::{Rex, RexError};

const SETTLE: Duration = Duration::from_millis(160);
const POLLS: usize = 8;

impl Rex {
  /// Paste one prompt and confirm that Enter cleared the agent's composer.
  ///
  /// # Errors
  /// The block is missing, Rex fails, or submission cannot be confirmed.
  pub fn prompt(&self, block: &str, text: &str) -> Result<(), RexError> {
    let text = text.replace("\r\n", "\n");
    if text.trim().is_empty()
      || text
        .chars()
        .any(|c| c.is_control() && !matches!(c, '\t' | '\n'))
    {
      return Err(RexError::new(
        "invalid_prompt",
        "expected printable prompt text",
      ));
    }
    let rows = self.screen_rows(block)?;
    let input = self.terminal_info(block, "input_mode", &json!({}))?;
    let foreground = self.foreground(block)?;
    if crate::status::derive(&foreground.name, "") != crate::status::AgentStatus::Working {
      return Err(stalled(block, "no foreground program"));
    }
    if input.get("canonical").and_then(Value::as_bool) == Some(true) {
      if input.get("echo").and_then(Value::as_bool) != Some(true) || text.contains('\n') {
        return Err(stalled(block, "no active multiline composer"));
      }
      return self.prompt_line(block, &text, rows, foreground.pid);
    }
    let baseline = self.viewport(block, rows)?;
    let (prefix, idle) = composer(&baseline).ok_or_else(|| stalled(block, "no active composer"))?;
    self.paste(block, &text)?;
    verify(
      || {
        std::thread::sleep(SETTLE);
        let screen = self.viewport(block, rows)?;
        Ok(observe(&screen, prefix, idle, &text))
      },
      || self.send_keys(block, &["enter"]),
    )
    .map_err(|error| stalled(block, &error.message))
  }

  fn paste(&self, block: &str, text: &str) -> Result<(), RexError> {
    let modes = self.terminal_info(block, "modes", &json!({}))?;
    let bracketed = modes
      .get("modes")
      .and_then(Value::as_array)
      .is_some_and(|modes| {
        modes.iter().any(|mode| {
          mode.get("name").and_then(Value::as_str) == Some("bracketed_paste")
            && mode.get("set").and_then(Value::as_bool) == Some(true)
        })
      });
    let paste = if bracketed {
      format!("\x1b[200~{text}\x1b[201~")
    } else {
      text.to_owned()
    };
    self
      .type_text(block, &paste)
      .map_err(|e| stalled(block, &e.message))
  }

  // A canonical terminal submits a line on Enter. Verify its echo before sending that key.
  fn prompt_line(&self, block: &str, text: &str, rows: usize, pid: u32) -> Result<(), RexError> {
    let baseline = self.viewport(block, rows)?;
    self
      .type_text(block, text)
      .map_err(|e| stalled(block, &e.message))?;
    for _ in 0..POLLS {
      std::thread::sleep(SETTLE);
      let screen = self
        .viewport(block, rows)
        .map_err(|e| stalled(block, &e.message))?;
      if screen.trim_end() == baseline.trim_end() || !screen.trim_end().ends_with(text.trim_end()) {
        continue;
      }
      if self.block_pid(block).ok() != Some(pid) {
        break;
      }
      return self
        .send_keys(block, &["enter"])
        .map_err(|e| stalled(block, &e.message));
    }
    Err(stalled(block, "no input echo from foreground program"))
  }
}

fn stalled(block: &str, reason: &str) -> RexError {
  RexError::new(
    "agent_prompt_stalled",
    format!("prompt submission unconfirmed in {block}: {reason}"),
  )
}

// A submitted message can retain its marker in history. Keep the editor's indentation and border.
fn composer(screen: &str) -> Option<(&str, &str)> {
  screen.lines().rev().find_map(|line| {
    let start = line.trim_start_matches([' ', '│', '┃']);
    let marker = start.chars().next()?;
    if !matches!(marker, '›' | '❯' | '>' | '⟩' | '❱' | '→') {
      return None;
    }
    let end = line.len() - start.len() + marker.len_utf8();
    let (prefix, content) = line.split_at(end);
    Some((prefix, content.trim_end_matches(['│', '┃']).trim()))
  })
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Draft {
  Pending(String),
  Clear,
  Unknown,
}

fn observe(screen: &str, prefix: &str, idle: &str, text: &str) -> Draft {
  let tail = screen
    .rsplit_once(&format!("\n{prefix}"))
    .map(|(_, tail)| tail)
    .or_else(|| screen.strip_prefix(prefix));
  let Some(tail) = tail else {
    return Draft::Unknown;
  };
  let content = tail
    .lines()
    .next()
    .unwrap_or_default()
    .trim_end_matches(['│', '┃'])
    .trim();
  if content == idle || content.is_empty() {
    return Draft::Clear;
  }
  let first = text.trim().lines().next().unwrap_or_default();
  if content == first
    || (!content.is_empty() && first.starts_with(content))
    || content == format!("[Pasted Content {} chars]", text.chars().count())
    || content == format!("[Pasted: {} lines]", text.lines().count())
    || content.starts_with("[Pasted text #")
  {
    // A retry must still see this draft and its footer. A history echo alone cannot authorize Enter.
    return Draft::Pending(
      tail
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("\n"),
    );
  }
  Draft::Unknown
}

fn verify(
  mut observe: impl FnMut() -> Result<Draft, RexError>,
  mut enter: impl FnMut() -> Result<(), RexError>,
) -> Result<(), RexError> {
  for _ in 0..POLLS {
    let draft = observe()?;
    if matches!(draft, Draft::Pending(_)) {
      return submit(&mut observe, &mut enter, &draft);
    }
  }
  Err(RexError::new(
    "agent_prompt_stalled",
    "pasted text did not appear in the composer",
  ))
}

fn submit(
  observe: &mut impl FnMut() -> Result<Draft, RexError>,
  enter: &mut impl FnMut() -> Result<(), RexError>,
  draft: &Draft,
) -> Result<(), RexError> {
  for _ in 0..3 {
    enter()?;
    let mut state = Draft::Unknown;
    for _ in 0..POLLS {
      state = observe()?;
      if state == Draft::Clear {
        return Ok(());
      }
    }
    if &state != draft {
      break;
    }
  }
  Err(RexError::new(
    "agent_prompt_stalled",
    "prompt not submitted or composer unavailable",
  ))
}

#[cfg(test)]
#[path = "tests/prompt_test.rs"]
mod tests;

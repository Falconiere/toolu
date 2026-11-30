//! Read the visible Rex viewport, including a terminal with long scrollback.

use serde_json::{Value, json};

use super::{Rex, RexError, as_pane};

impl Rex {
  pub(super) fn terminal_info(
    &self,
    block: &str,
    method: &str,
    args: &Value,
  ) -> Result<Value, RexError> {
    let reply = self
      .run(&["block", "call", "-b", block, method, &args.to_string()])
      .map_err(|error| as_pane(block, error))?;
    serde_json::from_str(&reply).map_err(|error| RexError::new("rex", error.to_string()))
  }

  pub(super) fn screen_rows(&self, block: &str) -> Result<usize, RexError> {
    self
      .terminal_info(block, "size", &json!({}))?
      .get("rows")
      .and_then(Value::as_u64)
      .and_then(|n| usize::try_from(n).ok())
      .filter(|n| *n > 0)
      .ok_or_else(|| RexError::new("rex", "terminal has no height"))
  }

  pub(super) fn viewport(&self, block: &str, rows: usize) -> Result<String, RexError> {
    let result = self.terminal_info(
      block,
      "format",
      &json!({"format":"text","trim":true,"max_bytes":32_768}),
    )?;
    let blob;
    let text = if let Some(id) = result.get("id").and_then(Value::as_u64) {
      let total = result
        .get("total")
        .and_then(Value::as_u64)
        .ok_or_else(|| RexError::new("rex", "terminal omitted the scrollback length"))?;
      blob = self.terminal_info(
        block,
        "blob_read",
        &json!({"id":id,"offset":total.saturating_sub(32_768),"max_bytes":262_144}),
      )?;
      blob.get("data").and_then(Value::as_str)
    } else {
      result.get("content").and_then(Value::as_str)
    }
    .ok_or_else(|| RexError::new("rex", "terminal returned no screen"))?;
    Ok(super::parse::last_lines(text, rows))
  }
}

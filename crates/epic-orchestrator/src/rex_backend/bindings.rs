//! Resolve issue keys and legacy workspace labels through saved Rex block IDs.

use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;
use toolu_mux::rex::RexError;

use crate::herdr::Call;
use crate::paths::Paths;

#[derive(Default)]
pub(super) struct Bindings {
  by_key: BTreeMap<String, String>,
}

impl Bindings {
  pub(super) fn load(paths: &Paths, launch: Option<&Path>) -> Result<Self, RexError> {
    let mut bindings = Self::default();
    let load_error = |message| RexError {
      code: "rex",
      message,
    };
    crate::registry::workers(paths, |key, record| bindings.remember(key, record))
      .map_err(load_error)?;
    if let Some(path) = launch
      && let Some(key) = path.file_stem().and_then(|name| name.to_str())
    {
      let record = crate::disk::read_value(path).map_err(load_error)?;
      bindings.remember(key, &record);
    }
    Ok(bindings)
  }

  fn remember(&mut self, key: &str, record: &Value) {
    if let Some(block) = record
      .get("pane_id")
      .and_then(Value::as_str)
      .filter(|p| p.starts_with("block:"))
    {
      self.by_key.insert(key.to_owned(), block.to_owned());
    }
  }

  pub(super) fn worker(&self, block: &str, label: &str) -> Option<String> {
    if let Some((key, _)) = self.by_key.iter().find(|(_, id)| id.as_str() == block) {
      return Some(format!("toolu-{key}"));
    }
    let key = label.strip_prefix("toolu-")?;
    (!self.by_key.contains_key(key)).then(|| label.to_owned())
  }

  pub(super) fn address(&self, call: &mut Call) {
    let (target, legacy_workspace) = match call {
      Call::Prompt { target, .. }
      | Call::Read { target }
      | Call::SendKeys { target, .. }
      | Call::Wait { target, .. }
      | Call::PromptWait { target, .. } => (target, false),
      Call::PaneList { workspace_id } | Call::Remove { workspace_id, .. } => (workspace_id, true),
      Call::Start { .. }
      | Call::Create { .. }
      | Call::Notify { .. }
      | Call::WorkspaceList
      | Call::WorktreeList { .. }
      | Call::WorktreeOpen { .. }
      | Call::PaneInfo { .. }
      | Call::AgentList => return,
    };
    let key = if legacy_workspace {
      target.strip_prefix("toolu-")
    } else {
      Some(target.as_str())
    };
    if let Some(block) = key.and_then(|key| self.by_key.get(key)) {
      target.clone_from(block);
    }
  }
}

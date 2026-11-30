//! The edit split (`dispatchInput` and `dispatchRecords` in `dispatch.ts`): an
//! edit tool is walked once per affected path as a synthetic `Edit`, and each
//! path's settled output is folded into an outer walk, so a deny, block or exit 2
//! on any path wins for the whole patch.

use serde_json::Value;
use std::cell::OnceCell;
use toolu_protocol::event::HostEvent;
use toolu_protocol::host::Host;
use toolu_protocol::normalize::{Roots as ProtocolRoots, qwen_tool_name};
use toolu_protocol::payload::{Payload as HostPayload, parse};
use toolu_protocol::text::Text;
use toolu_runtime::json::jq_text;
use toolu_runtime::json::ordered::Ordered;
use toolu_state::edit_records::{EditOperation, EditRecord, EditRecords, normalize_edit_records};

use super::batch::Batch;
use super::event::{EditFields, Payload};
use super::fold::{Folded, WalkState};
use super::output::{Unreadable, parse_document, plain, read_field, substituted};
use super::session::Session;
use super::walk::{failed, walk};
use super::{ModuleResult, Phase};
use crate::trace::Step;

/// `toolu_dispatch_hook`'s fixed reply when `apply_patch` headers do not parse.
pub(crate) const MALFORMED_PATCH_DENY: &str = "{\"hookSpecificOutput\":{\"hookEventName\":\"PreToolUse\",\"permissionDecision\":\"deny\",\"permissionDecisionReason\":\"Unable to parse apply_patch file headers; patch blocked so protected-file and quality gates cannot be bypassed.\"}}\n";

/// The `PostToolUse` counterpart of [`MALFORMED_PATCH_DENY`].
pub(crate) const MALFORMED_PATCH_BLOCK: &str = "{\"decision\":\"block\",\"reason\":\"Unable to parse apply_patch file headers; per-file post-edit quality checks could not run.\"}\n";

/// Why a payload nested past serde's recursion limit is refused.
const TOO_DEEP: &str = "toolu: the hook payload nests too deeply to be checked";

fn reply(stdout: String) -> ModuleResult {
  ModuleResult {
    stdout,
    ..ModuleResult::default()
  }
}

/// A fixed deny before the tool, or block after it, for `reason`.
fn refusal(phase: Phase, host: Host, reason: &str) -> ModuleResult {
  let reason = Value::from(reason).to_string();
  reply(match (host, phase) {
    (Host::Muse, _) | (_, Phase::Post) => {
      format!("{{\"decision\":\"block\",\"reason\":{reason}}}\n")
    }
    (_, Phase::Pre) => format!(
      "{{\"hookSpecificOutput\":{{\"hookEventName\":\"PreToolUse\",\"permissionDecision\":\"deny\",\"permissionDecisionReason\":{reason}}}}}\n"
    ),
  })
}

fn malformed_edit(phase: Phase, host: Host) -> ModuleResult {
  match (host, phase) {
    (Host::Muse, Phase::Pre) => refusal(
      phase,
      host,
      "Unable to parse apply_patch file headers; patch blocked so protected-file and quality gates cannot be bypassed.",
    ),
    (Host::Muse, Phase::Post) => refusal(
      phase,
      host,
      "Unable to parse apply_patch file headers; per-file post-edit quality checks could not run.",
    ),
    (_, Phase::Pre) => reply(MALFORMED_PATCH_DENY.to_owned()),
    (_, Phase::Post) => reply(MALFORMED_PATCH_BLOCK.to_owned()),
  }
}

/// Canonicalize host tool names before shell dispatch and edit splitting.
fn tool_name(text: &str, doc: Option<&Ordered>, session: &Session<'_>) -> Result<String, String> {
  if session.host == Host::Qwen {
    return Ok(qwen_tool_name(&read_field(doc, &["tool_name"])).to_owned());
  }
  if !matches!(session.host, Host::Grok | Host::Muse) {
    return Ok(read_field(doc, &["tool_name"]));
  }
  let root = Text::new(session.project_root.to_string_lossy().into_owned())
    .map_err(|err| err.to_string())?;
  let roots = ProtocolRoots {
    project_root: root.clone(),
    worktree: root,
  };
  let payload: HostPayload = parse(session.host, text).map_err(|err| err.to_string())?;
  let event = match session.phase {
    Phase::Pre => HostEvent::ToolPre,
    Phase::Post => HostEvent::ToolPost,
  };
  let normalized = payload
    .normalize(event, &roots)
    .ok_or_else(|| format!("{} tool event could not be normalized", session.host.name()))?;
  normalized
    .tool()
    .map(|tool| tool.name.as_str().to_owned())
    .ok_or_else(|| format!("{} tool event has no tool", session.host.name()))
}

/// The path a calling dispatcher already split out, from the `TOOLU_EDIT_*` it
/// exported, when [`DispatchOptions::split_by_caller`](super::DispatchOptions) is set.
fn caller_split(session: &Session<'_>) -> Option<EditFields> {
  if !session.options.split_by_caller {
    return None;
  }
  let env = session.options.env;
  let name = env.get("TOOLU_EDIT_OPERATION")?;
  let operation = [
    EditOperation::Add,
    EditOperation::Update,
    EditOperation::Delete,
    EditOperation::Write,
    EditOperation::Move,
  ]
  .into_iter()
  .find(|operation| operation.name() == name)?;
  Some(EditFields {
    operation,
    from: env.get("TOOLU_EDIT_FROM").unwrap_or_default().to_owned(),
    moved_to: env
      .get("TOOLU_EDIT_MOVED_TO")
      .unwrap_or_default()
      .to_owned(),
  })
}

/// One hook call's input, after its trailing newlines were stripped.
pub(crate) fn dispatch_input(
  text: &str,
  session: &Session<'_>,
  trace: &mut Vec<Step>,
) -> ModuleResult {
  let doc = match parse_document(text) {
    Ok(doc) => Some(doc),
    Err(Unreadable::TooDeep) => return refusal(session.phase, session.host, TOO_DEEP),
    Err(Unreadable::NotJson) if matches!(session.host, Host::Grok | Host::Muse) => {
      return refusal(
        session.phase,
        session.host,
        "toolu: hook payload is not JSON",
      );
    }
    Err(Unreadable::NotJson) => None,
  };
  let tool_name = match tool_name(text, doc.as_ref(), session) {
    Ok(name) => name,
    Err(reason) => return refusal(session.phase, session.host, &reason),
  };
  if let Some(edit) = caller_split(session) {
    return walk_one((text, doc.as_ref(), &tool_name), Some(edit), session, trace);
  }
  let value = doc.as_ref().map_or(Value::Null, plain);
  let malformed = || malformed_edit(session.phase, session.host);
  let edits = normalize_edit_records(&value, &tool_name);
  let warnings = super::security::check(&value, &tool_name, &edits, session);
  if session.phase == Phase::Post
    && matches!(
      value.get("hook_event_name").and_then(Value::as_str),
      Some("PostToolUseFailure" | "postToolUseFailure")
    )
  {
    let result = walk_one((text, doc.as_ref(), &tool_name), None, session, trace);
    return warnings.merge(&tool_name, session, result, true);
  }
  let result = match (edits, doc.as_ref()) {
    (EditRecords::NotEdit, doc) => walk_one((text, doc, &tool_name), None, session, trace),
    (EditRecords::Records(records), Some(doc @ Ordered::Object(_))) if !records.is_empty() => {
      fold_records(doc, &records, session, trace)
    }
    (EditRecords::Malformed | EditRecords::Records(_), _) => malformed(),
  };
  warnings.merge(&tool_name, session, result, false)
}

fn walk_one(
  (text, doc, tool_name): (&str, Option<&Ordered>, &str),
  edit: Option<EditFields>,
  session: &Session<'_>,
  trace: &mut Vec<Step>,
) -> ModuleResult {
  let payload = Payload {
    text,
    doc,
    synthetic: None,
    rendered: OnceCell::new(),
    tool_name,
    edit,
  };
  walk(&payload, session, trace)
}

/// The synthetic single-path `Edit` payload `toolu_dispatch_hook` builds with `jq -c`.
pub(super) fn synthetic_edit(doc: &Ordered, record: &EditRecord) -> Ordered {
  let mut input = match doc.get("tool_input") {
    Some(input @ Ordered::Object(_)) => input.clone(),
    Some(_) | None => Ordered::Object(Vec::new()),
  };
  let text = |value: &str| Ordered::String(value.to_owned());
  input.set("file_path", text(&record.path));
  input.set("path", text(&record.path));
  input.set("toolu_edit_operation", text(record.operation.name()));
  input.set(
    "toolu_edit_from",
    text(record.from.as_deref().unwrap_or_default()),
  );
  input.set(
    "toolu_edit_moved_to",
    text(record.moved_to.as_deref().unwrap_or_default()),
  );
  let mut out = doc.clone();
  out.set("tool_name", text("Edit"));
  out.set("tool_input", input);
  out
}

/// Walk every record, sequentially by contract: no path is walked after a deny.
fn fold_records(
  doc: &Ordered,
  records: &[EditRecord],
  session: &Session<'_>,
  trace: &mut Vec<Step>,
) -> ModuleResult {
  let Some(first) = records.first() else {
    return malformed_edit(session.phase, session.host);
  };
  let mut batch = match Batch::new(doc, first, records, session) {
    Ok(batch) => batch,
    Err(message) => return failed(session.phase, &message),
  };
  let collect_blocks = session.phase == Phase::Post && session.options.continue_post_blocks;
  let mut outer = WalkState::new(session.phase, session.host);
  let mut blocks: Vec<String> = Vec::new();
  for (index, record) in records.iter().enumerate() {
    let result = batch.walk_path((doc, record, index), session, trace);
    outer.stderr.push_str(&result.stderr);
    if collect_blocks && result.exit_code != 0 {
      return ModuleResult {
        stderr: outer.stderr,
        ..result
      };
    }
    if let Some(reason) = collect_blocks
      .then(|| block_reason(&result.stdout))
      .flatten()
    {
      blocks.push(reason);
      continue;
    }
    if let Some(done) = outer.consume(&folded_path(&result)) {
      return done;
    }
  }
  if blocks.is_empty() {
    return outer.settle();
  }
  joined_block(&blocks, outer.stderr)
}

pub(super) fn folded_path(result: &ModuleResult) -> Folded {
  Folded {
    name: String::new(),
    result: ModuleResult {
      stdout: substituted(&result.stdout).to_owned(),
      stderr: String::new(),
      exit_code: result.exit_code,
    },
    truncated: false,
  }
}

/// The reason of a path's `{"decision":"block"}` output, or `check blocked` when it has none.
fn block_reason(stdout: &str) -> Option<String> {
  let parsed = parse_document(stdout).ok();
  if read_field(parsed.as_ref(), &["decision"]) != "block" {
    return None;
  }
  let reason = read_field(parsed.as_ref(), &["reason"]);
  Some(if reason.is_empty() {
    "check blocked".to_owned()
  } else {
    reason
  })
}

/// Every collected block reason in one `{"decision":"block"}` line.
fn joined_block(blocks: &[String], stderr: String) -> ModuleResult {
  let block = Ordered::Object(vec![
    ("decision".to_owned(), Ordered::String("block".to_owned())),
    ("reason".to_owned(), Ordered::String(blocks.join("\n\n"))),
  ]);
  ModuleResult {
    stdout: format!("{}\n", jq_text(&block, false)),
    stderr,
    exit_code: 0,
  }
}

#[cfg(test)]
#[path = "tests/edits_test.rs"]
mod tests;

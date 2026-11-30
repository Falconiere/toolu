use super::listed_row;

#[test]
fn a_shell_session_is_not_an_agent() {
  assert!(listed_row("toolu-repo-1", ["fish"], "$ ", "block:abc", "/work").is_none());
}

#[test]
fn a_session_outside_toolu_is_not_listed() {
  assert!(listed_row("other", ["claude"], "ready", "block:abc", "/work").is_none());
}

#[test]
fn a_known_host_is_idle_and_named() {
  let row = listed_row(
    "toolu-repo-1",
    ["claude"],
    "Thinking…",
    "block:abc",
    "/work",
  )
  .expect("row");
  assert_eq!(row["name"], "repo-1");
  assert_eq!(row["agent"], "claude");
  assert_eq!(row["pane_id"], "block:abc");
  assert_eq!(row["cwd"], "/work");
  assert_eq!(row["agent_status"], "idle");
}

#[test]
fn rex_identifies_each_worker_by_the_first_recognized_foreground_name() {
  for (names, host) in [
    (["claude", "2.1.332", "claude"], "claude"),
    (["unknown", "codex", "other"], "codex"),
    (["cursor-agent", "node", "node"], "cursor"),
    (["muse-bin-1.4.25-R9361.1"; 3], "muse"),
    (["", "grok-1.0.92-macos-aarch64", "grok"], "grok"),
  ] {
    let row = listed_row("toolu-repo-1", names, "ready", "block:abc", "/work").expect("row");
    assert_eq!(row["agent"], host);
    assert_eq!(row["agent_status"], "idle");
  }
  assert!(listed_row("toolu-1", ["muse-bin-updater"], "", "b", "/").is_none());
}

#[test]
fn a_permission_prompt_stays_blocked() {
  let row = listed_row(
    "toolu-repo-1",
    ["claude", "2.1.332", "claude"],
    "Do you want to proceed?",
    "block:abc",
    "/work",
  )
  .expect("row");
  assert_eq!(row["agent_status"], "blocked");
}

#[test]
fn a_renamed_worker_uses_its_saved_block_even_if_its_label_is_reused() {
  let dir = tempfile::tempdir().unwrap();
  let paths = crate::paths::Paths::at(dir.path());
  let write = |name, value: serde_json::Value| {
    crate::disk::write_value(&dir.path().join(name), &value).unwrap();
  };
  write(
    "registry.json",
    serde_json::json!({"epics":[{"state_dir":dir.path()}]}),
  );
  write("graph.json", serde_json::json!({"issues":[{"key":"k"}]}));
  write(
    "issues/k.json",
    serde_json::json!({"pane_id":"block:owned","backend":"rex"}),
  );
  let bindings = super::Bindings::load(&paths, None).unwrap();
  assert_eq!(
    bindings.worker("block:owned", "new-label").as_deref(),
    Some("toolu-k")
  );
  assert_eq!(bindings.worker("block:other", "toolu-k"), None);
  let mut call = crate::herdr::Call::Read { target: "k".into() };
  bindings.address(&mut call);
  assert!(matches!(call,crate::herdr::Call::Read{target} if target=="block:owned"));
}

#[test]
fn an_explicit_launch_recovers_its_block_without_an_engine_registration() {
  let dir = tempfile::tempdir().unwrap();
  let record = dir.path().join("standalone.json");
  crate::disk::write_value(&record, &serde_json::json!({"pane_id":"block:original"})).unwrap();
  let bindings =
    super::Bindings::load(&crate::paths::Paths::at(dir.path()), Some(&record)).unwrap();
  assert_eq!(
    bindings.worker("block:original", "new-label").as_deref(),
    Some("toolu-standalone")
  );
}

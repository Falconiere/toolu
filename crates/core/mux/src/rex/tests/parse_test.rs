use super::{address_from_created, first_block, foreground_of, rex_key, sessions};

#[test]
fn a_created_session_yields_its_root_block() {
  let text = r#"{"session_id":"session:a","initial_windows":[{"block_ids":["block:abc"]}]}"#;
  assert_eq!(
    address_from_created(text).unwrap(),
    ("session:a".into(), "block:abc".into())
  );
}

#[test]
fn sessions_come_from_the_listing() {
  let text = r#"{"sessions":[{"session_id":"session:1","label":"toolu-a"}]}"#;
  assert_eq!(
    sessions(text).unwrap(),
    vec![("session:1".to_owned(), "toolu-a".to_owned())]
  );
}

#[test]
fn the_first_block_keeps_its_label() {
  let text = r#"{"blocks":[{"block_id":"block:abc","label":"/tmp/work"}]}"#;
  assert_eq!(
    first_block(text).unwrap(),
    ("block:abc".to_owned(), "/tmp/work".to_owned())
  );
}

#[test]
fn an_empty_block_list_is_a_missing_pane() {
  let err = first_block(r#"{"blocks":[]}"#).unwrap_err();
  assert_eq!(err.code, "pane_not_found");
}

#[test]
fn foreground_prefers_the_foreground_process() {
  let text = r#"{"child":{"pid":1,"name":"fish","cwd":"/"},"foreground":{"pid":9,"name":"claude","cwd":"/work"}}"#;
  let got = foreground_of(text).unwrap();
  assert_eq!(got.name, "claude");
  assert_eq!(got.pid, 9);
  assert_eq!(got.cwd, "/work");
}

#[test]
fn engine_key_names_become_rex_key_names() {
  assert_eq!(rex_key("esc"), "escape");
  assert_eq!(rex_key("C-c"), "ctrl+c");
  assert_eq!(rex_key("ctrl+c"), "ctrl+c");
  assert_eq!(rex_key("enter"), "enter");
}

#[test]
fn a_versioned_claude_binary_retains_its_launch_identity() {
  let got = foreground_of(r#"{"foreground":{"pid":9,"name":"2.1.332","path":"/usr/local/share/claude/versions/2.1.332","invoked_path":"/usr/local/bin/claude","argv0":"claude"}}"#).unwrap();
  assert_eq!(
    [got.argv0.as_str(), &got.name, &got.invoked_as],
    ["claude", "2.1.332", "claude"]
  );
}

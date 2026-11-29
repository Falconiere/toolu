use super::listed_row;

#[test]
fn a_shell_session_is_not_an_agent() {
  assert!(listed_row("toolu-repo-1", "fish", "$ ", "block:abc", "/work").is_none());
}

#[test]
fn a_session_outside_toolu_is_not_listed() {
  assert!(listed_row("other", "claude", "ready", "block:abc", "/work").is_none());
}

#[test]
fn a_known_host_is_idle_and_named() {
  let row = listed_row("toolu-repo-1", "claude", "Thinking…", "block:abc", "/work").expect("row");
  assert_eq!(row["name"], "repo-1");
  assert_eq!(row["agent"], "claude");
  assert_eq!(row["pane_id"], "block:abc");
  assert_eq!(row["cwd"], "/work");
  assert_eq!(row["agent_status"], "idle");
}

#[test]
fn cursor_agent_is_reported_as_cursor() {
  let row = listed_row(
    "toolu-repo-1",
    "cursor-agent",
    "ready",
    "block:abc",
    "/work",
  )
  .expect("row");
  assert_eq!(row["agent"], "cursor");
  assert_eq!(row["agent_status"], "idle");
}

#[test]
fn a_permission_prompt_stays_blocked() {
  let row = listed_row(
    "toolu-repo-1",
    "claude",
    "Do you want to proceed?",
    "block:abc",
    "/work",
  )
  .expect("row");
  assert_eq!(row["agent_status"], "blocked");
}

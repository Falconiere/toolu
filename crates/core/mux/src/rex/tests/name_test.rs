use super::session_name_for;

#[test]
fn session_names_keep_letters_and_replace_the_rest() {
  assert_eq!(session_name_for("issue-42"), "toolu-issue-42");
  assert_eq!(session_name_for("a.b:c"), "toolu-a-b-c");
}

use std::fs;

use serde_json::json;

use super::{Project, Res, allowed};

#[test]
fn real_git_operations_proceed_with_a_recorded_failure_and_strict_still_denies() {
  let project = Project::new().unwrap();
  record_failure_with_remote(&project).unwrap();
  for args in [
    vec!["commit", "--allow-empty", "-m", "example"],
    vec!["push", "origin", "HEAD:main"],
    vec!["rebase", "main"],
    vec!["reset", "--hard", "HEAD~1"],
    vec!["push", "--force", "origin", "HEAD:main"],
  ] {
    let result = project
      .before(
        "Bash",
        &json!({"command": format!("git {}",args.join(" "))}),
      )
      .unwrap();
    allowed(&result);
    if args[0] == "push" {
      assert!(
        result.to_string().contains("quality gate is failing"),
        "{result}"
      );
    }
    project.git(&args).unwrap();
  }
  assert_eq!(
    project.git(&["rev-parse", "HEAD"]).unwrap(),
    project
      .git(&["--git-dir=../remote.git", "rev-parse", "refs/heads/main"])
      .unwrap()
  );
  fs::write(
    project.temp.path().join("toolu.config.json"),
    r#"{"gates":{"preset":"strict"}}"#,
  )
  .unwrap();
  let result = project
    .before("Bash", &json!({"command":"git push origin HEAD:main"}))
    .unwrap();
  assert_eq!(
    result.pointer("/hookSpecificOutput/permissionDecision"),
    Some(&json!("deny"))
  );
}

fn record_failure_with_remote(project: &Project) -> Res<()> {
  project.git(&["init", "--bare", "-q", "../remote.git"])?;
  project.git(&["remote", "add", "origin", "../remote.git"])?;
  project.hook("claude", "post-tools-failure", &json!({"tool_name":"Bash","tool_input":{"command":"cargo test"},"error":"Exit code 1","is_interrupt":false}))?;
  Ok(())
}

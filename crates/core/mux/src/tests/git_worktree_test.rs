//! Without Worktrunk on PATH, worktrees land in `<repo>.worktrees/<label>`
//! beside the main checkout, also when created from a linked worktree.

use std::path::Path;

use toolu_runtime::env::Env;

use super::{add, run_git};

#[test]
fn git_fallback_puts_worktrees_in_the_repo_worktrees_folder() {
  let dir = tempfile::tempdir().unwrap();
  let root = dir.path().canonicalize().unwrap();
  let repo = root.join("demo");
  std::fs::create_dir(&repo).unwrap();
  // No Homebrew or cargo directory: `wt` is not found, so git is used.
  let env = Env::from_pairs([("PATH", "/usr/bin:/bin")]);
  for args in [
    &["init", "-q", "-b", "main"][..],
    &[
      "-c",
      "user.name=T",
      "-c",
      "user.email=t@e",
      "commit",
      "-q",
      "--allow-empty",
      "-m",
      "init",
    ],
  ] {
    run_git(&env, &repo, args).unwrap();
  }
  let first = add(&env, &repo, "feat/one", "main", "one").unwrap();
  assert_eq!(first, root.join("demo.worktrees/one"));
  let second = add(&env, &first, "feat/two", "main", "two").unwrap();
  assert_eq!(second, root.join("demo.worktrees/two"));
  assert_eq!(
    run_git(&env, Path::new(&second), &["branch", "--show-current"]).unwrap(),
    "feat/two"
  );
}

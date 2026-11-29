//! Git worktree commands shared by the tmux and Rex drivers.

use std::path::{Path, PathBuf};
use std::time::Duration;

use toolu_runtime::env::Env;
use toolu_runtime::process::{Spec, run as run_process};

/// How long one git command may run. Both pane managers use the same bound.
const TIMEOUT: Duration = Duration::from_secs(30);

/// Run `git -C cwd args…` and return its trimmed stdout.
///
/// # Errors
/// git cannot start, or it exits non-zero. The string is the git error text.
pub(crate) fn run_git(env: &Env, cwd: &Path, args: &[&str]) -> Result<String, String> {
  let mut command = vec![
    "git".to_owned(),
    "-C".to_owned(),
    cwd.to_string_lossy().into_owned(),
  ];
  command.extend(args.iter().map(|arg| (*arg).to_owned()));
  let mut spec = Spec::new(command);
  spec.env = Some(env.clone());
  spec.timeout = TIMEOUT;
  let output = run_process(&spec).map_err(|err| format!("{err:?}"))?;
  if output.exit_code != 0 {
    return Err(output.stderr.trim().to_owned());
  }
  Ok(output.stdout.trim().to_owned())
}

/// Add a worktree for `branch` beside `cwd` and return its canonical path.
///
/// # Errors
/// git or the path lookup fails.
pub(crate) fn add(
  env: &Env,
  cwd: &Path,
  branch: &str,
  base: &str,
  label: &str,
) -> Result<PathBuf, String> {
  let raw = cwd.join("..").join(label);
  let raw_text = raw.to_string_lossy().into_owned();
  run_git(
    env,
    cwd,
    &["worktree", "add", &raw_text, "-b", branch, base],
  )?;
  std::fs::canonicalize(&raw).map_err(|err| err.to_string())
}

/// Remove the worktree at `path`.
///
/// # Errors
/// git fails.
pub(crate) fn remove(env: &Env, path: &str, force: bool) -> Result<(), String> {
  let mut args = vec!["worktree", "remove"];
  if force {
    args.push("--force");
  }
  args.push(path);
  run_git(env, Path::new(path), &args).map(|_| ())
}

/// `(path, branch)` from one `git worktree list --porcelain` record.
pub(crate) fn porcelain(block: &str) -> Option<(String, String)> {
  let path = block
    .lines()
    .find_map(|line| line.strip_prefix("worktree "))?;
  let branch = block
    .lines()
    .find_map(|line| line.strip_prefix("branch "))
    .map_or("", |rest| rest.trim_start_matches("refs/heads/"));
  Some((path.to_owned(), branch.to_owned()))
}

/// A `toolu-` session label whose odd characters are hyphens.
pub(crate) fn session_label(label: &str) -> String {
  let safe: String = label
    .chars()
    .map(|ch| {
      if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
        ch
      } else {
        '-'
      }
    })
    .collect();
  format!("toolu-{safe}")
}

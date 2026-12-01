//! Git worktree commands shared by the tmux and Rex drivers.

use std::path::{Path, PathBuf};
use std::time::Duration;

use toolu_runtime::env::Env;
use toolu_runtime::process::{RunError, Spec, run as run_process};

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

/// Add a worktree for `branch` and return its canonical path. Worktrunk
/// (`wt`) creates it where its config says when it is installed; otherwise
/// `git worktree add` puts it at `<repo>/../<repo>.worktrees/<label>`.
///
/// # Errors
/// wt, git or the path lookup fails.
pub(crate) fn add(
  env: &Env,
  cwd: &Path,
  branch: &str,
  base: &str,
  label: &str,
) -> Result<PathBuf, String> {
  let raw = match wt_add(env, cwd, branch, base) {
    Some(made) => made?,
    None => git_add(env, cwd, branch, base, label)?,
  };
  std::fs::canonicalize(&raw).map_err(|err| err.to_string())
}

/// `wt switch --create`'s worktree path; `None` when `wt` is not installed.
fn wt_add(env: &Env, cwd: &Path, branch: &str, base: &str) -> Option<Result<PathBuf, String>> {
  let cwd_text = cwd.to_string_lossy();
  let mut spec = Spec::new([
    "wt", "-C", &cwd_text, "--yes", "switch", "--create", branch, "--base", base, "--no-cd",
    "--format", "json",
  ]);
  spec.env = Some(env.clone());
  spec.timeout = TIMEOUT;
  let output = match run_process(&spec) {
    Err(RunError::Spawn(_)) => return None,
    Err(err) => return Some(Err(format!("{err:?}"))),
    Ok(output) => output,
  };
  // wt prints its result even when a later step fails; the worktree then exists.
  let path = serde_json::from_str::<serde_json::Value>(&output.stdout)
    .ok()
    .and_then(|reply| reply.get("path")?.as_str().map(PathBuf::from));
  Some(path.ok_or_else(|| output.stderr.trim().to_owned()))
}

/// `git worktree add <main checkout>/../<repo>.worktrees/<label>`.
fn git_add(
  env: &Env,
  cwd: &Path,
  branch: &str,
  base: &str,
  label: &str,
) -> Result<PathBuf, String> {
  let common = run_git(
    env,
    cwd,
    &["rev-parse", "--path-format=absolute", "--git-common-dir"],
  )?;
  // The common dir is `<main checkout>/.git`, also from a linked worktree.
  let main = Path::new(&common)
    .parent()
    .ok_or_else(|| format!("no checkout above {common}"))?;
  let repo = main
    .file_name()
    .ok_or_else(|| format!("no repository name in {}", main.display()))?;
  let mut dir = repo.to_os_string();
  dir.push(".worktrees");
  let raw = main.join("..").join(dir).join(label);
  let raw_text = raw.to_string_lossy().into_owned();
  run_git(
    env,
    cwd,
    &["worktree", "add", &raw_text, "-b", branch, base],
  )?;
  Ok(raw)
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

#[cfg(test)]
#[path = "tests/git_worktree_test.rs"]
mod tests;

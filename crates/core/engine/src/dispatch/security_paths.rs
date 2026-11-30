//! Classify visible paths against the repository and the user's trusted roots.

use std::path::{Component, Path, PathBuf};

use serde_json::Value;
use toolu_runtime::git::{Discovery, discover};

use super::session::Session;
use crate::gates::push_target::git_at;

/// Resolve existing links before applying a subsequent parent component, even
/// when the final file has not been created.
fn resolved(path: &Path, links_left: u8) -> Option<PathBuf> {
  if let Ok(real) = path.canonicalize() {
    return Some(real);
  }
  let mut real = PathBuf::new();
  for part in path.components() {
    match part {
      Component::ParentDir => {
        real.pop();
      }
      Component::CurDir => {}
      other @ (Component::Prefix(_) | Component::RootDir | Component::Normal(_)) => {
        real.push(other);
        if let Ok(link) = std::fs::read_link(&real) {
          real = resolved(&real.parent()?.join(link), links_left.checked_sub(1)?)?;
        }
      }
    }
  }
  Some(real)
}

fn credential_file(path: &Path) -> Option<&'static str> {
  let name = path.file_name()?.to_str()?;
  if [".env.example", ".env.template", ".env.sample"].contains(&name) {
    return None;
  }
  if name == ".env" || name.starts_with(".env.") {
    return Some("dotenv");
  }
  if path.ends_with(".aws/credentials") {
    return Some("AWS credentials");
  }
  if matches!(name, "id_rsa" | "id_ed25519" | "id_ecdsa" | "id_dsa") {
    return Some("SSH private key");
  }
  if matches!(name, ".netrc" | ".npmrc" | ".pypirc" | ".git-credentials") {
    return Some("credential configuration");
  }
  path
    .components()
    .any(|part| part.as_os_str() == "secrets")
    .then_some("secret file")
}

fn related_roots(session: &Session<'_>, root: &Path) -> Vec<PathBuf> {
  let mut paths = Vec::new();
  if let Discovery::Repo(repo) = discover(&session.env, root) {
    paths.extend([repo.git_dir, repo.common_dir]);
  }
  if let Some(list) = git_at(
    root,
    &["worktree", "list", "--porcelain", "-z"],
    &session.env,
  ) {
    paths.extend(
      list
        .split('\0')
        .filter_map(|line| line.strip_prefix("worktree "))
        .map(PathBuf::from),
    );
  }
  paths
    .iter()
    .filter_map(|path| path.canonicalize().ok())
    .collect()
}

/// One credential type and one unrelated-path flag across all targets.
pub(super) fn inspect(
  paths: &[String],
  cwd: &Path,
  session: &Session<'_>,
) -> (Option<&'static str>, bool) {
  let root = session
    .project_root
    .canonicalize()
    .unwrap_or_else(|_| session.cwd().to_owned());
  let extra = std::cell::OnceCell::new();
  let mut credential = None;
  let mut outside = false;
  for target in paths {
    let path = cwd.join(target);
    credential = credential.or_else(|| credential_file(&path));
    let Some(real) = resolved(&path, 40) else {
      outside = true;
      continue;
    };
    credential = credential.or_else(|| credential_file(&real));
    if outside
      || real.starts_with(&root)
      || session.additional_roots.iter().any(|r| real.starts_with(r))
    {
      continue;
    }
    outside = !extra
      .get_or_init(|| related_roots(session, &root))
      .iter()
      .any(|r| real.starts_with(r));
  }
  (credential, outside)
}

/// Only existing, absolute directories from the user config confer trust.
pub(super) fn approved(security: Option<&Value>) -> Vec<PathBuf> {
  security
    .and_then(|value| value.get("additionalRoots"))
    .and_then(Value::as_array)
    .into_iter()
    .flatten()
    .filter_map(Value::as_str)
    .map(Path::new)
    .filter(|path| path.is_absolute() && path.is_dir())
    .filter_map(|path| path.canonicalize().ok())
    .collect()
}

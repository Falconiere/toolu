//! Live Rex checks. They start an isolated server and do nothing when `rex`
//! is not installed, which is the case on the GitHub runners.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use toolu_runtime::env::Env;
use toolu_runtime::process::{Spec, run};

use super::Rex;

const PATH: &str = "/usr/bin:/bin:/opt/homebrew/bin";

struct World {
  _dir: tempfile::TempDir,
  client: Rex,
  repo: PathBuf,
  child: std::process::Child,
}

impl World {
  fn start() -> World {
    let dir = tempfile::tempdir().unwrap();
    let socket = dir.path().join("server.sock");
    let state = dir.path().join("state");
    let child = Command::new("rex")
      .args([
        "server",
        "run",
        "--listen",
        &format!("unix://{}", socket.display()),
        "--state-dir",
        &state.to_string_lossy(),
        "--restore=false",
        "--log-level",
        "error",
      ])
      .stdout(Stdio::null())
      .stderr(Stdio::null())
      .spawn()
      .expect("rex server");
    let address = format!("unix://{}", socket.display());
    let deadline = std::time::Instant::now() + Duration::from_secs(8);
    while std::time::Instant::now() < deadline {
      let ready = Command::new("rex")
        .args(["-S", &address, "--autostart=false", "whoami"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success());
      if ready {
        break;
      }
      std::thread::sleep(Duration::from_millis(100));
    }
    let env = Env::from_pairs([("PATH", PATH), ("TOOLU_EPIC_REX_SERVER", address.as_str())]);
    let repo = dir.path().join("repo");
    std::fs::create_dir(&repo).unwrap();
    World {
      _dir: dir,
      client: Rex::new(&env),
      repo,
      child,
    }
  }

  fn git_repo(&self) {
    let repo = &self.repo;
    git(repo, &["init", "-q", "-b", "main"]);
    git(repo, &["config", "user.email", "test@example.com"]);
    git(repo, &["config", "user.name", "Test"]);
    std::fs::write(repo.join("file.txt"), "hello\n").unwrap();
    git(repo, &["add", "file.txt"]);
    git(repo, &["commit", "-q", "-m", "init"]);
  }
}

impl Drop for World {
  fn drop(&mut self) {
    let _killed = self.child.kill();
    let _reaped = self.child.wait();
  }
}

fn rex_installed() -> bool {
  Command::new("rex")
    .arg("version")
    .stdout(Stdio::null())
    .stderr(Stdio::null())
    .status()
    .is_ok_and(|status| status.success())
}

fn git(cwd: &Path, args: &[&str]) {
  let mut command = vec!["git".to_owned(), "-C".to_owned(), cwd.display().to_string()];
  command.extend(args.iter().map(|arg| (*arg).to_owned()));
  let mut spec = Spec::new(command);
  spec.env = Some(Env::from_pairs([("PATH", PATH)]));
  let output = run(&spec).unwrap();
  assert_eq!(output.exit_code, 0, "git {args:?}: {}", output.stderr);
}

#[test]
fn a_session_is_created_listed_and_killed() {
  let Some(world) = rex_installed().then(World::start) else {
    return;
  };
  let client = &world.client;
  assert!(!client.session_exists("toolu-test"));
  let block = client.create_session("toolu-test", &world.repo).unwrap();
  assert!(block.starts_with("block:"), "{block}");
  assert!(client.session_exists("toolu-test"));
  assert_eq!(client.first_block("toolu-test").unwrap(), block);
  client.kill_session("toolu-test").unwrap();
  assert!(!client.session_exists("toolu-test"));
}

#[test]
fn literal_text_is_sent_and_captured() {
  let Some(world) = rex_installed().then(World::start) else {
    return;
  };
  let client = &world.client;
  client.create_session("toolu-echo", &world.repo).unwrap();
  let block = client.first_block("toolu-echo").unwrap();
  client.send_literal(&block, "echo hello-world").unwrap();
  std::thread::sleep(Duration::from_millis(400));
  let text = client.capture(&block, 8).unwrap();
  assert!(text.contains("hello-world"), "{text}");
}

#[test]
fn the_root_block_has_a_pid_and_remembers_its_directory() {
  let Some(world) = rex_installed().then(World::start) else {
    return;
  };
  let client = &world.client;
  client.create_session("toolu-pid", &world.repo).unwrap();
  let block = client.first_block("toolu-pid").unwrap();
  assert!(client.block_pid(&block).unwrap() > 0);
  let cwd = client.session_cwd("toolu-pid").unwrap();
  assert_eq!(
    std::fs::canonicalize(&cwd).unwrap(),
    std::fs::canonicalize(&world.repo).unwrap()
  );
}

#[test]
fn creating_an_existing_session_fails() {
  let Some(world) = rex_installed().then(World::start) else {
    return;
  };
  world
    .client
    .create_session("toolu-dup", &world.repo)
    .unwrap();
  let err = world
    .client
    .create_session("toolu-dup", &world.repo)
    .unwrap_err();
  assert_eq!(err.code, "workspace_exists");
}

#[test]
fn a_worktree_is_created_listed_and_removed() {
  let Some(world) = rex_installed().then(World::start) else {
    return;
  };
  world.git_repo();
  let client = &world.client;
  let worktree = client
    .create_worktree(&world.repo, "feature", "main", "feature")
    .unwrap();
  assert!(Path::new(&worktree.path).is_dir());
  assert!(worktree.pane_id.starts_with("block:"));
  let open = client
    .list_worktrees(&world.repo)
    .unwrap()
    .into_iter()
    .find(|row| row.branch == "feature")
    .expect("feature worktree listed");
  assert_eq!(
    open.open_workspace_id.as_deref(),
    Some(worktree.workspace_id.as_str())
  );
  client
    .remove_worktree(&worktree.workspace_id, true)
    .unwrap();
  let gone = !client.session_exists(&worktree.workspace_id) && !Path::new(&worktree.path).exists();
  assert!(gone, "worktree session and directory should both be gone");
}

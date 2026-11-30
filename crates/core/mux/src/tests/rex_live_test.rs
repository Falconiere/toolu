//! Live Rex checks against an isolated server.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use toolu_runtime::env::Env;
use toolu_runtime::process::{Spec, run};

use super::Rex;
use crate::status::AgentStatus;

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
    let repo = dir.path().join("repo");
    std::fs::create_dir(&repo).unwrap();
    let address = format!("unix://{}", socket.display());
    let path = std::env::var("PATH").expect("PATH with Rex");
    let env = Env::from_pairs([
      ("PATH", path.as_str()),
      ("TOOLU_EPIC_REX_SERVER", address.as_str()),
    ]);
    let child = Command::new("rex")
      .args([
        "server",
        "run",
        "--listen",
        &address,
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
    let world = World {
      _dir: dir,
      client: Rex::new(&env),
      repo,
      child,
    };
    let deadline = Instant::now() + Duration::from_secs(8);
    while let Err(err) = world.client.list_sessions() {
      assert!(
        Instant::now() < deadline,
        "Rex server did not start: {err:?}"
      );
      std::thread::sleep(Duration::from_millis(100));
    }
    world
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
  let world = World::start();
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
  let world = World::start();
  let client = &world.client;
  client.create_session("toolu-echo", &world.repo).unwrap();
  let block = client.first_block("toolu-echo").unwrap();
  client.send_literal(&block, "echo hello-world").unwrap();
  std::thread::sleep(Duration::from_millis(400));
  let text = client.capture(&block, 8).unwrap();
  assert!(text.contains("hello-world"), "{text}");
}

#[test]
fn prompting_and_interrupting_a_running_program_returns_to_the_shell() {
  let world = World::start();
  let client = &world.client;
  let block = client.create_session("toolu-agent", &world.repo).unwrap();
  let timeout = Duration::from_secs(5);
  client
    .start_agent(&block, &["cat", ">", "received.txt"])
    .unwrap();
  client
    .wait(&block, &[AgentStatus::Working], timeout)
    .unwrap();
  let deadline = Instant::now() + timeout;
  while client.foreground_name(&block).unwrap() != "cat" {
    assert!(Instant::now() < deadline, "cat did not take the foreground");
    std::thread::sleep(Duration::from_millis(50));
  }
  client.prompt(&block, "hello from toolu").unwrap();
  let received = world.repo.join("received.txt");
  let deadline = Instant::now() + timeout;
  while std::fs::read_to_string(&received).unwrap_or_default() != "hello from toolu\n" {
    assert!(
      Instant::now() < deadline,
      "the foreground program did not receive the prompt"
    );
    std::thread::sleep(Duration::from_millis(50));
  }
  client.send_keys(&block, &["C-c"]).unwrap();
  client.wait(&block, &[AgentStatus::Done], timeout).unwrap();
  assert_eq!(
    client.prompt(&block, "worker gone").unwrap_err().code,
    "agent_prompt_stalled"
  );
}

#[test]
fn the_root_block_has_a_pid_and_remembers_its_directory() {
  let world = World::start();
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
  let world = World::start();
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
fn a_worktree_is_created_listed_reopened_and_removed() {
  let world = World::start();
  world.git_repo();
  let client = &world.client;
  let worktree = client
    .create_worktree(&world.repo, "feature", "main", "feature")
    .unwrap();
  assert!(Path::new(&worktree.path).is_dir());
  assert!(worktree.pane_id.starts_with("block:"));
  assert!(worktree.workspace_id.starts_with("session:"));
  client
    .run(&["session", "rename", &worktree.workspace_id, "task-title"])
    .unwrap();
  assert_eq!(
    client.first_block(&worktree.workspace_id).unwrap(),
    worktree.pane_id
  );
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
  client.kill_session(&worktree.workspace_id).unwrap();
  let reopened = client
    .open_worktree(Path::new(&worktree.path), "feature")
    .unwrap();
  assert_ne!(reopened.workspace_id, worktree.workspace_id);
  assert_eq!(reopened.path, worktree.path);
  client
    .remove_worktree(&reopened.workspace_id, true)
    .unwrap();
  let gone = !client.session_exists(&reopened.workspace_id) && !Path::new(&worktree.path).exists();
  assert!(gone, "worktree session and directory should both be gone");
}

#[test]
fn a_multiline_paste_is_submitted_once_when_the_first_enter_is_absorbed() {
  let world = World::start();
  let client = &world.client;
  let block = client.create_session("paste", &world.repo).unwrap();
  let program = r"import os, tty
tty.setraw(0)
os.write(1, (b'x' * 70 + b'\r\n') * 900)
def draw(text):
    os.write(1, b'\x1b[2J\x1b[H' + text.replace(b'\n', b'\r\n'))
draft = b''
absorbed = False
draw('› Ready'.encode())
while True:
    key = os.read(0, 1)
    if key == b'\r' and absorbed:
        with open('received', 'ab') as out:
            out.write(draft + b'\0')
        draw('› '.encode() + draft + '\n› Ready'.encode())
        draft = b''
    elif key == b'\r':
        absorbed = True
        draw('› '.encode() + draft + b'\n')
    else:
        draft += key
        draw('› '.encode() + draft)
";
  std::fs::write(world.repo.join("composer.py"), program).unwrap();
  client
    .start_agent(&block, &["python3", "composer.py"])
    .unwrap();
  let deadline = Instant::now() + Duration::from_secs(6);
  while !client.capture(&block, 4).unwrap().contains("› Ready") {
    assert!(Instant::now() < deadline, "composer did not start");
    std::thread::sleep(Duration::from_millis(50));
  }
  client.prompt(&block, "first line\nsecond line").unwrap();
  assert_eq!(
    std::fs::read(world.repo.join("received")).unwrap(),
    b"first line\nsecond line\0"
  );
}

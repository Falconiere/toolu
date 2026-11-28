use toolu_runtime::config::multiplexer::Multiplexer;
use toolu_runtime::env::Env;

use super::{Backend, available, resolve};

fn env(path: &str) -> Env {
  Env::from_pairs([("PATH", path), ("HOME", "/nonexistent-home")])
}

#[test]
fn the_backend_name_matches_the_config_spelling() {
  assert_eq!(Backend::Herdr.name(), "herdr");
  assert_eq!(Backend::Tmux.name(), "tmux");
  assert_eq!(Backend::Rex.name(), "rex");
}

#[test]
fn a_pinned_backend_is_returned_verbatim() {
  assert_eq!(resolve(Multiplexer::Herdr, &env("/bin")), Backend::Herdr);
  assert_eq!(resolve(Multiplexer::Tmux, &env("/bin")), Backend::Tmux);
  assert_eq!(resolve(Multiplexer::Rex, &env("/bin")), Backend::Rex);
}

#[test]
fn auto_prefers_herdr_when_its_socket_exists() {
  let dir = tempfile::tempdir().unwrap();
  let sock = dir.path().join("herdr.sock");
  std::fs::write(&sock, "").unwrap();
  let env = Env::from_pairs([
    ("PATH", "/bin"),
    ("HOME", "/nonexistent-home"),
    ("HERDR_SOCKET_PATH", sock.to_str().unwrap()),
  ]);
  assert_eq!(resolve(Multiplexer::Auto, &env), Backend::Herdr);
}

#[test]
fn auto_falls_back_to_tmux_without_herdr() {
  let env = Env::from_pairs([
    ("PATH", "/bin"),
    ("HOME", "/nonexistent-home"),
    ("HERDR_SOCKET_PATH", "/nonexistent/herdr.sock"),
  ]);
  assert_eq!(resolve(Multiplexer::Auto, &env), Backend::Tmux);
}

#[test]
fn auto_stays_on_tmux_when_rex_is_installed() {
  let dir = tempfile::tempdir().unwrap();
  std::fs::write(dir.path().join("rex"), "").unwrap();
  let env = Env::from_pairs([
    ("PATH", dir.path().to_str().unwrap()),
    ("HOME", "/nonexistent-home"),
    ("HERDR_SOCKET_PATH", "/nonexistent/herdr.sock"),
  ]);
  assert_eq!(resolve(Multiplexer::Auto, &env), Backend::Tmux);
  assert!(available(Backend::Rex, &env));
}

#[test]
fn availability_tracks_the_backend() {
  let dir = tempfile::tempdir().unwrap();
  let sock = dir.path().join("herdr.sock");
  std::fs::write(&sock, "").unwrap();
  let herdr_env = Env::from_pairs([
    ("PATH", "/nonexistent"),
    ("HOME", "/nonexistent-home"),
    ("HERDR_SOCKET_PATH", sock.to_str().unwrap()),
  ]);
  assert!(available(Backend::Herdr, &herdr_env));
  assert!(!available(Backend::Tmux, &herdr_env));

  let missing = Env::from_pairs([
    ("PATH", "/bin"),
    ("HOME", "/nonexistent-home"),
    ("HERDR_SOCKET_PATH", "/nonexistent/herdr.sock"),
  ]);
  assert!(!available(Backend::Herdr, &missing));
}

#[test]
fn local_only_auto_ignores_hc_context_for_both_local_backends() {
  let dir = tempfile::tempdir().unwrap();
  let sock = dir.path().join("herdr.sock");
  let env = Env::from_pairs([
    ("PATH", "/nonexistent"),
    ("HOME", "/nonexistent-home"),
    ("HERDR_SOCKET_PATH", sock.to_str().unwrap()),
    ("HC_TERMINAL_ID", "worker/t7"),
    ("HC_SESSION", "retired-session"),
  ]);
  assert_eq!(resolve(Multiplexer::Auto, &env), Backend::Tmux);
  std::fs::write(&sock, "").unwrap();
  assert_eq!(resolve(Multiplexer::Auto, &env), Backend::Herdr);
}

use super::with_configured_multiplexer;
use crate::control::register;
use crate::paths::Paths;
use toolu_runtime::env::Env;

#[test]
fn an_explicit_env_override_is_never_replaced() {
  let env = Env::from_pairs([("TOOLU_EPIC_MULTIPLEXER", "herdr")]);
  let resolved = with_configured_multiplexer(&env);
  assert_eq!(resolved.get("TOOLU_EPIC_MULTIPLEXER"), Some("herdr"));
}

#[test]
fn the_configured_multiplexer_is_read_from_the_config_file() {
  let tmp = tempfile::tempdir().expect("temp");
  let config = tmp.path().join("config");
  std::fs::create_dir_all(&config).expect("config dir");
  std::fs::write(
    config.join("toolu.config.json"),
    r#"{"version":1,"multiplexer":"tmux"}"#,
  )
  .expect("config");
  let env = Env::from_pairs([
    ("HOME", tmp.path().display().to_string()),
    ("TOOLU_CONFIG_DIR", config.display().to_string()),
  ]);
  let resolved = with_configured_multiplexer(&env);
  assert_eq!(resolved.get("TOOLU_EPIC_MULTIPLEXER"), Some("tmux"));
}

#[test]
fn an_absent_config_defaults_to_auto() {
  let tmp = tempfile::tempdir().expect("temp");
  let env = Env::from_pairs([("HOME", tmp.path().display().to_string())]);
  let resolved = with_configured_multiplexer(&env);
  assert_eq!(resolved.get("TOOLU_EPIC_MULTIPLEXER"), Some("auto"));
}

#[test]
fn restarting_from_a_worker_restores_the_registry_backend_without_caller_scope() {
  let tmp = tempfile::tempdir().unwrap();
  let paths = Paths::at(tmp.path());
  register(
    &paths,
    tmp.path().to_str().unwrap(),
    toolu_mux::Backend::Rex,
  )
  .unwrap();
  let env = Env::from_pairs([
    ("TOOLU_RESOURCE_HOME", tmp.path().to_str().unwrap()),
    ("REX_BLOCK", "block:other"),
    ("REX_SESSION", "session:other"),
    ("TOOLU_EPIC_MULTIPLEXER", "auto"),
  ]);
  let restarted = super::engine_env(&env).unwrap();
  assert_eq!(restarted.get("TOOLU_EPIC_MULTIPLEXER"), Some("rex"));
  assert_eq!(restarted.get("REX_BLOCK"), None);
  assert_eq!(restarted.get("REX_SESSION"), None);
}

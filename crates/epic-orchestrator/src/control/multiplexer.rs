//! Persisted backend selection for a detached engine.

use crate::paths::Paths;
use serde_json::Value;
use toolu_runtime::config::load;
use toolu_runtime::env::Env;
use toolu_runtime::host::roots::Roots;

/// A worker restarting a registered engine inherits the original backend. Older
/// registries can recover it from launch records when they agree.
pub(super) fn engine_env(env: &Env) -> Result<Env, String> {
  let clean = toolu_mux::rex::unscoped_env(env);
  let paths = Paths::from_env(env);
  let registry = crate::registry::read(&paths)?;
  if registry
    .get("epics")
    .and_then(Value::as_array)
    .is_some_and(|rows| !rows.is_empty())
  {
    if let Some(saved) = registry.get("multiplexer").and_then(Value::as_str) {
      return Ok(clean.with("TOOLU_EPIC_MULTIPLEXER", saved));
    }
    let mut existing = std::collections::BTreeSet::new();
    crate::registry::workers(&paths, |_, record| {
      if let Some(backend) = record["backend"].as_str() {
        existing.insert(backend.to_owned());
      }
    })?;
    if existing.len() == 1
      && let Some(backend) = existing.first()
    {
      return Ok(clean.with("TOOLU_EPIC_MULTIPLEXER", backend));
    }
  }
  Ok(with_configured_multiplexer(&clean))
}

/// `env` with `TOOLU_EPIC_MULTIPLEXER` set from the `multiplexer` config key,
/// unless the caller already pinned one. The new engine process then resolves
/// its herdr/tmux backend from this env alone, with no config file re-read.
fn with_configured_multiplexer(env: &Env) -> Env {
  if env.get("TOOLU_EPIC_MULTIPLEXER").is_some() {
    return env.clone();
  }
  let roots = Roots::new(env.clone(), None);
  let loaded = load::load(&roots, None);
  let Ok(multiplexer) = toolu_runtime::config::multiplexer::Multiplexer::parse(&loaded) else {
    return env.clone();
  };
  env
    .clone()
    .with("TOOLU_EPIC_MULTIPLEXER", multiplexer.as_str())
}

#[cfg(test)]
#[path = "tests/multiplexer_test.rs"]
mod tests;

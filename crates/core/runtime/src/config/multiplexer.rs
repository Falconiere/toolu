//! The global `multiplexer` config key: which pane manager runs worker agents.

use super::load::LoadedConfig;

/// The configured pane manager for worker agents.
///
/// `Auto` prefers herdr and falls back to plain tmux when herdr is not
/// reachable, so a machine with neither installed still gets a clear warning
/// rather than a silent choice. Rex is never selected by `Auto`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Multiplexer {
  /// Prefer herdr; fall back to tmux when herdr is unreachable.
  #[default]
  Auto,
  /// herdr only.
  Herdr,
  /// tmux only.
  Tmux,
  /// Rex only. The `rex` CLI drives sessions and blocks.
  Rex,
}

impl Multiplexer {
  /// The top-level `multiplexer` key, defaulting to [`Multiplexer::Auto`].
  ///
  /// # Errors
  /// `multiplexer must be auto, herdr, tmux or rex` for any other value.
  pub fn parse(config: &LoadedConfig) -> Result<Multiplexer, String> {
    let Some(value) = config.data.get("multiplexer") else {
      return Ok(Multiplexer::Auto);
    };
    match value.as_str() {
      Some("auto") => Ok(Multiplexer::Auto),
      Some("herdr") => Ok(Multiplexer::Herdr),
      Some("herdr-app") => Err(
        "multiplexer herdr-app is unsupported; choose auto, herdr, tmux or rex; recover retired runs with a pre-removal Toolu binary".to_owned(),
      ),
      Some("tmux") => Ok(Multiplexer::Tmux),
      Some("rex") => Ok(Multiplexer::Rex),
      _ => Err("multiplexer must be auto, herdr, tmux or rex".to_owned()),
    }
  }

  /// The spelling the config file and `TOOLU_EPIC_MULTIPLEXER` both use.
  #[must_use]
  pub fn as_str(self) -> &'static str {
    match self {
      Multiplexer::Auto => "auto",
      Multiplexer::Herdr => "herdr",
      Multiplexer::Tmux => "tmux",
      Multiplexer::Rex => "rex",
    }
  }
}

#[cfg(test)]
#[path = "tests/multiplexer_test.rs"]
mod tests;

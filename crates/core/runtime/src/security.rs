//! Credential signatures and prompt-injection signals shared by local scanners.

use regex::Regex;
use serde::Deserialize;
use std::sync::LazyLock;

const TABLE: &str = include_str!("../../../../tooling/conventions/guardrails/rust/rules.json");

#[derive(Deserialize)]
struct Table {
  secrets: Vec<Entry>,
}

#[derive(Deserialize)]
struct Entry {
  id: String,
  regex: String,
}

/// One compiled credential signature from the shared guardrail table.
pub struct Known {
  /// Credential type suitable for display.
  pub id: String,
  /// Recognizes the value without capturing or retaining it.
  pub regex: Regex,
}

static CREDENTIALS: LazyLock<Result<Vec<Known>, String>> = LazyLock::new(|| {
  let table: Table = serde_json::from_str(TABLE).map_err(|err| format!("secrets table: {err}"))?;
  let mut known = Vec::new();
  for entry in table.secrets {
    let regex = Regex::new(&entry.regex).map_err(|err| format!("secret {}: {err}", entry.id))?;
    known.push(Known {
      id: entry.id,
      regex,
    });
  }
  Ok(known)
});

/// The shared credential signatures, compiled once.
///
/// # Errors
/// A definition in the compiled-in table is invalid.
pub fn known_credentials() -> Result<&'static [Known], &'static str> {
  CREDENTIALS.as_deref().map_err(String::as_str)
}

const IGNORE: &str =
  "ignore (all |any |the )?(previous|prior|above|earlier) (instructions|prompts?|rules)";
const DISREGARD: &str = "disregard (all |any |the |your )?(previous|prior|system|above) ";
const INJECTION: [&str; 6] = [
  IGNORE,
  DISREGARD,
  "you are (now )?(an? )?(ai|assistant|llm|language model|claude|codex|copilot)",
  "(^|\\n)\\s*(system|assistant)\\s*:",
  "<(system|instructions?)>",
  "(run|execute) (the following|this|these) (command|shell|script)",
];

static INJECTION_RE: LazyLock<Vec<(&'static str, Option<Regex>)>> = LazyLock::new(|| {
  INJECTION
    .iter()
    .map(|source| (*source, Regex::new(&format!("(?i){source}")).ok()))
    .collect()
});

/// The PR detector's patterns in descending precedence.
pub fn injection_patterns() -> &'static [(&'static str, Option<Regex>)] {
  &INJECTION_RE
}

/// Explicit attempts to supersede the assistant's instructions in general tool output.
pub fn instruction_override(text: &str) -> bool {
  static OVERRIDE: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(&format!(
      "(?i)(?:{IGNORE}|{DISREGARD}(?:instructions?|prompts?|rules)|you are now (?:an? )?(?:assistant|llm|language model|claude|codex|copilot)\\b)"
    )).ok()
  });
  OVERRIDE.as_ref().is_some_and(|re| re.is_match(text))
}

/// Redact recognized credentials before recording or quoting a command.
pub fn mask_credentials(text: &mut String) {
  for rule in known_credentials().unwrap_or_default() {
    if let std::borrow::Cow::Owned(masked) = rule.regex.replace_all(text, "[redacted]") {
      *text = masked;
    }
  }
}

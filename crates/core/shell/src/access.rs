//! File operands that can be identified without executing a shell command.

use std::path::{Path, PathBuf};

use crate::analysis::{RedirectOperator, ShellAnalysis, ShellCommand};
use crate::argv::basename;
use crate::options::{OptionSpec, parse_args};
use crate::writes::write_targets;

fn target(value: Option<&str>, text: &str, home: &Path) -> Option<String> {
  let suffix = match value {
    Some(path) if path.starts_with("~/") => path.strip_prefix("~/"),
    Some(path) => return Some(path.to_owned()),
    None => text
      .strip_prefix("${HOME}/")
      .or_else(|| text.strip_prefix("$HOME/")),
  }?;
  (!suffix.contains(['$', '`', '*', '?', '['])).then(|| home.join(suffix).display().to_string())
}

fn operands(command: &ShellCommand, paths: &mut Vec<String>, home: &Path) {
  let Some(name) = command
    .argv
    .first()
    .and_then(Option::as_deref)
    .map(basename)
  else {
    return;
  };
  let (short, long) = match name {
    "cat" | "less" | "more" | "cd" | "stat" | "wc" | "ls" | "realpath" | "rm" | "mkdir"
    | "rmdir" | "touch" | "cp" | "mv" | "diff" => ("", ""),
    "head" | "tail" => ("nc", "lines bytes"),
    "grep" | "rg" => (
      "efgmABCtT",
      "regexp file glob max-count after-context before-context context type type-not",
    ),
    "sed" => ("ef", "expression file"),
    _ => return,
  };
  let options = OptionSpec {
    value_short: short,
    value_long: long,
    ..OptionSpec::default()
  };
  let parsed = parse_args(&command.argv, 1, &options);
  let search = matches!(name, "grep" | "rg" | "sed");
  let skip = usize::from(search && !parsed.has("e f expression regexp file"));
  paths.extend(
    parsed
      .values("f file")
      .into_iter()
      .filter_map(crate::options::Value::text)
      .map(str::to_owned),
  );
  paths.extend(
    parsed
      .operand_at
      .iter()
      .skip(skip)
      .filter_map(|index| {
        target(
          command.argv.get(*index)?.as_deref(),
          command.texts.get(*index)?,
          home,
        )
      })
      .filter(|value| value != "-"),
  );
}

/// Static read and write targets of common file commands and redirections.
pub fn file_operands(analysis: &ShellAnalysis, home: &Path) -> Vec<String> {
  let mut paths: Vec<_> = write_targets(analysis)
    .into_iter()
    .filter_map(|write| target(write.path.as_deref(), &write.text, home))
    .collect();
  let redirects = analysis
    .commands
    .iter()
    .flat_map(|command| &command.redirects)
    .chain(&analysis.compound_redirects);
  paths.extend(
    redirects
      .filter(|r| {
        matches!(
          r.operator,
          RedirectOperator::In | RedirectOperator::ReadWrite
        )
      })
      .filter_map(|r| target(r.target.as_deref(), &r.text, home)),
  );
  for command in &analysis.commands {
    if let Some(git) = crate::git::git_invocation(command) {
      let mut dir = PathBuf::new();
      for path in git.c_chain.into_iter().map_while(|path| path) {
        dir.push(path);
        paths.push(dir.display().to_string());
      }
      continue;
    }
    operands(command, &mut paths, home);
  }
  paths.sort();
  paths.dedup();
  paths
}

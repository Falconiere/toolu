//! toolu core, `mux` layer: which pane manager runs worker agents, and how to
//! reach it. herdr is the tmux-based agent manager toolu has always driven;
//! plain tmux is the fallback that needs no extra install. Rex is an opt-in
//! backend that drives the `rex` CLI. This crate resolves the configured
//! [`Multiplexer`] to a concrete [`Backend`] and answers the reachability
//! questions the doctor and the engines ask.

pub mod backend;
/// Reachability probes for herdr, tmux, and rex.
pub mod detect;
mod git_worktree;
/// The Rex driver: sessions, blocks and worktrees.
pub mod rex;
/// The capture-pane fallback for `agent_status`.
pub mod status;
#[cfg(test)]
#[path = "tests/support_test.rs"]
mod test_support;
/// The plain-tmux driver: sessions, panes and worktrees.
pub mod tmux;

pub use backend::{Backend, resolve};
pub use detect::{herdr_reachable, session_name, socket_path, tmux_available};
pub use toolu_runtime::config::multiplexer::Multiplexer;

/// This crate's layer in `tooling/conventions/guardrails/rust/layers.json`.
pub const LAYER: &str = "mux";

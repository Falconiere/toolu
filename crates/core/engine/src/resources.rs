//! Machine capacity shared by hosts, epics and both implementations
//! (`packages/toolu-core/src/resources`, #421): state, policy and lock,
//! pressure holds, leases, worktree bindings and the managed job a ledger
//! check runs under; agent migration and worktree fences for the epic engine (#435).

/// Reclaiming agent leases whose owner and agent are gone.
pub mod agents;
/// A worktree's resource binding.
pub mod binding;
/// Persistent output for managed jobs.
pub mod job_logs;
/// Detached job result records.
pub mod job_results;
/// A command under a job lease.
pub mod jobs;
/// Admission, patches, release and reconciliation.
pub mod leases;
/// The resource lock and atomic JSON writes.
pub mod lock;
/// Sustained-pressure decisions.
pub mod pressure;
/// FIFO admission for managed jobs.
pub mod queue;
/// Machine sampling.
pub mod sample;
/// The resource state and policy.
pub mod store;
/// Agent migration and worktree fences.
pub mod transitions;

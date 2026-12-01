//! FIFO job waiters persisted with resource state.

use std::time::{Duration, SystemTime};

use toolu_runtime::json::ordered::Ordered;
use toolu_state::time::{iso_millis, parse_iso};

use super::leases::{LeaseRequest, pid, text};
use super::lock::process_alive;
use super::store::field_mut;
use crate::ledger::jq::{number, string};

const STALE: Duration = Duration::from_secs(120);

fn live(waiter: &Ordered, now: SystemTime) -> Result<bool, String> {
  let owner = process_alive(pid(waiter, "ownerPid").unwrap_or(0.0))?;
  let fresh = text(waiter, "heartbeatAt")
    .and_then(parse_iso)
    .is_some_and(|at| now.duration_since(at).map_or(true, |age| age <= STALE));
  Ok(owner && fresh)
}

/// Remove dead or stale waiters without disturbing the queue on a probe error.
pub(crate) fn reconcile(state: &mut Ordered, now: SystemTime) -> Result<(), String> {
  let Some(Ordered::Array(waiters)) = field_mut(state, "waiters") else {
    return Ok(());
  };
  let mut expired = Vec::new();
  for (index, waiter) in waiters.iter().enumerate() {
    if !live(waiter, now)? {
      expired.push(index);
    }
  }
  for index in expired.into_iter().rev() {
    waiters.remove(index);
  }
  Ok(())
}

/// Refresh `req` in its existing queue position, or append it as a new waiter.
pub(crate) fn touch(
  state: &mut Ordered,
  req: &LeaseRequest,
  now: SystemTime,
) -> Result<(), String> {
  if state.get("waiters").is_none() {
    state.set("waiters", Ordered::Array(Vec::new()));
  }
  let Some(Ordered::Array(waiters)) = field_mut(state, "waiters") else {
    return Err("invalid resource state".to_owned());
  };
  let stamp = iso_millis(now);
  if let Some(waiter) = waiters
    .iter_mut()
    .find(|waiter| text(waiter, "key") == Some(&req.key))
  {
    waiter.set("heartbeatAt", string(&stamp));
  } else {
    waiters.push(Ordered::Object(vec![
      ("key".to_owned(), string(&req.key)),
      ("ownerPid".to_owned(), number(f64::from(std::process::id()))),
      ("heartbeatAt".to_owned(), string(&stamp)),
    ]));
  }
  Ok(())
}

/// The number of live waiters ahead of `key`; absent callers join after all.
pub(crate) fn position(state: &Ordered, key: &str) -> usize {
  match state.get("waiters") {
    Some(Ordered::Array(waiters)) => waiters
      .iter()
      .position(|waiter| text(waiter, "key") == Some(key))
      .unwrap_or(waiters.len()),
    _ => 0,
  }
}

/// Remove `key` after admission or its final refusal.
pub(crate) fn remove(state: &mut Ordered, key: &str) {
  if let Some(Ordered::Array(waiters)) = field_mut(state, "waiters") {
    waiters.retain(|waiter| text(waiter, "key") != Some(key));
  }
}

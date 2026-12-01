# epic-orchestrator — Epic Orchestrator

Drive a GitHub, Jira, or Linear epic to merged PRs: dependency graph, herdr
worktrees, parallel workers on Claude Code, Codex, Cursor Agent, Muse Code or Grok Build
(delivery-flow from brainstorm through PR and babysit) routed by Jev
complexity, a merge gate with GitHub auto-merge, rate-limit and progress
guardrails, and cleanup. See the plugin README for trackers, hosts, and
guardrails. The [attention notification POST contract](notification-post.md)
records retry, duplicate, and loss behavior for the optional URL destination.
To write a new GitHub epic in the shape this engine reads, use the
[`epic-creator`](../../plugins/epic-creator/README.md) plugin.

## Install

```text
/plugin install epic-orchestrator@toolu
```

```bash
toolu plugins install delivery-flow epic-orchestrator --host codex
toolu plugins install delivery-flow epic-orchestrator --host cursor
toolu plugins install delivery-flow epic-orchestrator --host muse --approve
toolu plugins install delivery-flow --host grok
```

Grok Build workers use Grok's native plugin installation. The plan ledger
stays under `.claude/tmp/plan-ledger/` for existing worktrees.

Requires `delivery-flow` and its `toolu`, `toolu-review`, `pr-babysit`, and `brainstorm` dependencies. Runtime binaries: `toolu`, `gh`, and the selected multiplexer: `herdr`, `tmux`, or `rex`.

## Local workers

Workers run on this machine through Herdr, tmux, or Rex. Auto selection prefers
reachable Herdr, then tmux. Rex runs only when `multiplexer` is `rex`. The registry saves the selected backend for engine restarts. Rex worker records retain the session and root block IDs, so a display-label change preserves the worker address. Local launches,
reports, notifications, answers, recovery and cleanup retain their existing
contracts. The read-only fleet dashboard and peer HTTP views remain available.

Remote execution, hc terminals and relay messaging have been removed. Existing
retired registrations/state must be settled with the previous binary before the
shared resident engine can start. Refusals identify the affected path and never
retarget workers or erase their work. See [upgrade guidance](../delegation.md).

## Usage

```bash
# Dry-run: show waves, blockers, and the first launch batch
# (or ask the agent: "dry-run epic owner/repo#N")

# Read the resident engine's versioned overview while a run is live
toolu epic status --json
# Start a foreground engine and local dashboard when no engine is running
# (default: http://127.0.0.1:7717/)
toolu epic serve
# Disable HTTP while keeping the control socket
toolu epic engine --no-http
# Register an epic and start the engine; wait for its next judgment
# (Claude Code: a background call, 45-minute default limit;
# Codex, Cursor Agent and Muse Code: a loop). Run these outside the host's
# sandbox: Codex's and Muse's block the engine socket with
# "Operation not permitted".
toolu epic start <state_dir>
toolu --json epic wait --epic <epic-key> --max-seconds 480
```

Every action is a `toolu epic` verb (reference: [`docs/cli/epic.md`](../cli/epic.md)):

| Verb      | Role                                                                                         |
| --------- | -------------------------------------------------------------------------------------------- |
| `graph`   | Build graph (GitHub, Jira, or Linear), classify issues, pick launch batch                    |
| `route`   | Jev complexity tier, then host, model, and effort per issue                                  |
| `launch`  | Clone/fetch, herdr worktree + routed host agent, worker brief                                |
| `gate`    | Assess/merge PR; `--auto` arms GitHub auto-merge; `--admin` only for protection-only blocks  |
| `finish`  | Snapshot, then tear down agent/worktree after merge; a live engine is told, never relaunches |
| `cleanup` | Unregister locally finished epics or missing state directories; preserve files and Git state |
| `close`   | Post the summary and close the epic in its tracker; the engine then runs the `toolu gc` sweep |
| `release` | Release a coupling hold so the issue launches next                                           |
| `report`  | Worker phase reporter                                                                        |
| `wait`    | The orchestrator's next judgment from the resident engine                                    |
| `job`     | Run a managed command; `--wait [id]` claims one detached result ([contract](../../plugins/epic-orchestrator/README.md#machine-resources-and-lifecycle)) |
| `metrics` | Epic runs measured from the engine journal, beside the TypeScript baseline                   |
| `summary` | One epic's report: measures, budgets and token use per worker                                |
| `baseline`| Derive the TypeScript-era baseline from recorded epic state directories                      |

Full procedure: `plugins/epic-orchestrator/skills/epic-orchestrator/SKILL.md`.

`toolu epic job --detach -- <command>` returns a job id while the bound
worktree's job runs. Once it finishes, an enabled post-tool hook after an edit
or shell call, or an enabled prompt hook on a normal prompt, tells the agent
`job <id> finished: exit <code>: <label>` once. Failed jobs include their
recorded output after that line; stale results are marked. The engine can also
prompt a live idle worker with the result. Engine prompts, hook notices and
`--wait` share the same claim, so a result already reported cannot be claimed
again. A worker does not need to poll for the result.

Epic workers keep focused checks blocking. For the full gate, run
`toolu ledger run <doc> --step <n> --detach` in a plan, or
`toolu epic job --detach -- <command>` outside a plan. While it runs, do only
read-only or out-of-tree work: do not edit tracked files or run cargo in the
worktree. The result arrives at the next tool call or as a pane prompt. If
nothing useful remains, call `toolu epic job --wait` once. Never sleep and
retry around admission or poll for completion.

For GitHub epics, the tracker uses body and labels from a native sub-issue
listing when they are present. If the native list omits either field, it fetches
that child once for the missing details. Task-list children reuse their initial
issue GET. Dependency and closing-PR requests still run for every child; an API
rate limit fails graph construction rather than silently dropping blockers.

A running engine sees children added to its epic without a restart. A refresh
rebuilds the graph and adds new children: it runs when a native epic's
sub-issue list changes while one of its PRs waits, after every merged issue's
cleanup, and every 15 minutes for Jira and Linear. A worker whose issue cannot
fit the PR size budget keeps its work on `<branch>-rest` and proposes slices;
the orchestrator skill applies a split that keeps every acceptance criterion
in exactly one slice (`references/size-split.md`), so slice 2, blocked by the
narrowed issue, starts after that issue merges.

## Quiet babysit checks

Each PR check first sends conditional REST requests for the PR, its checks and
statuses, its comments and its reviews, following saved next-page links. On a
scheduled check where every one of them answers `304`, the engine may reuse the
last pr-babysit collection instead of collecting again. More conditions must
hold:

- That collection ended in keep-going while the issue was in `babysit`, and
  GitHub was not still computing mergeability (`mergeable_unknown`).
- The issue is still in `babysit`, never `ready`, and its phase has not changed
  since.
- No comment or review list ended on a full page of 100 with no next link,
  since a new item there would sit on a page the saved links never fetch.
- The babysit state file still holds the bytes that collection wrote.
- No move of the PR's base branch has been seen since. The engine watches a
  base branch only while one of its PRs is `ready`, and a merge the engine
  makes forces an immediate check, so an outside push to a base with no ready
  PR is seen within the 15-minute bound.
- The collection is less than 15 minutes old.

A worker report or another immediate check always collects. GitHub shows
review-thread resolution only through GraphQL, so a thread resolved in the UI
is seen at most 15 minutes late. A skipped check decides nothing, so it never
queues a merge. Its `github-check` journal row carries `"babysit":"skipped"`
and `babysitCollectedAt`, and it is not counted as a decided check. The memo
lives in memory, so after a restart the engine collects first.

## Uncertain merges

The merge queue sends one PUT pinned to the verified PR head. If GitHub times
out, drops the response or answers 5xx, the engine holds that queue head and
raises `merge uncertain` attention. The PUT may have applied; inspect the PR on
GitHub before taking manual action. A later observation that the PR merged
releases the hold and starts cleanup. The hold survives an engine restart.
The engine does not resend an uncertain PUT or try the admin merge path.
Definite policy, authentication and validation refusals remain refusals. An
invalid URL, or a DNS or connection failure known to happen before the PUT is
sent, is reported as a local failure. The admin path
is available only for a protection refusal.

## PR size budget

Before the queue head arms auto-merge or merges, the engine measures the pull
request's head commit in the worker's worktree with the pr-size gate's own
function, against that worktree's `gates.prSize` config (see
[config](../config.md)). It measures the head it would merge, not the
checkout, so a split that was never pushed does not pass for it. When the mode
is `block` or `ask` and the head is over budget, or the head or its base ref is
missing in the worktree, the engine disarms auto-merge, sends no merge, and holds the head with
`merge refused` attention naming the count, for example `merge refused: pr
size over budget: 412 of 300 code lines, 9 of 100 files against origin/main`.
The count equals the `size` row of `toolu ledger verdict status` in that
worktree when it is checked out at the head. This covers workers whose host loads no toolu hooks and pushes typed
in a terminal. Under `advise` or `off`, when Git cannot diff the branch, or
when no worktree is recorded, the engine merges as before.

## Uncertain rebase pushes

The engine rebases a parked worker's branch and pushes it with
`--force-with-lease`. If the push reports an error, it reads the exact remote
branch once. A remote SHA equal to the rebased local HEAD confirms success.
An explicit Git rejection with a different readable remote SHA, or a failed
local pre-push hook, hands the rebase to the worker; the engine never
overwrites the other writer's ref. If the push may have reached the remote
but the remote cannot be read or the result is inconclusive, the engine holds
the queue head and raises `rebase push uncertain` attention. It does not push
again or send a worker `REBASE` prompt. Inspect the remote branch and PR head
before taking manual action; the hold survives an engine restart.

## Tracker close recovery

Closing a GitHub, Jira, or Linear issue or supported epic writes its delivery
comment intent under `close-intents/` in the epic state directory before
posting. A manual gate without `--state-dir` uses the local resource root.
Before any new POST, toolu checks the tracker's comments for the original text.
The receipt keeps that text if a later summary changes. If the comment landed
but the close or Done transition failed, rerun `toolu epic close` or the merged
issue's gate using the same state directory to finish the transition without
another comment.
A recovered resident close tries this safe path once. A persistent failure
remains blocked for explicit action.
An incomplete comment listing or unreadable receipt stops the close; it does
not authorize a second POST. Already-done items receive no delivery comment.

## Registry cleanup

Use `toolu epic cleanup --dry-run` to preview stale registry entries, then
`toolu epic cleanup` to unregister them. Both return JSON with `dry_run`,
`removed` (proposed removals in a preview), and `retained`; each item has its
original registry `entry` and a `reason`.

Cleanup uses local completion, closure and directory evidence, with no age
threshold or tracker requests. Active workers, pending actions, unfinished
teardown, failed or uncertain closure, and unreadable or malformed state keep
an entry registered. State files, journal history, worktrees, branches and
tracker issues stay in place. Repeating cleanup is harmless. It runs through
the resident engine when one owns the state, or takes its ownership lock
without starting workers. It affects this machine only; run it separately on
peers. To remove abandoned unfinished work, finish it explicitly first.

## Machine cleanup after close

After the engine closes an epic it runs the `toolu gc --apply` sweep scoped
to that epic: toolu-made worktrees whose branch is merged into the origin
default branch and clean (a squash-merged branch is not an ancestor, so its
worktree stays listed for a human), the epic's own worker branches once
merged, `refs/epic-wip/<key>` snapshots of finished issues, job logs past
retention, and the idle Colima gate profile. It journals one `gc-swept` row with the
summary, or `failed: <note>`. A failed sweep never blocks the epic. The sweep is
journaled as `gc-intent` and `gc-done`; a restart between them runs it again,
which is safe to repeat. Run `toolu gc` without `--apply` to preview. Registry
cleanup above is separate and never removes worktrees or branches.

## Finish recovery

When the worker's agent and pane are already gone and the PR is merged,
`toolu epic finish <state_dir> <key>` treats the shutdown as done: it
snapshots when the worktree still exists, removes what remains, and releases
the lease, so just retry the finish. A retry also accepts a recorded agent
lease that has already been released. A replacement owner or a live managed
job in the worktree still prevents removal.

## Engine events

The resident engine subscribes to herdr (`events.subscribe`) instead of polling.
herdr answers one request per socket connection, so each herdr call, the
session's ping and snapshot included, opens its own connection; only the
subscription stays open.

A detached job announces `job-done` through the engine socket when its result is
saved. If the worker agent is idle, the engine claims each finished result and
queues a `job` prompt with its result line and any failed command output. A job
that finishes while the agent works stays pending until herdr reports the agent
idle through a status event or snapshot. Repeated events do not resend a
claimed result.

The journal stores one JSONL file per UTC day. A single append writes a complete
record and syncs the daily JSONL file before updating `sequence.index` and
`sequence.offsets`. Consecutive journal steps the engine drains from the front
of its outbox share one lock hold and one JSONL sync for the whole batch, then
run each row's follow-ups in order so every line is synced before any effect.
Those index files are rebuildable caches; neither their writes nor the containing
directory are synced. Missing, stale or corrupt caches rebuild from complete
JSONL records on the next append or paged read. An incomplete trailing line is
ignored. If a day file is truncated, recovery resumes sequence allocation from
the last complete record still in the log.
On macOS the daily JSONL file uses plain `fsync`. Flushed rows survive a process
crash or kill, but the latest rows may be lost in a power cut. Other platforms
keep the existing full file sync. The caches remain rebuildable on every
platform.
Readers decode each record directly into its fields. Missing or non-string text
fields are empty, and rows without an unsigned sequence are ignored. Token
lookups skip lines without the encoded token before parsing, then compare the
decoded `token` field exactly. Notify deduplication scans all retained days;
report and answer deduplication read only yesterday and today in UTC.

The local control socket is mode `0600`. A connected peer has five seconds
total to finish one JSON request line (up to 16 MiB); idle, incomplete and
slow-trickling requests close at that deadline. Once a valid request is read,
its reply is not subject to the read deadline, so `wait` and `replace` may
finish later. Stopping the engine joins incomplete request readers; accepted
reply workers keep their existing lifetime. [Release resource
measurements](evidence/control-request-deadline.md) show the before/after
thread and descriptor counts for stalled peers.
The engine starts its dashboard at `http://127.0.0.1:7717/` by default. A
sidebar lists the overview, each registered epic, hosts and the journal, and
the page shows the selected one. The overview has the counters, the attention
items and the workers running now in every epic. An epic shows its issues
grouped by wave: the current wave is open, and each other wave is one line
with its counts that opens on a click. Each row links to the issue in its
tracker. The journal is followed without polling. `#epic=<key>`, `#view=hosts`
and `#view=journal` link to a view. `toolu epic status --json <key>` returns
one epic or worker through the local control socket.

Selecting a worker opens its page beside the sidebar: agent status, links to
its tracker issue and pull request, and Screen, Logs, Plan and Phases tabs.
With the token, Screen reads the agent's live pane every 2 seconds while
selected and visible; a blocked agent shows the `herdr agent attach` command to
copy. Logs lists this worker's managed jobs and Claude Code task output,
follows the selected log every second while selected and visible, and offers a
jump to the latest output after scrolling up. The list distinguishes running
and done sources and reports empty or unreadable logs. Plan lists the plan
ledger steps and Phases the phase history. `#issue=<key>` links to a worker
page, and its back link returns to the worker's epic. Logs are local to the
serving machine; the peer dashboard link opens that machine's logs.

### Dashboard control

The dashboard can also control the engine that serves it: pause or resume all
epics, one epic or a host, answer a worker, release a coupling hold and
acknowledge attention. Peers stay read-only.

To unlock it, run `toolu epic token url` and open the URL it prints. The token
travels in the `#token=` fragment, so it never reaches a server log; the page
keeps it in this tab's `sessionStorage` and removes it from the address bar, so
a copied dashboard URL holds no token. Treat the token URL like a password:
anyone who opens it can type into agents that run with approval bypass.
`[ LOCK ]` forgets the token in this tab. After `toolu epic token new`, the next
action gets `401`, nothing changes on the engine, and the page shows
`● 401 · TOKEN ROTATED` until you open the new URL.

Every action needs the token, even on loopback, and is journaled with `by=web`;
the page shows the result and then the change as the journal stream arrives.
`ANSWER` reports `✓ DELIVERED`, `● REFUSED · <code>` or `▲ UNCERTAIN`; an
uncertain answer may still reach the worker, so check its screen before sending
again.

## Hosts

`toolu epic hosts pause <host>` takes one host (`claude`, `codex`, `cursor`, `muse` or
`grok`) out of rotation, and `toolu epic hosts resume <host>` brings it back;
the dashboard does the same through `POST /api/v1/actions/host-pause` and
`host-resume`. The pause lives in the shared resource store, so it is
machine-wide and survives an engine restart. New agents route to the other
hosts; workers already running keep running, and a relaunch that would return
to the paused host waits with the reason `host paused`. Resuming also clears
the host's usage-limit cooldown, in the shared store and in every epic's
`hosts.json`, so an operator who knows a limit has reset can put the host back
at once. `/api/v1/hosts` reports `paused`, `paused_by` and `paused_at` for each
host. A manual `toolu epic launch --kind <paused host>` is refused unless
`--force` is passed.

`toolu epic token url` prints the running engine's dashboard URL with the token
in its `#token=` fragment. `toolu epic token new` rotates the token without a
restart.

Peers stay read-only. The versioned HTTP contract, the action routes and the
token rules are in [`docs/epic-status-api.md`](../epic-status-api.md).
`toolu epic report` writes the status file and, when the engine is down, a spool
the next start applies in order. Stall deadlines belong to each issue: 45
minutes, or 120 minutes while the phase is babysit. The 30-second tick is for
checkpoints, not for herdr.

`toolu epic notify` also spools a worker notice. The engine writes its token to
the durable notify journal before recording the spool marker and deleting the
file. If it restarts between those writes, it recognizes that token across the
retained journal and does not raise attention or relay to a sibling again.
An already recorded token also discards a stale spool file on a live retry.
Distinct tokens remain distinct notices; the existing recipient cooldown still
limits relay frequency. A crash after journaling but before the herdr prompt
can leave the sibling without that prompt. A prompt whose result is uncertain
cannot be proved delivered exactly once without a receiver acknowledgment.

Resource leases use a `state.lock` directory under the resource home. If an
external command creates a regular file there, lease commands report its path
and ask you to confirm no resource update is using it, then remove the file.
Inspect the named file before removal; toolu leaves its contents untouched.

## Metrics and budgets

`toolu epic metrics` (narrowed with `--epic` and `--since`) folds the engine journal
into lead time, phase shares, first `ready` to merged (split into queue, rebase,
CI, merge and rework), rebase rounds by engine or worker, worker prompts by
reason, judgments and their waits, orchestrator wake-ups, GitHub requests
(the share answered `304`, points, the interval each check scheduled next),
job admission waits and pressure holds, relaunches, host switches, cooldowns,
and the engine's peak memory and CPU time. The text form sets each measure
beside the TypeScript baseline; `--json` prints the document, which
`/api/v1/metrics` also serves (`$defs/epicMetrics` in `toolu commands
--schema`). A measure with no records is `null`; nothing is estimated.

| Budget | Limit | Held by |
|---|---|---|
| `judgment-free-wakeups` | 0 `wait` replies without a judgment | scripted epic in CI |
| `prompts-while-waiting` | 0 worker prompts without a babysit finding | scripted epic in CI |
| `rebase-without-conflict` | 0 `REBASE` prompts without a conflict hand-off | scripted epic in CI |
| `verdict-reaction` | 0 green verdicts that waited for another check | scripted epic in CI |
| `check-gap` | each check schedules the next at most 180 s out | scripted epic in CI; it catches a changed interval or a backoff, not an observed delay |
| `ready-to-merged` | p90 at most 240 s from first `ready` to merged, CI excluded, issues without rework | scripted epic in CI |
| `idle-engine` | 10 MB resident, no timer under 30 s | `crates/epic-orchestrator/tests/idle_budget.rs` on Linux |

Real runs report the same table: `toolu epic summary <epic>` prints it with the
measures beside the baseline and token use per worker (Claude Code
transcripts, Codex rollouts, Muse session logs and Grok usage records; OpenCode and Cursor rows say
`unavailable`).
The engine appends the same section, without token rows or usage history, to the
epic's closing comment.

The private summary also reports **Agent usage**: each launch attempt, its
captured session, last observation, final-snapshot flag and native counters.
JSON adds a versioned `usage` object with `attempts`, deduplicated `sessions`,
known `totals`, `coverage` and gap `reasons`; existing `tokens` rows retain their
original latest-session meaning. A resumed session counts once in the known
subtotal, even when several attempts reference it.

Local epic launches retain compact `usage_history` snapshots in their issue
records. Toolu checkpoints before replacement, after launch acknowledgement,
and after the agent stops but before removing its worktree. Final snapshots
survive native-log deletion. Empty or unreadable native logs (including child
logs) are unavailable. Recognized quantities from a partly malformed log remain
partial and cannot be finalized as complete; legacy token rows keep their
existing permissive parsing. A failed refresh keeps prior counters, their
observation time and a stale reason. Malformed history or a failed persistence
write stops the affected lifecycle operation rather than discarding evidence.
The report itself does not write records.

Coverage is `complete` only when all attributed sessions have final counters
and there are no known gaps; live or stale snapshots and legacy relaunch gaps
are `partial`. With no measurable sessions it is `unavailable`, and totals are
`null`. Known subtotals do not estimate missing sessions. Earlier attempts that
predate history capture cannot be reconstructed. These reports cover local epic
workers, not every session on a machine or non-epic Toolu calls.

Normalized input includes Claude's separate cache-read and cache-write counters.
Codex, Muse and Grok input already includes their cached-input component. Output
already includes reasoning where the host reports it that way: cache and
reasoning details remain in native counters and are not added again to the
input-plus-output total. These are session token counts, not dollar costs or a
ranking of agent productivity. Existing journal lead time ends at cleanup;
it is not a new launch-to-merge measurement.


The baseline is `benchmarks/epic-baseline.json`, derived from the TypeScript
watcher's state directories as of 2026-10-04:

```sh
toolu epic baseline --state ~/.claude/epics --until 2026-10-05T01:30:00Z --outlier falconiere-toolu-orm-145
```


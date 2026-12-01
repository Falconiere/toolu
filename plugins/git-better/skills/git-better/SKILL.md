---
name: git-better
description: "Use to write a commit message, name a branch, or fix a git-better rejection. Follow scoped Conventional Commits with an Intent: trailer and semantic branch names."
---

# git-better

The `semantic-git` rule checks Bash commits and branch creation before git runs.
In default `block` mode it denies invalid messages or names with failed checks
and an example. Correct and retry; never work around the rule.

## Commit messages

```text
feat(git-better): block commits without an intent trailer

Optional body: what changed and anything a reviewer needs.

Intent: agents can tell why a commit exists without opening the diff
Risk: low
Refs: #740
```

- **Subject:** `type(scope): description`, at most 72 characters, no trailing
  period, and a lowercase imperative description (`add`, `fix`, `drop`). The
  type comes from `commit-prefixes.txt` (`feat`, `fix`, `docs`, `refactor`,
  `test`, `perf`, `build`, `ci`, `chore`, `style`, `revert`). The scope names
  the area that changed.
- **Body:** optional, after a blank line.
- **Trailers:** the last paragraph, one `Key: value` per line. Keep every
  trailer in that one paragraph, `Co-Authored-By:` included, with no blank
  line between them: git reads only the last paragraph.
  - `Intent:` is required. In one line, say why the change is needed: the
    problem it solves or the goal it serves, not what the diff does.
  - `Risk: low|medium|high` is optional.
  - `Refs:` is optional. Use it for issues and tickets (`#740`, `ENG-12`), and
    never put a ticket in front of the subject.
  - A breaking change needs `!` before the colon and a
    `BREAKING-CHANGE: <what breaks>` trailer, spelled with a hyphen. Git reads
    no trailers at all after a `BREAKING CHANGE:` line.
- **Always allowed:** `fixup!`, `squash!` and `amend!` subjects, `--amend
  --no-edit`, and `-C`. A `wip:` subject is allowed only off the base branch,
  and only when the branch will be squashed.

Pass the message so the rule can read it before the command runs: `-m` values,
a heredoc (`-m "$(cat <<'EOF' … EOF)"` or `-F - <<'EOF'`), a file that already
exists (`-F msg.txt`), or `--trailer 'Intent: …'`. The rule never guesses a
message it cannot read, such as `-m "$MSG"`, a pipe or the editor. It explains
instead, so check the message first:

```bash
toolu git-better check --message-file msg.txt
toolu git-better check -m "fix(cli): handle a missing flag" -m "Intent: the command crashed without it"
```

## Branch names

`<type>/[<ref>-]<slug>`: `feat/653-pause-and-resume-an-agent`,
`fix/ENG-12-retry-timeouts`, `docs/readme`. Use one `/`, an optional issue
number or tracker key, then a short lowercase kebab-case description. The rule
checks new names from `checkout -b/-B`, `switch -c/-C`, `branch <new>`,
`branch -m/-c`, `worktree add -b/-B` and Worktrunk's `wt switch -c/--create`. Existing branches, the base branch and
`release-please--*` are exempt.

```bash
toolu git-better check --branch feat/740-git-better
```

## Worktrees for parallel tasks

When you work on several tasks at once, give each its own semantic branch and
worktree so the tasks never share a working tree. Use Worktrunk first when it
is installed (`command -v wt`); it places the worktree as its config says:

```bash
wt switch --create feat/740-parallel-task --no-cd   # prints the worktree path
```

Without Worktrunk, use git and keep every worktree in `<repo>.worktrees/`
beside the main checkout:

```bash
git worktree add ../toolu.worktrees/740-parallel-task -b feat/740-parallel-task
```

Run the second form from the main checkout, and replace `toolu` with the
repository's directory name. The epic engine's tmux and Rex backends create
worker worktrees the same way.

## Reading a branch

Read what a branch did from its commits, not its diff:

```bash
toolu git-better context        # this branch against its base: intents, areas, risk, refs
toolu git-better log            # each commit since the base; or: toolu git-better log main..HEAD --limit 50
toolu git-better pr             # draft PR title and body
toolu git-better pr --squash    # squash message with every commit's trailers merged
toolu git-better pr --base feat/740-x-parent  # one stacked layer, drafted against its parent branch
```

`--base <ref>` on `context` and `pr` reads `<ref>..HEAD`. In a stack of
dependent PRs, this keeps each layer's draft and summary to its own commits.
Use a branch name, tag, commit ID, or revision expression such as `HEAD^`.
Both commands report an error if the ref does not resolve to a commit.

Read why from the commits and what from the digest. `toolu code-review digest`
lists each changed file with its `+N -M` counts, the items its changes sit in
(with line ranges) and a few bounded hunks, branch and uncommitted changes
together, with no model call. Read only the ranges it prints:

```bash
toolu code-review digest                      # this branch and local changes against its base
toolu code-review digest --since HEAD         # uncommitted and untracked changes only
toolu code-review digest --path src/lib.rs    # one file; repeatable
```

Add `--json` for one machine-readable document. A session that starts on a
feature branch gets the same summary as `context`. Edit the `pr` draft before
using it: it keeps each `Intent:` and `Refs:`, so a squash merge keeps them too.

## GitHub operations

Prefer the GitHub CLI (`gh`) when it supports the operation and has access to
the repository. Use `gh issue view` to read an issue, `gh pr view` to inspect a
pull request, and `gh pr checks` to read its checks. Use `gh api` for GitHub
endpoints without a dedicated command. When publishing a reviewed PR draft,
pass its title and body file to `gh pr create`. Local commits, branches and
history use Git and work offline.

## Provenance notes

After each successful commit, git-better attaches a JSON note under
`refs/notes/git-better`. It records the branch, base, host and session, and the
changed areas and files. Read it with
`git notes --ref git-better show <commit>`. Run `toolu git-better setup` once per
repository so amend and rebase carry the notes.

## Settings

`gitBetter` in `toolu.config.json`:
- `mode`: `block`, `advise` or `off`.
- `requireScope` and `requireRef`.
- `allowWip`.
- `types`.
- `notes`, `areaRoots` and `sessionContext`.

See `docs/config.md`.

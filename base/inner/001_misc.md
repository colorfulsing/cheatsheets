# Miscellaneous Memories (base, project-agnostic, not framework)

## Memory #CSF_001_000:

**Title:** Code quality — no legacy, no unhandled errors, reuse first, dependency hygiene

**Tags:** policy, code_quality, legacy, approval_required, error_handling, reuse, dependencies

```
No legacy: no deprecated code or compatibility wrappers; one clean implementation. Updating legacy to new patterns needs
no approval; DELETING legacy code requires user approval first.

Errors: never silently drop a fallible call's error. Handle via (a) logging (background/cleanup, no caller), (b) returning to a
caller that can act, or (c) controlled crash-and-recover if continuing risks corrupt/ambiguous state. Ignoring an error (e.g.
`let _ =`) requires a comment proving it cannot matter.

Reuse: search cheatsheets (`function_map.md`, `flow/`) and sibling modules/crates before writing helpers/consts/mocks; wrap
off-limits modules instead of copying; merge duplicates. Plans state shared vs duplicate path (duplicate only with reason).

Dependencies: newest stable, never yanked/pre-release, released ≥ ~7 days ago. Check registry before adding/bumping (e.g.
crates.io `/api/v1/crates/<name>`, `cargo update --dry-run`); defer too-fresh releases or unexpected heavy transitive deps;
report and track deferred updates.
```

---

## Memory #CSF_001_003:

**Title:** Commit hygiene — explicit paths, never user files, gated on clean suites

**Tags:** git, commit, commit_messages, pathspec, untracked, push, tests, linter, policy

```
1. Commit only with explicit paths (`git add -- <paths>` && `git commit -- <paths>` or `-o`); never plain `git commit`.
2. Never stage, commit, move, or delete user's uncommitted/untracked files; report them as "the user's".
3. Commit/push only when asked; never push unless told; branch first if on the default branch.
4. Before committing, run the FULL default test suite (all targets) and linter over all targets, READ both, commit only when
   both are clean; re-run after any edit. Gate inside command (`if [ failures = 0 ] && [ warnings = 0 ]; then git commit …; fi`)
   or commit after reading.
5. Never `git add -f` intentionally ignored paths. State what was verified and what was not.
6. Commit messages: short, brief and as compact as possible while retaining all important details.
```

---

## Memory #CSF_001_004:

**Title:** Heavy jobs one at a time, memory-capped; job and script traps

**Tags:** memory, oom, jobs, background, agents, systemd-run, scripts, watchers, bash

```
1. Heavy jobs run ONE AT A TIME across all agents, memory-capped: `systemd-run --user --scope -p MemoryMax=<N>G -p MemorySwapMax=0
   <cmd>`; check `ps` and `free -g` first; brief subagents. Exception: builds/tests/mutations may overlap a deterministic
   quality-only job when memory caps fit comfortably in RAM (skipping the serial lock, still memory-capped). TIMING runs never
   overlap anything.
2. Re-run a killed job only after other jobs finish.
3. Never stop a user-expected analysis; give time estimates; long jobs flush per-step progress + elapsed time and write partial
   results; fix wasted work instead of waiting it out.
4. Never wait with `while pgrep -f "<pattern>"` when the shell command contains `<pattern>` (self-match); chain dependent steps in
   one tracked background command.
5. After suspend/crash/reboot: check survivors (`ps`, logs, `journalctl -k | grep -i oom`) and outputs; re-run only the dead.
6. Long jobs use tracked background mode only (never `&` in foreground). Log exit status (`cmd > log 2>&1; echo "exit $?" >> log`);
   scripts use `set -e` + `trap 'echo FAILED at line $LINENO' ERR`. Traps: `! cmd | grep bad` never trips `set -e` (use `if cmd |
   grep bad; then exit 1; fi`); `env VAR=$x` with empty `$x` sets `VAR=""` (use `env ${x:+VAR=$x}`); `set -- …` inside a loop
   clobbers loop args; append `|| true` to filter `grep` pipelines under `ERR` trap; use absolute paths in chained `cd`s; verify
   binary timestamps and script existence before launch.
7. Never modify files a running job uses (copy scripts to new names, build into a separate target dir, edit in a worktree). Never
   read a child's pipe only after exit (64 KiB deadlock — use a file or drain); put a `timeout` on each step of long chains.
8. Jobs > 20 min: watch results as they land and stop/fix/restart on first anomaly. Watchers must exit with the job
   (`tail -F log | awk '/pattern/{print; fflush()} /^exit /{exit}'`), stop on early kill, clear log before re-run, kill by PID
   (never `pkill -f`), and emit only actionable lines. Monitor watchers expire after 30 min — re-arm for long chains.
```

---

## Memory #CSF_001_005:

**Title:** Artifact, build-output, and temporary-file hygiene

**Tags:** disk_space, target_dir, cargo, tmp, tmpfs, artifacts, results

```
1. Keep heavy artifacts (large datasets, models, caches, worktrees, build output) in the dedicated external workspace (the
   `MCSK_heavy_dev` local key; if local keys are not set up yet, ask the user), never inside the repo or on a small system disk.
2. Give each project/workspace its own build target dir (shared dirs overwrite same-named binaries). For Cargo external targets,
   use machine-local `.cargo/config.toml` excluded via `.git/info/exclude` (never committed) or `CARGO_TARGET_DIR`; run `cargo`
   inside the project dir (not `--manifest-path` from root). Check free space around builds; never delete a target dir in use.
3. Write sizeable temporaries on DISK next to output (deleted on completion) or in a caller-named dir — never `/tmp` or
   `std::env::temp_dir()` (`/tmp` may be tmpfs in RAM).
4. Save research reports and experiment/benchmark outputs verbatim in durable repo/results storage with a short header (scope, raw
   data/scripts, outcome) — never only in `/tmp`, scratchpad, or tool output.
```

---

## Memory #CSF_001_007:

**Title:** Work process — deferred tracker, research first, never half applied, no dead ends, turn-end alert

**Tags:** deferred, tracker, research, completeness, negative_results, notifications, discussion

```
Deferred work: log anything deferred (feature, dropped scope, follow-up, POC, measurement) AT ONCE in the active design/ticket
deferred tracker (or AIP if no ticket system is active: item, why, where/when, status) and backlog if POC needed; close rows
when done.

Research first: before designing/building a task, read its research reports, design/analysis docs, and tracker rows IN FULL, pair
with lessons from our own implementations, state both in the plan and which design is chosen, and track untaken alternatives.
Brief subagents likewise.

Never half applied: apply an improvement to EVERY applicable path (e.g. sync/async, batch/streaming), proven and measured, before
switching tasks or running SCTX/compact.

No dead ends: record failed/slower attempts as MEASURED OUTCOMES (numbers + conditions), never as "X does not work"; revisit
what design would make them work when relevant again.

Turn-end alert: when ending a turn WAITING for the user, send a one-line (< 200 char) push notification after the closing message
(never a question; fallback dialog uses only neutral "Read it"/"Later", never decision menus or "(Recommended)"). Put full
findings/options/recommendation in the message; during an open discussion push no recommendation and ask for no choice. Skip for
turns that only acknowledge background progress; send for a long job's final result that needs a decision.
```

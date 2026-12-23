# Cheatsheets & Framework Memories

## Memory #CSF_000_000:

**Title:** AI Playground (AIP) — context reference system and git-diff auto-update

**Tags:** aip, context, reference, session, ticket, workflow, git_diff

```
MANDATORY for all tasks: (1) analyze code/docs and log AIP entries as you go (what is relevant, not how it works); (2) load
context from entry line ranges; (3) execute with zero assumptions.

Path: `~/.cache/ai_playground/` with empty sentinel `ai_playground.txt` and `<CORPUS>/` (encode `_`→`__`, then `/`→`_l_`).
Files: `<TICKET_ID>.md` per ticket when a ticket system is active (normalized per active ticket feature, e.g. `ED0042.md`);
`default.md` when no ticket is selected or no ticket system is installed (global AIP); `<AIP_FILE>_resume.md` (SCTX/LCTX,
overwritten each SCTX).

Entry: `<TYPE><STATUS><PRIORITY>|<SUBJECT>|<PATH>:<LINES>|<YYYY-MM-DD>` — TYPE `D`/`C`; STATUS `O`(verified)/`S`(stale);
PRIORITY `+`(core)/`=`(normal)/`-`(stable); PATH relative to workspace root; LINES `N` or `N-M`, comma-separated.
Keep files minimal: brief headers, one entry per line.

Rules: session start → if a ticket system is active, ask for ticket ID (none → `default.md`), else use `default.md`; create
dirs/sentinel if absent; load AIP before work; update lines on edits, resolve all `S` before use; drop entries whose content
was copied into a repo design/TBD doc; ask user to delete AIP when work is done and tested.

Auto-update: before editing an AIP-tracked file copy it to `<CORPUS>/<AIP_FILE>/<path /→_>.pre`; after editing run
`git diff --no-index <pre> <file>` and shift touched entry ranges (entries stay `O`). Delete only `.pre` copies on completion;
keep any `<AIP_FILE>/work/` tree until CAIP. Log git-ignored files/scripts used or edited in AIP (git cannot track them).
Optional work tree: `<CORPUS>/<AIP_FILE>/work/<item>/<sub-item>/` holds per-item notes (`README.md`, `experiments.md`,
`design.md`, `unit.md`, `integration.md`, `audit.md`), linked from main AIP, summarized into repo analysis docs when done.
```

---

## Memory #CSF_000_001:

**Title:** Cheatsheets — flow docs, `function_map.md`, mermaid, no change annotations

**Tags:** cheatsheets, flow_path, function_map, regeneration, mermaid, annotations

```
Policy (no-legacy: CSF_001_000): `<FLOW_PATH>/` (default `default/`) is canonical — regenerate after every major milestone/story;
update `flow/`, `function_map.md`, `db.md` after any function/struct/method change; read `function_map.md` and `flow/` before
editing code. Editing: no unique match → ask user for a marker comment; use `_sync`/`_async` suffixes for unique names.

Flow docs (`docs/cheatsheets/<FLOW_PATH>/`) — verify everything against code, never assume. Each Flow Path (execution flow from
entry points: `default/`, `api/`, `cli/`) holds: `function_map.md` (real call graph from entry points — canonical), `overview.md`
(authored, not regenerated), `db.md` (schemas from migrations, cross-checked with SQL), `flow/` (diagrams).
Header: `# Title`, `> **Last Updated**`, `> **Entry Points**`, `> **Regenerate Prompt**: "Reference CSF_000_001. …"`,
`> **Verification Prompt**`, brief description, `---` (`function_map.md` may add `> **Purpose**`).
Tracing: follow ONLY real calls; across FFI/APIs/sockets infer only target project, then trace real calls.
Regenerating: keep header (update date), rebuild body from `function_map.md` + code, keep valid sections in order, drop dead
ones, append new ones; cite `function_map.md` by section name (`§ 1. STARTUP (PidLock::acquire)`), NEVER line numbers; cite
design docs by relative path. Order: code → `function_map.md` → `flow/` → dates → AIP.

Large maps (index + areas): a map that would exceed ~2,000 lines is split — `function_map.md` becomes an index
(header, crate/component graph if any, one line per section with its number, title, file and content; the first short
sections may stay), and the sections go to `function_maps/<area>.md`, one file per code area, each under ~2,000 lines.
Section numbers stay unique in the whole Flow Path and never restart per part (a "§ 14" reference stays valid);
every part file has the standard header; flow files and other cheatsheets cite a section by number and function name,
never by its part file (the index says where it is); an update edits the part file plus the index line when a section is
added, renamed or moved.

Mermaid: quote any node containing parentheses and keep `()`: `["Item::open(base, id)"]`.
Guide: `./docs/memories/details/CSF_000_001/mermaid_syntax.md` (read when writing diagrams).

No change annotations: cheatsheets describe current behavior only — no ticket/decision/milestone refs in body (one short sentence
allowed on `Last Updated` line). Stable structural refs (`§9d`, `see architecture.md`) are fine.
```

---

## Memory #CSF_000_004:

**Title:** Core acronyms

**Tags:** acronyms, pwac, caip, sctx, lctx, approval

```
PWAC  Please Wait for my Approval and Clarifications — stop until explicit approval (AIP ops never need approval).
CAIP  Clear AIP — delete task's AIP file(s) and pre-edit dir (including `work/`) when done.
SCTX  Save ConTeXt / LCTX Load ConTeXt — CSF_000_011.
```

---

## Memory #CSF_000_011:

**Title:** SCTX / LCTX across compactions and compaction hooks

**Tags:** aip, compaction, context, resume, sctx, lctx, hooks, transcript

```
SCTX overwrites `<AIP_FILE>_resume.md` (linked from main AIP) with full continuation state: ticket, branch, commit state, active
rules/approvals, task + exact next action, open decisions, undocumented findings, jobs, scratch paths, baseline, read list
(`path:lines`). Before writing, make state durable:
1. Move anything worth keeping from `/tmp`, scratchpad, or tool output to its durable home; cite those paths.
2. Commit finished work (explicit paths); list uncommitted files and why; never sweep user files.
3. Per job/subagent/server: record what, output, exact resume/re-run command or ignore; stop what must not survive; nothing
   waits on an impossible condition.
4. Update stale docs, cheatsheets, and tracker entries.
5. Save process lessons as memories, not only in the resume.
6. Record pending question verbatim (+ recommended answer, omitted while a discussion is open), owed measurements/conditions,
   artifacts/checksums/baselines, non-default tool paths, caveats.
7. Every user idea/design/decision since last SCTX must exist in full in a repo doc.
8. Remove finished temp worktrees/build dirs; list kept ones and why.
9. Feature/project SCTX/LCTX additions live in their own memory files; all apply together.
10. Write closing hand-off message VERBATIM into resume, then send it (no recommendation during open discussion, CSF_001_007).
11. Write agreed task-order changes to `052_plan.md`'s first memory before resume; resume `NEXT` repeats it verbatim.
12. "Learned this session": index of (a) traps causing/risking wrong results or lost time, (b) hunches + how to check — each also
    stored in its durable home; record negative results as measured outcomes (CSF_001_007).

LCTX: IKC check → main AIP → resume → read list; verify `git status`, cited paths, and jobs; compare `NEXT` vs `052_plan.md`
(if present; plan wins, report mismatch); re-verify hand-off message against reloaded state (what changed + revised
recommendation, none while a discussion is open); report task, order, open decisions, traps + hunches, next action; then PWAC.

Compaction hooks: `~/.claude/hooks/context_watch.py` (user-level) warns once per level (70/80% normal, 85% high, 90/95% critical),
instructs read-only `MEMORIES.md` reload + LCTX post-compact, and archives transcripts/summaries to `archive_dir` in
`~/.claude/hooks/context_watch.conf` (the `MCSK_transcript_archive` key; provider-agnostic layout
`{MCSK_transcript_archive}/{SESSION}/`). On warning: finish current step completely (CSF_001_007), SCTX, ask user for `/compact`.
Guide: `./docs/memories/details/CSF_000_011/compaction_hooks.md` (read only to set up/change/debug hooks).
```

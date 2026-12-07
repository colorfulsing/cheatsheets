# Local Ticket System Memories (features/350_local_tickets, band 350–399)

## Memory #CSF_350_000:

**Title:** Local git-backed JSONL ticket registry — fixed-width fields and lifecycle

**Tags:** tickets, local_tickets, jsonl, in_place_update, backlog, workflow, aip, git

```
Private git-backed ticket tracking with zero external tracker API deps (remote Git uses SSH push/pull only).

Registry: `docs/tickets/index.jsonl` — one compact JSON object/line, ordered by ID, `\n`-terminated:
  {"id":"<PREFIX><NNNN>","status":"<4CH>","prio":"<2CH>","updated":"YYYY-MM-DD","area":"<str>","title":"<str>","depends":["..."],"artifacts":["..."]}

Fixed-width ASCII fields (NEVER change byte width — enables in-place byte-span updates without shifting later lines):
- `id`: `<PREFIX><NNNN>` — fixed `<PREFIX>` declared in `900_project.md`, NO hyphen, 4-digit zero-padded (max `9999`, e.g.
  `ED0001`; normalize hyphenated input like `ED-1` → `ED0001`), never reused/renumbered; matches AIP `<TICKET_ID>.md` (CSF_000_000).
- `status` (4B): `"PLAN"` | `"PROG"` | `"BLCK"` | `"DONE"` | `"CNCL"` (keep cancelled lines, never delete).
- `prio` (2B): `"P0"` | `"P1"` | `"P2"` | `"P3"`.
- `updated` (10B): `"YYYY-MM-DD"`.
Update `status`/`prio`/`updated` in place; rewrite line/file only for structural edits (`title`, `depends`, `artifacts`); append
new tickets at EOF.

Rules:
1. Never implement an unregistered ticket: confirm/append in `docs/tickets/index.jsonl` first, set `"PROG"`, open/load AIP
   (CSF_000_000).
2. Sync `index.jsonl` in the same commit on every ticket create, start, block, split, or completion.
3. Set `"DONE"` only after all stories, checks, cheatsheets, and docs for the ticket are complete and verified.
```

---

## Memory #CSF_350_001:

**Title:** Ticket directory layout — drafts, analysis, TBD design, and epic/story artifacts

**Tags:** tickets, draft, analysis, tbd, epic, story, artifacts, naming, changelog

```
All ticket docs live under `docs/tickets/` (sunsets `docs/tbd/`, `docs/sprint-artifacts/`, `docs/analysis/`; legacy paths stay
in older repos):
- `docs/tickets/draft/<YYYYMMDD>_<title>.md` — unticketed brainstorms/analysis; move to `details/<TICKET_ID>/analysis/` once
  ticketed.
- `docs/tickets/details/<TICKET_ID>/analysis/<YYYYMMDD>_<title>.md` — research, analysis, and audit reports.
- `docs/tickets/details/<TICKET_ID>/tbd/design.md` (or `<title>.md` if multiple) — feature design/TBD (every EPIC has a TBD).
  Header ends with Changelog after `Status`, `Created`, `Last Updated`, `Epic` (if multi-story):
    > **Changelog**:
    > - YYYY-MM-DD — <TICKET_ID>: brief description      (empty until updated by another ticket)
- `docs/tickets/details/<TICKET_ID>/artifacts/` (unprefixed filenames):
  - Multi-story: `epic.md` + `01_story.md` (or `01_story_<title>.md`).
  - Single-story: `story.md`.

Granularity: one cohesive vertical-slice milestone/epic/feature per ticket; if a ticket outgrows one milestone, append
sequential ticket(s) in `index.jsonl` with `depends` referencing the parent.
```

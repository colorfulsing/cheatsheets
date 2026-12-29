# External Ticket System Memories (features/400_external_tickets, band 400–449)

## Memory #CSF_400_000:

**Title:** External issue-tracker integration — declaration, ID mapping, local working docs, lifecycle

**Tags:** tickets, external_tickets, jira, github, gitlab, linear, workflow, tbd, analysis, aip

```
For projects using an external tracker (Jira, GitHub Issues, GitLab Issues, Linear):
1. Declaration: `900_project.md` declares tracker type, project acronym (`ED`, `GH`, `GL`), CLI/MCP workflow, and whether
   `docs/tickets/` is git-ignored (default here) or committed; if undeclared, ask the user before creating ticketed docs/AIP.
2. External first: track epics, stories/subtasks, and status in the external tracker — no local `artifacts/` dir (ticket and
   subtask descriptions are the stories).
3. ID mapping: normalize external numbers to `<ACRONYM><NNNN>` (no hyphen, 4-digit zero-padded, e.g. Jira `ED-42` or GitHub
   `#42` → `ED0042` / `GH0042`) for AIP (`CSF_000_000`) and local working docs.
4. Local working docs: add `docs/tickets/` to repo `.gitignore` by default; keep `docs/tickets/details/<TICKET_ID>/{tbd,analysis}/`
   (`design.md`, `<YYYYMMDD>_<title>.md`) and `docs/tickets/draft/` locally (tracked in AIP per `CSF_000_000`); attach/upload
   finalized `tbd` and `analysis` files to the external ticket on completion (clean local copies on `CAIP`, unless
   `900_project.md` opts into committing them).
5. Never invent IDs: verify or ask user for the ticket ID before creating ticketed docs/AIP; use `default.md` (`CSF_000_000`)
   and `docs/tickets/draft/` when no ticket exists yet.
6. Lifecycle sync & secrets: update external status/links via configured CLI/MCP when available & permitted (else report
   required transitions); never store tracker API tokens or credentials in repo files, memories, or AIP resumes.
```

---

## Memory #CSF_400_001:

**Title:** tiny_ticket_cli — install, config, commands, capabilities

**Tags:** tickets, tiny_ticket_cli, ttc, jira, github, gitlab, install, config, scopes

```
Preferred external-tracker CLI: `tiny_ticket_cli` (`ttc`) at `<cheatsheets>/tools/tiny_ticket_cli`.
Install: `cargo install --path <cheatsheets>/tools/tiny_ticket_cli`.
Global tokens: `~/.local/share/cheatsheets/tiny_ticket_cli/config.json` (mode 0600; env overrides
`TINY_TICKET_CLI_*`); never in repo/AIP. Project config: `.tiny_ticket_cli.json` at repo root
(`system`, `prefix`, project key/repo/path, Jira issue types).
Jira scoped API tokens: `base_url = https://api.atlassian.com/ex/jira/<cloudId>` +
`browse_base_url = https://<site>.atlassian.net`; classic tokens use the site URL for both.
Commands: `ttc check|capabilities|list|create|subtask|attach|comment|promote|edit|transition|id`; global
`--json`, `--dry-run`, `--project-root PATH`; `ttc config init/check`, `ttc project init`.
`ttc edit <ID> --description-file <md>` updates the description (Jira: markdown -> ADF, so headings,
grouped bullet/ordered lists, `code`, **bold**, *italic*, [links](url) render; tables/nested lists
stay plain; GitHub/GitLab: plain description text). `ttc transition <ID> --list` shows transitions;
`ttc transition <ID> --to "<status>"` applies one: Jira matches transition name or destination status
(case-insensitive); GitHub/GitLab support open/closed state transitions (`open`/`closed`, aliases
`opened`/`reopen`/`close` accepted).
Capabilities (`ttc capabilities` reports create/list/attach/comment/promote_to_epic/create_subticket/
update_description/transition): Jira create/list/attach/comment/subtask native, promote conditional,
update_description/transition native; GitHub attach unsupported, promote/subtask emulated,
update_description/transition native (open/closed); GitLab attach/subtask emulated, promote plan-gated,
update_description/transition native (open/closed).
Jira scoped-API-token scopes needed: `read:jira-work`, `write:jira-work`, `read:jira-user` (classic
tokens instead need project permissions Browse Projects / Create Issues / Edit Issues / Transition
Issues / Add Comments / Create Attachments). GitHub tokens need issue read/write access; GitLab tokens
need `api` scope. Never invent IDs; use the created key.
Full guide: `./docs/memories/details/CSF_400_001/tiny_ticket_cli.md` (read only when installing, configuring,
or troubleshooting `ttc`).
```

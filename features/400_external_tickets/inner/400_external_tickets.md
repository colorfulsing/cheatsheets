# External Ticket System Memories (features/400_external_tickets, band 400–449)

## Memory #CSF_400_000:

**Title:** External issue-tracker integration — declaration, ID mapping, local working docs, lifecycle

**Tags:** tickets, external_tickets, jira, github, gitlab, linear, workflow, tbd, analysis, aip

```
For projects using an external tracker (Jira, GitHub Issues, GitLab Issues, Linear):
1. Declaration: `900_project.md` declares tracker type, project acronym (`ED`, `GH`, `GL`), CLI/MCP workflow, and whether
   `docs/tickets/` is git-ignored (default here) or committed.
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

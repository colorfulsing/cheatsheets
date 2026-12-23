# tiny_ticket_cli (`ttc`)

A small, deliberately limited ticket CLI for external trackers. It covers only the operations
needed to run a ticket-driven workflow:

- create a ticket
- list tickets
- upload attachments to a specific ticket
- create a sub-ticket when the backend supports it (or emulate it)
- promote an existing ticket to an EPIC when the backend supports it (or emulate it)
- add a comment
- update a description (Jira markdown -> ADF) and list/apply workflow transitions (Jira)
- verify credentials and show backend capabilities

It is a **thin REST client**, not an SDK. It has no delete or arbitrary value-edit command;
`edit` (description) and `transition` (workflow status) are supported on Jira and return
unsupported on GitHub/GitLab.

## Install

```sh
cargo install --path tools/tiny_ticket_cli
# binary: ttc
```

The tool uses `reqwest` with rustls, so it does not need OpenSSL development headers.

## Global token configuration

Default path (Linux/XDG):

```text
~/.local/share/cheatsheets/tiny_ticket_cli/config.json
```

Create the template:

```sh
ttc config init
chmod 600 ~/.local/share/cheatsheets/tiny_ticket_cli/config.json
```

Edit the file and fill in only the systems you use:

```json
{
  "jira": {
    "base_url": "https://your-site.atlassian.net",
    "email": "you@example.com",
    "api_token": "PASTE_JIRA_API_TOKEN_HERE",
    "auth": "basic",
    "api_version": 3
  },
  "github": {
    "api_url": "https://api.github.com",
    "token": "PASTE_GITHUB_TOKEN_HERE"
  },
  "gitlab": {
    "base_url": "https://gitlab.com",
    "token": "PASTE_GITLAB_TOKEN_HERE"
  }
}
```

- `jira.auth`: `basic` (Cloud email + API token) or `bearer` (a personal access token).
- `jira.api_version`: `3` (default, ADF descriptions) or `2` (plain-string descriptions).

### Scoped API tokens

If you create an API token **with scopes**, Jira requires the Atlassian API gateway rather than the
site URL:

```json
{
  "jira": {
    "base_url": "https://api.atlassian.com/ex/jira/<cloudId>",
    "browse_base_url": "https://your-site.atlassian.net",
    "email": "you@example.com",
    "api_token": "<scoped-api-token>",
    "auth": "basic",
    "api_version": 3
  }
}
```

Get `<cloudId>` from `https://your-site.atlassian.net/_edge/tenant_info`. `browse_base_url` is only
used to build browser links; it can be omitted. Classic API tokens (no scopes) use
`https://your-site.atlassian.net` as `base_url`.
- Environment overrides exist for CI: `TINY_TICKET_CLI_JIRA_BASE_URL`,
  `TINY_TICKET_CLI_JIRA_EMAIL`, `TINY_TICKET_CLI_JIRA_API_TOKEN`,
  `TINY_TICKET_CLI_GITHUB_API_URL`, `TINY_TICKET_CLI_GITHUB_TOKEN`,
  `TINY_TICKET_CLI_GITLAB_BASE_URL`, `TINY_TICKET_CLI_GITLAB_TOKEN`.

`ttc config check` prints paths and whether values are set; it never prints token values.

## Project configuration

The tool searches from the current directory upward for `.tiny_ticket_cli.json`.

```sh
ttc project init --system jira --prefix ED
```

Jira example:

```json
{
  "system": "jira",
  "prefix": "ED",
  "project": "ED",
  "issue_types": {
    "default": "Task",
    "story": "Story",
    "bug": "Bug",
    "epic": "Epic",
    "subtask": "Sub-task"
  }
}
```

GitHub example:

```json
{
  "system": "github",
  "prefix": "ED",
  "owner": "my_user",
  "repo": "my_repository",
  "epic_label": "epic"
}
```

GitLab example:

```json
{
  "system": "gitlab",
  "prefix": "ED",
  "project": "group/project"
}
```

- `prefix` is the local ID namespace (`ED`, `ED`, ...). It must match the Jira project key.
- `project` is the backend's project key (Jira), `owner/repo` (GitHub), or project ID/path
  (GitLab).
- For GitLab `subtask`, use a numeric project ID so the linked-issue call can use
  `target_project_id`.

## Commands

```text
ttc capabilities
ttc check
ttc config init
ttc config check
ttc project init --system jira --prefix ED [--force]

ttc list [--status STATUS] [--limit N] [--query JQL]
ttc create --title TITLE [--kind task|story|bug|epic] [--description TEXT]
          [--description-file FILE] [--parent ID] [--label L]... [--priority P]
ttc subtask --parent ID --title TITLE [--description TEXT] [--description-file FILE]
ttc attach ID FILE...
ttc comment ID [--body TEXT] [--body-file FILE]   # stdin if neither
ttc promote ID [--to epic]
ttc edit ID [--description TEXT] [--description-file FILE]
ttc transition ID --list
ttc transition ID --to STATUS
ttc id RAW_ID
```

Global flags: `--json`, `--dry-run`, `--project-root PATH`.

Examples:

```sh
ttc check
ttc list --limit 10
ttc create --kind story --title "Add retry endpoint" --description-file design.md
ttc subtask --parent ED-27 --title "Retry endpoint tests" --description-file tests.md
ttc attach ED-27 ./report.md
ttc comment ED-27 --body-file review.md
ttc promote ED-27
ttc edit ED-27 --description-file design.md      # markdown -> ADF
ttc transition ED-27 --list                      # available transitions
ttc transition ED-27 --to 'In Progress'
ttc id ED-42          # -> ED0042 / ED-42 / 42
```

## Capability matrix

| Operation | Jira | GitHub | GitLab |
|---|---|---|---|
| create | native | native | native |
| list | native | native | native |
| attach | native | **unsupported** (no issue-attachment REST endpoint) | emulated (project upload + note) |
| comment | native | native | native |
| promote to EPIC | conditional (issue type scheme/workflow may refuse) | emulated (`epic` label) | plan-gated (group-level Epics, paid plan) |
| create sub-ticket | native (`parent` + `Sub-task`) | emulated (task-list line in parent body) | emulated (linked issue + note) |
| edit description (`update_description`) | native (markdown -> ADF) | **unsupported** | **unsupported** |
| transition | native (`--list` / `--to`) | **unsupported** | **unsupported** |

`ttc capabilities` reports the actual values for the active backend (including
`update_description` and `transition`). Unsupported operations exit with code `3`.

### Description formatting (Jira v3)

- Markdown -> ADF conversion supports headings (levels 1-3), grouped bullet/ordered lists, fenced
  code blocks, paragraphs, and inline `code`, **bold**, *italic* / _italic_, and `[links](url)`.
  Tables and nested lists are not converted (tables stay plain text; nested lists flatten to
  same-level bullets).
- Use `"api_version": 2` for plain-string/wiki-markup descriptions, or keep descriptions simple.

## ID normalization

The canonical local ID is `<PREFIX><NNNN>`: `ED-42`, `ED0042`, `#42`, and `42` all become
`ED0042`, while the backend receives its native key (`ED-42`, `42`, `42`). IDs above `9999`
are rejected because the local format is fixed-width.

## Security

- The global config holds secrets; `ttc config init` creates it with mode `0600` and the tool
  warns if it is group/world-readable.
- Tokens are never printed; HTTP error bodies are truncated and the token is redacted if it
  appears.
- Use a dedicated Jira service account with only Browse Projects, Create Issues, Create
  Attachments, Add Comments, Edit Issues (for `edit` and `promote`), and Transition Issues (for
  `transition`).
- The tool has no delete or arbitrary value-edit command by design; `edit` (description) and
  `transition` (workflow status) are supported on Jira and return unsupported on GitHub/GitLab.

## Tests

```sh
cargo test
cargo clippy --all-targets -- -D warnings
```

The test suite covers ID normalization, config parsing, the Jira ADF converter, path encoding,
transition argument validation, and the mock backend. It does not call live services.

# tiny_ticket_cli (`ttc`)

A small, deliberately limited ticket CLI for external trackers. It is a **thin REST client**, not
an SDK: it covers ticket-driven workflow operations without delete or arbitrary field-edit
commands.

## Supported ticket systems

`ttc` supports three external ticket systems (plus an internal mock backend used by the test
suite):

| System | Backend/config values | Notes |
|---|---|---|
| **Jira** (Cloud, Server/DC) | `system: "jira"`, `project` (project key), `issue_types` | Most complete backend: native create/list/subtask/attach/comment/promote/edit/transition. |
| **GitHub Issues** | `system: "github"`, `owner`, `repo`, `epic_label` | Attach unsupported; promote and subtasks emulated; edit description native; transition native for `open`/`closed` state only. Pull requests are excluded from `list`. |
| **GitLab Issues** | `system: "gitlab"`, `project` (path or numeric ID) | Attach/subtasks emulated; promote plan-gated/unsupported; edit description native; transition native for `open`/`closed` state only. Numeric project ID is required for linked subtasks. |
| Mock (internal) | test-only backend | Used by `cargo test`; never calls a live service. |

The external-ticket memory pack also documents tracker integrations in general, including Linear;
`ttc` itself implements **Jira, GitHub Issues, and GitLab Issues** backends.

## Capabilities

| Operation | Jira | GitHub | GitLab |
|---|---|---|---|
| check credentials | native (`/rest/api/3/myself`) | native (`/user`) | native (`/api/v4/user`) |
| list tickets | native (JQL/default project query) | native (excludes PRs) | native |
| create ticket | native | native | native |
| create sub-ticket | native (`parent` + `Sub-task`) | emulated (task-list line in parent body) | emulated (linked issue + note) |
| attach files | native | **unsupported** (no issue-attachment REST endpoint) | emulated (project upload + comment/note) |
| comment | native | native | native |
| promote to EPIC | conditional (issue type scheme/workflow may refuse) | emulated (`epic` label) | plan-gated (group-level Epics, paid plan; command unsupported) |
| edit description (`update_description`) | native (markdown -> ADF) | native (plain text) | native (plain text) |
| transition | native (workflow `--list` / `--to`) | native (`open`/`closed` state) | native (`open`/`closed` state) |
| delete / arbitrary value edit | not provided | not provided | not provided |

`ttc capabilities` reports the actual capability values for the active backend (fields: `create`,
`list`, `attach`, `comment`, `promote_to_epic`, `create_subticket`, `update_description`,
`transition`). Unsupported operations exit with code `3`.

## Install

```sh
cargo install --path tools/tiny_ticket_cli
# binary: ttc
```

The crate uses `reqwest` with rustls; OpenSSL development headers are not required.

## Global token configuration

Default path (Linux/XDG):

```text
~/.local/share/cheatsheets/tiny_ticket_cli/config.json
```

If `XDG_DATA_HOME` is set, the path is
`$XDG_DATA_HOME/cheatsheets/tiny_ticket_cli/config.json`.

Create the template and lock it down:

```sh
ttc config init
chmod 600 ~/.local/share/cheatsheets/tiny_ticket_cli/config.json
```

`ttc config init` refuses to overwrite an existing config file. `ttc config check` prints paths and
whether values are set without printing token values. Only the active system's section is required.

### Global configuration keys and environment overrides

| System | Config keys | Required | Environment overrides |
|---|---|---|---|
| Jira | `base_url` (`required`), `browse_base_url` (optional, defaults to `base_url`), `email`, `api_token`, `auth` (`basic` default / `bearer`), `api_version` (`3` default / `2`) | `base_url`, `api_token`; `email` required for `basic` | `TINY_TICKET_CLI_JIRA_BASE_URL`, `TINY_TICKET_CLI_JIRA_EMAIL`, `TINY_TICKET_CLI_JIRA_API_TOKEN` |
| GitHub | `api_url` (default `https://api.github.com`), `token` | `token` | `TINY_TICKET_CLI_GITHUB_API_URL`, `TINY_TICKET_CLI_GITHUB_TOKEN` |
| GitLab | `base_url` (default `https://gitlab.com`), `token` | `token` | `TINY_TICKET_CLI_GITLAB_BASE_URL`, `TINY_TICKET_CLI_GITLAB_TOKEN` |

Example (fill only the systems you use):

```json
{
  "jira": {
    "base_url": "https://your-site.atlassian.net",
    "browse_base_url": "https://your-site.atlassian.net",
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

### Credentials and permissions by system

#### Jira

- `auth: "basic"`: Jira Cloud email + API token.
- `auth: "bearer"`: personal access token for Jira Server/Data Center.
- `api_version: 3` (default) renders descriptions/comments as ADF; `2` sends plain strings.
- Scoped API tokens must use the Atlassian API gateway:
  - `base_url`: `https://api.atlassian.com/ex/jira/<cloudId>`
  - `browse_base_url`: `https://<site>.atlassian.net` (used for browser links)
  - `<cloudId>` can be obtained from `https://your-site.atlassian.net/_edge/tenant_info`.
- Classic API tokens (no scopes) use the site URL for both `base_url` and `browse_base_url`.

Scoped API token scopes required:

| Command(s) | Jira scope |
|---|---|
| `check` | `read:jira-user` |
| `list` | `read:jira-work` |
| `create`, `subtask`, `promote`, `comment`, `attach`, `edit`, `transition` | `write:jira-work` |

Classic API token project permissions required: **Browse Projects** (read/list), **Create Issues**
(create/subtask), **Edit Issues** (`edit` description and `promote`), **Transition Issues**
(`transition`), **Add Comments** (`comment`), and **Create Attachments** (`attach`). Issue-type
schemes and workflows may still restrict subtask creation or epic promotion.

If the tenant offers granular scopes, use only the required subset rather than broad
`write:jira-work` (which also permits deleting issues): issue read/write (`read:issue:jira`,
`write:issue:jira`), attachment read/write (`read:attachment:jira`, `write:attachment:jira`), comment
read/write (`read:comment:jira`, `write:comment:jira`, plus comment-property scopes if needed),
project/user read (`read:project:jira`, `read:project-role:jira`, `read:user:jira`, `read:group:jira`,
`read:avatar:jira`, `read:application-role:jira`), and search/details
(`read:issue-details:jira`, `read:issue-meta:jira`, `read:field-configuration:jira`,
`read:audit-log:jira`). Do not grant `manage:jira-project`, `manage:jira-configuration`, delete
scopes, or admin scopes.

#### GitHub Issues

- Token is sent as a bearer token to `api_url`.
- Classic PAT: `repo` scope for private repositories or `public_repo` for public repositories.
- Fine-grained PAT: **Issues: read/write** plus **Metadata: read** for the target repository;
  `check` authenticates with `/user` and requires a valid user token.
- `attach` is unsupported (GitHub has no issue-attachment REST endpoint); `promote` uses the
  configured `epic_label`; subtasks edit the parent issue body and create a normal issue; `edit`
  updates the issue body (plain text/Markdown) and `transition` changes state to `open`/`closed`.
  All write operations require issue write access.
- The API version header sent is `X-GitHub-Api-Version: 2022-11-28`.

#### GitLab Issues

- Token is sent in the `PRIVATE-TOKEN` header to `base_url` (`/api/v4/...`).
- Personal, project, or group access token with **`api`** scope for write operations (create issues,
  add comments/notes, upload attachments, create issue links); **`read_api`** for read-only list
  access where accepted, and the token owner must be able to access the project. `/api/v4/user`
  (`check`) requires an authenticated user token (`api` or `read_user`).
- `project` may be a path (`group/project`) or numeric ID; use a **numeric project ID** for
  `subtask` because the linked-issue call sends `target_project_id`.
- `attach` is emulated with a project upload + comment; `subtask` is emulated with a linked issue +
  note; `promote` is group-level Epic/paid-plan gated and returns unsupported; `edit` updates the
  issue description and `transition` changes state to `open`/`closed` via `state_event`.

## Project configuration

The tool searches from the current directory upward for `.tiny_ticket_cli.json`.

```sh
ttc project init --system jira --prefix ED
```

Jira:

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

GitHub:

```json
{
  "system": "github",
  "prefix": "ED",
  "owner": "my_user",
  "repo": "my_repository",
  "epic_label": "epic"
}
```

GitLab:

```json
{
  "system": "gitlab",
  "prefix": "ED",
  "project": "group/project"
}
```

- `system` is `jira`, `github`, or `gitlab`.
- `prefix` is the local ID namespace (`ED`, `ED`, ...); it must match the Jira project key.
- Jira uses `project` as the project key; GitHub uses `owner` + `repo`; GitLab uses `project`
  (numeric ID or path).
- Jira `issue_types` defaults: `Task`, `Story`, `Bug`, `Epic`, `Sub-task`; they must match the Jira
  project's issue-type scheme.
- GitHub `epic_label` defaults to `epic`.
- `ttc project init` writes `.tiny_ticket_cli.json` in the current directory and refuses to
  overwrite unless `--force` is given.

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

Use `ttc --help` and `ttc <command> --help` for exact flags; `ttc capabilities` reports backend
support.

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

### Command behavior

- `--dry-run` prints a summary of the intended operation without calling the backend; it does not
  print the full HTTP request.
- `--json` outputs: `list` = array of `{id,native_key,title,status,kind,url,updated}`; `create` =
  `{id,native_key,url}`; `attach` = array of `{filename,url,note}`; `edit` =
  `{id,updated}`; `id` = `{canonical,jira_key,number,prefix}`; `transition` list = array of strings;
  `transition --to` = `{id,status}`.
- `list` defaults to 20 items; columns are id, kind, status, title.
- Jira `list`: default JQL `project = "<PROJECT>" ORDER BY updated DESC`; `--status` adds
  `AND status = "<STATUS>"`; `--query` replaces the default JQL.
- GitHub `list`: excludes pull requests; state `all`, `open`, or `closed`.
- GitLab `list`: maps `open` to `opened`; state `all`, `opened`, or `closed`; `per_page` capped at
  100.
- `create --parent ID` creates a sub-ticket; `subtask` is an alias. `--priority` is sent only to
  Jira; GitHub and GitLab ignore it.
- `attach` accepts multiple files. GitHub reports unsupported; GitLab uploads and adds a comment/note.
- `comment` reads stdin when neither `--body` nor `--body-file` is given.
- `promote` only accepts `--to epic`; other values are rejected.
- `edit` replaces the description (Jira markdown -> ADF when `api_version = 3`; GitHub/GitLab
  plain description text); input from `--description`, `--description-file`, or stdin.
- `transition --list` prints `transition name -> destination status` on Jira or `open`/`closed` on
  GitHub/GitLab; `--to STATUS` matches the transition name or destination status case-insensitively
  on Jira, and accepts `open`/`closed` (plus `opened`/`reopen`/`close`) on GitHub/GitLab.
- `ttc id RAW_ID` normalizes local IDs (`ED-42`, `ED0042`, `#42`, `42` → `ED0042`).
- Unsupported operations exit with code `3`.

### Description formatting (Jira v3)

- Markdown -> ADF conversion supports headings (levels 1-3), grouped bullet/ordered lists, fenced
  code blocks, paragraphs, and inline `code`, **bold**, *italic* / _italic_, and `[links](url)`.
  Tables and nested lists are not converted (tables stay plain text; nested lists flatten to
  same-level bullets).
- Use `"api_version": 2` for plain-string/wiki-markup descriptions, or keep descriptions simple.

## ID normalization

The canonical local ID is `<PREFIX><NNNN>`: `ED-42`, `ED0042`, `#42`, and `42` all become
`ED0042`, while the backend receives its native key (`ED-42`, `42`, `42`). IDs above `9999` are
rejected because the local format is fixed-width. Never invent an ID: read the created key or ask
the user.

## Security

- The global config holds secrets; `ttc config init` creates it with mode `0600` and the tool warns
  if it is group/world-readable.
- Tokens are never printed; HTTP error bodies are truncated and the token is redacted if it appears.
- No delete or arbitrary value-edit command exists by design; only `edit` (description) and
  `transition` (Jira workflow status; GitHub/GitLab open/closed state) are supported.
- Use a dedicated Jira service account with only the permissions listed above; do not grant admin or
  project-management scopes.

## Development

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt -- --check
```

The test suite covers ID normalization, config parsing, the Jira ADF converter, path encoding,
transition argument validation, and the mock backend. It does not call live services.

References:

- Feature memory: `features/400_external_tickets/inner/400_external_tickets.md` (`CSF_400_001`)
- Detail guide: `features/400_external_tickets/details/CSF_400_001/tiny_ticket_cli.md`
- Jira scopes: `https://developer.atlassian.com/cloud/jira/platform/scopes-for-oauth-2-3LO-and-forge-apps/`
- Jira REST v3: `https://developer.atlassian.com/cloud/jira/platform/rest/v3/`
- Jira API tokens: `https://support.atlassian.com/atlassian-account/docs/manage-api-tokens-for-your-atlassian-account/`

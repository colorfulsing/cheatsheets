# CSF_400_001 — tiny_ticket_cli: install, configuration, and usage

Detail of memory **CSF_400_001** (`docs/memories/inner/400_external_tickets.md`).
Read when installing, configuring, or troubleshooting the external-ticket CLI.

`ttc` is a thin REST client, not an SDK. It has no delete or arbitrary value-edit command; all
supported backends provide `edit` (description) and `transition` (Jira: workflow status transitions;
GitHub/GitLab: open/closed state transitions).

## 1. Install

```sh
cargo install --path <cheatsheets>/tools/tiny_ticket_cli
# binary: ttc
```

Install requires no OpenSSL headers (`reqwest` uses rustls).

## 2. Global token configuration

Default path (Linux/XDG):

```text
~/.local/share/cheatsheets/tiny_ticket_cli/config.json
```

Create the template and lock it down:

```sh
ttc config init
chmod 600 ~/.local/share/cheatsheets/tiny_ticket_cli/config.json
```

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

- `jira.auth`: `basic` (Cloud email + API token) or `bearer` (Jira Server/DC PAT).
- `jira.api_version`: `3` (default; ADF descriptions) or `2` (plain-string descriptions).
- `jira.browse_base_url`: optional; used only for browser links. Defaults to `base_url`.
- Env overrides: `TINY_TICKET_CLI_JIRA_BASE_URL`, `..._JIRA_EMAIL`, `..._JIRA_API_TOKEN`,
  `..._GITHUB_API_URL`, `..._GITHUB_TOKEN`, `..._GITLAB_BASE_URL`, `..._GITLAB_TOKEN`.
- `ttc config check` prints paths and whether values are set; it never prints token values.
- The global config path follows `XDG_DATA_HOME` when set; otherwise it uses
  `~/.local/share/cheatsheets/tiny_ticket_cli/config.json`.
- Only the active system's section is required; a missing section is a configuration error.
- `ttc config init` refuses to overwrite an existing config file.

### Scoped Jira API tokens

A scoped API token must use the Atlassian API gateway, not the site URL:

```json
"base_url": "https://api.atlassian.com/ex/jira/<cloudId>",
"browse_base_url": "https://your-site.atlassian.net"
```

Get `<cloudId>` from:

```sh
curl -s https://your-site.atlassian.net/_edge/tenant_info
```

Classic API tokens (no scopes) use `https://your-site.atlassian.net` for both `base_url` and
`browse_base_url`.

Scoped-token scopes for the commands below: `read:jira-work`, `write:jira-work`,
`read:jira-user`. If the tenant exposes granular scopes, use the union in §8.

| Command | Jira scope |
|---|---|
| `check` | `read:jira-user` |
| `list` | `read:jira-work` |
| `create`, `subtask`, `promote`, `comment`, `attach`, `edit`, `transition` | `write:jira-work` |

## 3. Project configuration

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
- `prefix` is the local ID namespace; for Jira it must match the project key.
- Jira uses `project` as the project key; GitHub uses `owner` + `repo`; GitLab uses `project`
  (numeric ID or path).
- `ttc project init` writes `.tiny_ticket_cli.json` in the current directory and refuses to
  overwrite unless `--force` is given.
- GitLab `subtask` needs a numeric project ID for the linked-issue call.

## 4. Commands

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

Use `ttc --help` and `ttc <command> --help` for exact flags; `ttc capabilities` reports backend support.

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

- `--dry-run` prints a summary of the intended operation; it does not print the full HTTP request.
- `--json` outputs: `list` = array of `{id,native_key,title,status,kind,url,updated}`; `create` =
  `{id,native_key,url}`; `attach` = array of `{filename,url,note}`; `id` =
  `{canonical,jira_key,number,prefix}`.
- `create --parent ID` creates a sub-ticket; `subtask` is an alias.
- `promote` only accepts `--to epic`; other values are rejected.
- `edit` replaces the description (Jira renders markdown to ADF when `api_version = 3`; GitHub and
  GitLab accept plain description text); input from `--description`, `--description-file`, or stdin.
- `transition --list` prints `transition name -> destination status` on Jira or `open`/`closed` on
  GitHub/GitLab; `--to STATUS` matches the transition name or destination status (case-insensitive)
  on Jira and accepts `open`/`closed` (plus `opened`/`reopen`/`close`) on GitHub/GitLab.
- `comment` reads stdin when neither `--body` nor `--body-file` is given.
- `attach` accepts multiple files.
- `list` defaults to 20 items; the table columns are id, kind, status, title.
- `--priority` is sent only for Jira; GitHub and GitLab ignore it.

### List and check behavior

- Jira `list`: default JQL `project = "<PROJECT>" ORDER BY updated DESC`; `--status` adds
  `AND status = "<STATUS>"`; `--query` replaces the default JQL. `check` calls `/rest/api/3/myself`.
- GitHub `list` excludes pull requests; state is `all`, `open`, or `closed`. `check` calls `/user`.
- GitLab `list` maps `open` to `opened`; state is `all`, `opened`, or `closed`; `per_page` is capped
  at 100. `check` calls `/api/v4/user`.

### Description formatting (Jira v3)

- Markdown -> ADF conversion supports headings (levels 1-3), grouped bullet/ordered lists, fenced
  code blocks, paragraphs, and inline `code`, **bold**, *italic* / _italic_, and `[links](url)`.
  Tables and nested lists are not converted (tables stay plain text; nested lists flatten to
  same-level bullets).
- Use `"api_version": 2` for plain-string/wiki-markup descriptions, or keep descriptions simple.

## 5. Capability matrix

| Operation | Jira | GitHub | GitLab |
|---|---|---|---|
| create | native | native | native |
| list | native | native | native |
| attach | native | unsupported (no issue-attachment REST endpoint) | emulated (project upload + note) |
| comment | native | native | native |
| promote to EPIC | conditional (issue type scheme/workflow may refuse) | emulated (`epic` label) | plan-gated (group-level Epics, paid plan) |
| create sub-ticket | native (`parent` + `Sub-task`) | emulated (task-list line in parent body) | emulated (linked issue + note) |
| edit description (`update_description`) | native (markdown -> ADF) | native (plain text) | native (plain text) |
| transition | native (`--list` / `--to`) | native (open/closed state) | native (open/closed state) |

`ttc capabilities` reports the actual values (including `update_description` and `transition`).
Unsupported operations exit with code `3`.

## 6. ID normalization

Canonical local ID: `<PREFIX><NNNN>`: `ED-42`, `ED0042`, `#42`, and `42` all become `ED0042`;
the backend receives its native key (`ED-42`, `42`, `42`). IDs above `9999` are rejected.
Never invent an ID: read the created key or ask the user.

## 7. Security and permissions

- Global config holds secrets; `ttc config init` creates it mode `0600`; the tool warns if it is
  group/world-readable.
- Tokens are never printed; HTTP error bodies are truncated and the token is redacted.
- Use a dedicated Jira service account with only Browse Projects, Create Issues, Create
  Attachments, Add Comments, Edit Issues (for `edit` and `promote`), and Transition Issues (for
  `transition`). GitHub needs issue read/write access; GitLab needs `api` scope (see tool README).
- The tool has no delete or arbitrary value-edit command by design; `edit` (description) and
  `transition` (Jira workflow status; GitHub/GitLab open/closed state) are supported.
- Scoped tokens: `read:jira-work`, `write:jira-work`, `read:jira-user`. Do not grant
  `manage:jira-project`, `manage:jira-configuration`, delete scopes, or admin scopes.

## 8. Granular Jira scopes (if offered)

- Issues: `read:issue:jira`, `write:issue:jira`
- Attachments: `read:attachment:jira`, `write:attachment:jira`
- Comments: `read:comment:jira`, `write:comment:jira`, `read:comment.property:jira`,
  `write:comment.property:jira`
- Projects/users: `read:project:jira`, `read:project-role:jira`, `read:user:jira`,
  `read:group:jira`, `read:avatar:jira`, `read:application-role:jira`
- Search/details: `read:issue-details:jira`, `read:issue-meta:jira`,
  `read:field-configuration:jira`, `read:audit-log:jira`

Granular scopes let you omit the broad `write:jira-work` (which also permits deleting issues).

## 9. Troubleshooting

- **401 "Client must be authenticated" on a `*.atlassian.net` URL** → the token is scoped; set
  `base_url` to `https://api.atlassian.com/ex/jira/<cloudId>` and `browse_base_url` to the site URL.
- **403 on create/attach/comment** → the token has read scopes but not the corresponding write
  scope; add `write:jira-work` (or the granular write scopes).
- **`ttc check` fails but list works** → the token lacks `read:jira-user`; add it or use a token
  with that scope.
- **`ttc list` returns "Unbounded JQL queries are not allowed"** → pass `--query` with a bounded
  JQL, or use the default project-scoped query.
- **Jira create fails on issue type** → verify the `issue_types` names in `.tiny_ticket_cli.json`
  match the Jira project's issue type scheme (case-sensitive).
- **GitHub attach fails** → expected; GitHub has no issue-attachment REST endpoint. Reference a URL
  in a comment instead.
- **GitLab promote fails** → expected; GitLab Epics are group-level and plan-gated.

## 10. References

- Tool README: `<cheatsheets>/tools/tiny_ticket_cli/README.md`
- Jira scopes: `https://developer.atlassian.com/cloud/jira/platform/scopes-for-oauth-2-3LO-and-forge-apps/`
- Jira REST v3: `https://developer.atlassian.com/cloud/jira/platform/rest/v3/`
- API tokens: `https://support.atlassian.com/atlassian-account/docs/manage-api-tokens-for-your-atlassian-account/`

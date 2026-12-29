# Tools

Standalone tools that support the cheatsheets memory packs. They are not copied into a
project's `docs/memories/`; install them separately.

## `tiny_ticket_cli` (`ttc`)

A minimal multi-backend ticket CLI (thin REST client, not an SDK) for external trackers.

- **Supported systems:** Jira (Cloud, Server/DC), GitHub Issues, GitLab Issues, plus an internal
  mock backend used only by the test suite.
- **Capabilities:** `check`, `capabilities`, `list`, `create`, `subtask`, `attach`, `comment`,
  `promote`, `edit` (description), `transition`, `id`, `config init/check`, `project init`.
  - **Jira:** most complete backend—native create/list/subtask/attach/comment/promote/edit/transition.
  - **GitHub Issues:** native create/list/comment/edit/transition (`open`/`closed` only); attach
    unsupported; promote and subtasks emulated.
  - **GitLab Issues:** native create/list/comment/edit/transition (`open`/`closed` only); attach and
    subtasks emulated; promote plan-gated/unsupported.
  - No delete or arbitrary value-edit commands.
- **Global flags:** `--json`, `--dry-run`, `--project-root PATH`.
- **Configuration:** global token config at
  `~/.local/share/cheatsheets/tiny_ticket_cli/config.json` (or
  `$XDG_DATA_HOME/cheatsheets/tiny_ticket_cli/config.json`, mode `0600`, environment overrides
  supported); project config in `.tiny_ticket_cli.json`.
- **Security:** tokens are never printed and are redacted from error output; use dedicated
  credentials with only the required Jira scopes or GitHub/GitLab API scopes.

```sh
cargo install --path tools/tiny_ticket_cli
# binary: ttc
```

Run `ttc --help` / `ttc <command> --help` for exact flags and `ttc capabilities` for backend
support. See [`tiny_ticket_cli/README.md`](tiny_ticket_cli/README.md) for the full capability
matrix, permissions, and configuration details, and
[`features/400_external_tickets/details/CSF_400_001/tiny_ticket_cli.md`](../features/400_external_tickets/details/CSF_400_001/tiny_ticket_cli.md)
for installation, configuration, commands, and troubleshooting.

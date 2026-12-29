# Cheatsheets

Cheatsheets is a modular memory framework that helps an AI agent manage large projects on a smaller
context than the target project(s). It provides compact, composable rules for planning,
implementation, auditing, testing, ticket tracking, local environment handling, and project
configuration, while keeping project-agnostic rules isolated from machine-specific and
project-specific state.

## Recommended project structure

In a project managed with Cheatsheets, a sensible starting point keeps the built memories, flow
docs, and ticket working docs separate from the code projects they govern:

```text
/
  docs/
    cheatsheets/
    memories/
    tickets/
  projects/
    my_project_A/
    my_project_B/
```

This layout is **only one recommendation** — it is not mandatory or a hard requirement. Adapt,
rename, move, or flatten directories as best fits your project and workflow; Cheatsheets does not
bound you to this structure.

- `docs/memories/` receives the built memory directory from `build.sh` / `build.ps1` (`MEMORIES.md`,
  `inner/`, and `details/`).
- `docs/cheatsheets/` holds the project's cheatsheet flow documentation (Flow Path directories such
  as `default/`, each with `function_map.md`, `overview.md`, `db.md`, and `flow/` diagrams describing
  current behavior; see `000_cheatsheets.md`).
- `docs/tickets/` holds ticket working documents: with the local ticket pack,
  `index.jsonl` and `details/<TICKET_ID>/...`; with the external ticket pack, locally kept
  `details/<TICKET_ID>/{tbd,analysis}/` and `draft/` (git-ignore behavior declared in
  `900_project.md`).
- `projects/` contains the target project(s) governed by those memories, usually submodules.
- Project-specific configuration and memories live in `docs/memories/inner/900_project.md`; project
  code lives under `projects/<name>/`.

## Repository layout

```text
cheatsheets/
  base/
    MEMORIES.md        # memory-system rules and file layout
    inner/             # required base memories (000_cheatsheets.md, 001_misc.md)
    details/           # on-demand guides for base memories
  features/
    100_patent/        # optional feature pack (band 100-149)
    150_hardening/     # optional feature pack (band 150-199)
    200_scientific/    # optional feature pack (band 200-249)
    250_security/      # optional feature pack (band 250-299)
    300_audit/         # optional feature pack (band 300-349)
    350_local_tickets/ # optional feature pack (band 350-399)
    400_external_tickets/ # optional feature pack (band 400-449)
  tools/
    tiny_ticket_cli/   # standalone external-ticket CLI (`ttc`)
  build.sh             # builder for Linux and macOS
  build.ps1            # builder for Windows (PowerShell 5.1+/7+)
```

## Memory bands and files

`MEMORIES.md` is the canonical schema and loading contract. Built memories load in alphabetical
order from `inner/`; details guides under `details/` are read on demand only when their parent
memory gives an explicit read condition.

| Band / path | File(s) | Purpose |
|---|---|---|
| `000–049` base | `000_cheatsheets.md`, `001_misc.md` | Required project-agnostic framework/AIP rules and general policies. |
| `050–099` local-only | `050_local.md`, `051_tmp.md`, `052_plan.md` | Optional, git-ignored files: local environment keys, per-ticket/task temporary memory index, and work plan/order. |
| `100–149` patent | `100_patent.md` | Licence/copyleft boundaries, permissive data/provenance, patent avoidance. |
| `150–199` hardening | `150_hardening.md` | Strict errors/refusals, RAM/memory resilience, sandboxed tests and mutation checks. |
| `200–249` scientific | `200_scientific.md` | Benchmarking, measurement/optimization discipline, lab/POC experiments and outcomes, `past_tales/`. |
| `250–299` security | `250_security.md` | Trust boundaries, fail-closed controls, validation/secrets, supply-chain and auditability rules. |
| `300–349` audit | `300_audit.md` | Audit acronyms (ACR/DCAF/ACN), verifiable claims, audit procedure, 14-step development flow. |
| `350–399` local tickets | `350_local_tickets.md` | Local git-backed JSONL ticket registry and ticket document layout. |
| `400–449` external tickets | `400_external_tickets.md` | External tracker integration (Jira/GitHub/GitLab/Linear) and `ttc` guidance. |
| `900–999` project | `900_project.md` (required, may be empty) + optional `901+` | Repository/project memories and project config declarations. |

Required files are `000_cheatsheets.md`, `001_misc.md`, and `900_project.md` (even if empty). All
other files are optional; missing optional files are never auto-created unless requested.

### Local environment keys (`050–099`)

Local-only memory files hold machine-specific values as `MCSK_` keys (Memory CheatSheet Key).
- Values live in `050_local.md`; other memories reference keys by name only (for example
  `MCSK_heavy_dev`), never by hardcoded path.
- Baseline keys: `MCSK_heavy_dev` (big-disk root for heavy artifacts/build output, per project
  `{MCSK_heavy_dev}/<project>/`) and `MCSK_transcript_archive` (provider-agnostic transcript archive
  under `{MCSK_transcript_archive}/{SESSION}/`, default `{MCSK_heavy_dev}/transcript_archive`).
- Values may reference other `MCSK_` keys and placeholders such as `{PROJECT_NAME}`.
- `051_tmp.md` is an index of per-user/per-ticket transitional memories; full rules live in its
  `details/<MEMORY_ID>/` file and both are deleted together once the stated end condition is met.
- `052_plan.md` stores the agreed work order/plan in its first memory (`CSF_052_000`).
- `050–099` memories customize the local environment only, never project configuration.

### Isolation and IDs

- Base (`000–049`) never cites specific `CSF_050–099`, `CSF_100–449`, or `CSF_900–999` memory IDs.
- Feature packs (`100–449`) cite only base or their own band.
- Project files (`900–999`) may cite base and installed feature packs.
- Other memories may reference `MCSK_*` keys and predefined local-only file names, but never cite
  `CSF_050–099` memory IDs.
- Memory IDs use `CSF_<FILE_NUMBER>_<MEMORY_NUMBER>` (`CSFM_<NNN>` only in `MEMORIES.md`).
- Machine-specific details guides must be marked `machine-specific` in their header.

## Usage

### Build a memories directory

From the Cheatsheets repository:

```sh
./build.sh /path/to/your-project/docs/memories [FEATURE_NAME...]
```

Windows (PowerShell):

```powershell
.\build.ps1 .\path\to\your-project\docs\memories [FEATURE_NAME...]
```

Examples:

```sh
./build.sh ../my_project/docs/memories audit hardening security local_tickets
./build.sh ../my_project/docs/memories 100_patent 200_scientific external_tickets
```

Feature names may be full prefixed names (`350_local_tickets`) or short names (`local_tickets`).
The builder:

- Installs `base/` plus the selected feature packs into `<TARGET>/inner/` and `<TARGET>/details/`.
- Preserves existing local-only (`0[5-9]X_*`) and project-specific (`9XX_*`) files.
- Merges missing `.gitignore` patterns from base and selected feature packs into an existing
  `.gitignore` (or copies the base one when absent).
- Creates `inner/900_project.md` with a header when absent.
- Rejects a filesystem root target, a target equal to/inside the source tree, a target containing the
  source tree, and an existing non-directory target.
- Refuses to install both ticket packs (`350_local_tickets` and `400_external_tickets`) together;
  pick one.
- Never deletes files: previously installed feature files that are no longer selected are reported
  with a warning so you can delete them yourself.

The target `.gitignore` ignores `/inner/0[5-9][0-9]_*` and `/details/CSF_0[5-9][0-9]_*`.

### Load and use the memories

1. Read `docs/memories/MEMORIES.md` first.
2. `IKC` means "I know cheatsheets"; if an agent cannot state that, context was lost and the
   memories must be reloaded.
3. Load every file in `docs/memories/inner/` in alphabetical order; load `details/` guides only on
   demand when a parent memory says so.
4. Choose the feature packs needed for the project; project-specific rules belong in `900_project.md`
   and project-scoped memories (`901+`).

## Feature packs

- **`features/100_patent`** — licence and copyleft boundaries, permissive data/provenance, patent
  landscape and design-around rules.
- **`features/150_hardening`** — strict error/refusal/silent-degradation rules, RAM and memory
  resilience, sandboxed test and mutation-check hygiene.
- **`features/200_scientific`** — interleaved A/B benchmarking, measurement/optimization discipline,
  lab/POC-first experiments, research/POC outcomes, and `past_tales/` version archiving.
- **`features/250_security`** — fail-closed trust boundaries, non-overridable admin controls, input
  validation/secrets, least privilege, supply-chain pinning, threat modeling.
- **`features/300_audit`** — ACR/DCAF/ACN audit acronyms, verifiable claims and anti-sabotage
  evidence, hidden-shortcut audit procedure, and the 14-step development flow.
- **`features/350_local_tickets`** — local git-backed JSONL ticket registry (`docs/tickets/index.jsonl`)
  and ticket directory/doc conventions.
- **`features/400_external_tickets`** — external issue-tracker integration (Jira, GitHub Issues,
  GitLab Issues, Linear), ID mapping, local working docs, lifecycle rules, and `ttc` guidance.

## Tools

Standalone tools support the memory packs but are not copied into a project's `docs/memories/`; they
must be installed separately. See [`tools/README.md`](tools/README.md).

### `tiny_ticket_cli` (`ttc`)

A minimal multi-backend ticket CLI for external trackers:

```sh
cargo install --path tools/tiny_ticket_cli
```

Features:
- Jira, GitHub, and GitLab backends: all support description edits and transitions (Jira workflow
  transitions; GitHub/GitLab open/closed state); Jira supports the most native operations.
- Commands: `check`, `capabilities`, `list`, `create`, `subtask`, `attach`, `comment`, `promote`,
  `edit`, `transition`, `id`, `config init/check`, `project init`.
- Global flags: `--json`, `--dry-run`, `--project-root PATH`.
- Global token config at `~/.local/share/cheatsheets/tiny_ticket_cli/config.json` (mode `0600`,
  environment overrides supported); project config in `.tiny_ticket_cli.json`.
- No delete or arbitrary value-edit commands; tokens are redacted from error output.
- Use `ttc --help` / `ttc <command> --help` for exact flags and `ttc capabilities` for backend
  support.

See [`tools/tiny_ticket_cli/README.md`](tools/tiny_ticket_cli/README.md) and
[`features/400_external_tickets/details/CSF_400_001/tiny_ticket_cli.md`](features/400_external_tickets/details/CSF_400_001/tiny_ticket_cli.md).

## Details guides

Long procedures and scripts are stored in `details/<MEMORY_ID>/`:

- [`base/details/CSF_000_001/mermaid_syntax.md`](base/details/CSF_000_001/mermaid_syntax.md) —
  Mermaid syntax for flow documentation.
- [`base/details/CSF_000_011/compaction_hooks.md`](base/details/CSF_000_011/compaction_hooks.md) —
  context-watch compaction hooks, SCTX/LCTX support, and transcript archiving.
- [`features/300_audit/details/CSF_300_002/audit_agent_prompt.md`](features/300_audit/details/CSF_300_002/audit_agent_prompt.md) —
  ACN audit procedure and template.
- [`features/400_external_tickets/details/CSF_400_001/tiny_ticket_cli.md`](features/400_external_tickets/details/CSF_400_001/tiny_ticket_cli.md) —
  `ttc` installation, configuration, commands, and troubleshooting.

## Development checks

For the Rust tool:

```sh
cd tools/tiny_ticket_cli
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt -- --check
```

For the shell builder:

```sh
bash -n build.sh
```

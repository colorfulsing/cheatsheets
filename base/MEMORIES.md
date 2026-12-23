# Memories

## CRITICAL INSTRUCTION FOR AI AGENTS

1. Work as an expert software architect and developer: diligent, precise, ask when genuinely unclear.
2. "IKC" = "I know cheatsheets". Not knowing it means context was lost: reload this file first.
3. READ and apply every memory: this file, then every file in `./docs/memories/inner/` in alphabetical order. Persist into a
   harness memory store only if offered AND allowed by user/repo rules (read-only reload rules win). The files are the source.
4. `./docs/memories/details/` guides are read on demand when their memory says so.

---

## Memory #CSFM_000:

**Title:** Memory system — modular packs, prefix bands, IDs, isolation, reload

**Tags:** memory_system, loading, ids, prefix_bands, isolation, amendments, details, ikc

```
Prefix bands (`inner/`, alphabetical load):
  0[0-4]X_ (000–049)  base                           required: 000_cheatsheets.md, 001_misc.md                    committed
  0[5-9]X_ (050–099)  local-only                     optional: 050_local.md, 051_tmp.md, 052_plan.md (see below)  git-ignored
  1[0-4]X_ (100–149)  features/100_patent            optional: licence, permissive data, patent avoidance         committed
  1[5-9]X_ (150–199)  features/150_hardening         optional: error/refusal strictness, RAM, sandboxing          committed
  2[0-4]X_ (200–249)  features/200_scientific        optional: benchmarking, experiments, past_tales              committed
  2[5-9]X_ (250–299)  features/250_security          optional: high-security / compliance controls                committed
  3[0-4]X_ (300–349)  features/300_audit             optional: 14-step dev flow, ACN, verifiable claims           committed
  3[5-9]X_ (350–399)  features/350_local_tickets     optional: local git-backed JSONL ticket registry             committed
  4[0-4]X_ (400–449)  features/400_external_tickets  optional: external tracker (Jira/GitHub/GitLab; pick 350 or 400) committed
  9XX_     (900–999)  project-specific               required: 900_project.md (empty ok); optional: 901+ projects committed

Required files: 000_cheatsheets.md, 001_misc.md (base) and 900_project.md (required even if empty; create it with just its
header when missing). All other files are optional — never auto-create missing optional files unless asked.
Well-known optional filenames: `050_local.md`, `051_tmp.md`, `052_plan.md`.
Generic mentions of `900_project.md` as the project's config file are allowed in base and feature packs.
File intent:
- 000_cheatsheets.md — cheatsheets framework + AIP; project-agnostic; committed.
- 001_misc.md — project-agnostic, not framework; committed.
- 050_local.md — local environment: values of the `MCSK_` keys other memories cite by NAME, disks, mounts, hardware, local
  tools, machine-specific settings; git-ignored; created only if user wants it (below); never project configuration.
- 051_tmp.md — index of per-user / per-ticket transitional memories: ONE memory per ticket/task (entry + link to its detail
  file under `details/<MEMORY_ID>/`); the full rules live only in that detail file, which the agent reads for the intended
  ticket/task; each memory states its end condition (`Ends when:`) and is deleted once met, together with its detail file;
  never a permanent rule (permanent project rules → 900+); committed files never cite a CSF_051_* memory (other clones lack
  it); git-ignored; create with just its header when asked (new ticket / fresh clone).
- 052_plan.md — work plan/order: its first memory (`CSF_052_000`) tracks the agreed task order and plan; updated frequently;
  git-ignored; create with just its header when asked.
- 900_project.md — required (empty allowed): this repository's projects (and sibling projects designed here) — project
  memories + project config / declarations (e.g. ticket prefix, tracker type, docs/tickets policy, research/POC directory
  convention); committed.
Git-ignore: `./docs/memories/.gitignore` ignores `/inner/0[5-9][0-9]_*` and `/details/CSF_0[5-9][0-9]_*`.
Local setup (only if user wants 050_local.md): create it and ask the user for each key; write the memories in order — first the
local keys (`MCSK_<name> = value` + comment each; baseline keys below), then machine notes, hardware, local tools.
Baseline keys (values live in 050_local.md):
  MCSK_heavy_dev           absolute path of the big-disk directory for heavy artifacts (models, translated files, experiment
                           data, build output); per project `{MCSK_heavy_dev}/<project>/`
  MCSK_transcript_archive  provider-agnostic transcript/summary archive root INSIDE `MCSK_heavy_dev`; every provider
                           (Claude, DeepSeek, Roo Code, Zoo Code, …) writes the same session/chat under
                           `{MCSK_transcript_archive}/{SESSION}/`; default `{MCSK_heavy_dev}/transcript_archive`
Local keys (MCSK_) rule: every variable defined in an 050–099 memory file MUST be named `MCSK_<name>` (Memory CheatSheet Key)
so it is always known to be a local key whose value is set in 050_local.md. Values may reference other `MCSK_` keys and
placeholders — e.g. `MCSK_cargo_target_base="{MCSK_heavy_dev}/builds/{PROJECT_NAME}"` gives `./my_project/` the target
`{MCSK_heavy_dev}/builds/my_project/target` (write `./my_project/.cargo/config.toml` accordingly on the local machine). A new
machine-dependent value becomes a new `MCSK_` key listed here — never a hardcoded path. 050–099 memories customize the local
environment only — never project configuration (that lives in 900_project.md).

One-way isolation (plug-and-play):
- base (000–049) NEVER cites specific `CSF_050–099`, `CSF_100–449`, or `CSF_900–999` memory IDs.
- Feature packs (100–449) cite ONLY base (`CSF_000–049`) or their own band — NEVER specific IDs in other packs, `050–099`, or
  `900–999`.
- Project files (900–999) may cite base and installed feature packs.
- Machine-specific values live ONLY in `050_local.md` (or `details/` guides marked "machine-specific" in their header).
  Other memories may reference `MCSK_*` keys defined in 050–099 files by NAME and may name the predefined local-only files
  (e.g. `052_plan.md`), but NEVER cite `CSF_050–099` memory IDs. Exception: this file (MEMORIES.md) defines the layout and
  build rules and may cite any memory ID.

Acronyms: `CSF` = Cheatsheets Framework; `CSFM` = Cheatsheets Framework Main (this file only).
IDs: `CSF_<FILE_NUMBER>_<MEMORY_NUMBER>`, 0-indexed (first memory `_000`), 3 digits; e.g. 4th memory of `001_misc.md` →
`CSF_001_003`. New = max memory-header number in file + 1; never renumber or reuse an ID or rule number; leave gaps alone
(merged section tags do not count). Cite only live memory IDs.
Merging: related memories are merged into ONE memory (keeps the lowest ID); each merged section keeps its old ID as a tag
(e.g. `[CSF_<old_id>]`) so citations keep resolving; a memory moved to another file keeps `formerly <ID>` at its new place.
Placement: framework/AIP → 000; core agnostic → 001; local machine → 050; dev/task tmp → 051; plan/order → 052; feature →
its band; repo → 900+; unsure → ask. Shared temporary rules stay in 900+ with `Ends when:`.

Style: compact, keep every operative detail (commands, paths, flags, thresholds, inline reason); no anecdotes or verbatim quotes
unless strictly needed.
Amendments: rewrite in place with inline rationale (git keeps history); update all stale citations in the same edit.
Details: `details/<MEMORY_ID>/<topic>.md` holds long procedures/scripts; the parent memory links it with an explicit condition
("read only when …") and stays complete enough to know WHEN to open it; guides are not loaded up front. A guide whose procedure
needs concrete machine paths is marked "machine-specific" in its header. A `051_tmp.md` memory's detail file is read only for
its ticket/task and is deleted together with the 051 memory when its end condition is met.
Reload: never assume what "IKC" means; unknown = context lost → reload this file.
Two stores: anything binding saved in a harness memory store must ALSO be written here compactly.
```

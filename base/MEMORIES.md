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
  0[5-9]X_ (050–099)  local-only                     optional: 050_local.md (machine), 051_tmp.md (dev/task tmp)  git-ignored
  1[0-4]X_ (100–149)  features/100_patent            optional: licence, permissive data, patent avoidance         committed
  1[5-9]X_ (150–199)  features/150_hardening         optional: error/refusal strictness, RAM, sandboxing          committed
  2[0-4]X_ (200–249)  features/200_scientific        optional: benchmarking, experiments, past_tales              committed
  2[5-9]X_ (250–299)  features/250_security          optional: high-security / compliance controls                committed
  3[0-4]X_ (300–349)  features/300_audit             optional: 14-step dev flow, ACN, verifiable claims           committed
  3[5-9]X_ (350–399)  features/350_local_tickets     optional: local git-backed JSONL ticket registry             committed
  4[0-4]X_ (400–449)  features/400_external_tickets  optional: external tracker (Jira/GitHub/GitLab; pick 350 or 400) committed
  9XX_     (900–999)  project-specific               optional: repo projects (starting at 900_project.md)         committed

Only 000_cheatsheets.md and 001_misc.md are required; never auto-create missing optional files unless asked.
Well-known optional filenames: `050_local.md`, `051_tmp.md`, `900_project.md` (generic mentions of `900_project.md` as the
project's config file are allowed in project-agnostic packs).
Git-ignore: `./docs/memories/.gitignore` ignores `/inner/0[5-9][0-9]_*` and `/details/CSF_0[5-9][0-9]_*`.
Local setup (only if user wants 050_local.md): ask for vars → CSF_050_000, machine notes → CSF_050_001, hardware → CSF_050_002,
local tools → CSF_050_003.

One-way isolation (plug-and-play):
- base (000–049) NEVER cites specific `CSF_050–099`, `CSF_100–449`, or `CSF_900–999` memory IDs.
- Feature packs (100–449) cite ONLY base (`CSF_000–049`) or their own band — NEVER specific IDs in other packs, `050–099`, or
  `900–999`.
- Project files (900–999) may cite base and installed feature packs.
- Machine-specific values live ONLY in `050_local.md` (or `details/` guides marked "machine-specific").

IDs: `CSF_<file>_<NNN>` (0-indexed, 3 digits); `CSFM_<NNN>` only here. New = max in file + 1. Never renumber or reuse an ID or
rule number. Cite only live memory IDs.
Placement: framework/AIP → 000; core agnostic → 001; local machine → 050; dev/task tmp → 051; feature → its band; repo → 900+;
unsure → ask. Shared temporary rules stay in 900+ with `Ends when:`.

Style: compact, keep every operative detail (commands, paths, flags, thresholds, inline reason); no anecdotes or verbatim quotes
unless strictly needed.
Amendments: rewrite in place with inline rationale (git keeps history); update all stale citations in the same edit.
Details: `details/<MEMORY_ID>/<topic>.md` holds long procedures/scripts.
Reload: never assume what "IKC" means; unknown = context lost → reload this file.
Two stores: anything binding saved in a harness memory store must ALSO be written here compactly.
```

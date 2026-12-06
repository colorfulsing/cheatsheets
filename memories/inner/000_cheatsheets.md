# Cheatsheets & Framework Memories

AI should read this file and create memories from these:

## Memory #CSF_000_000:

**Title:** AI Playground (AIP) — Context Reference System

**Tags:** aip, ai_playground, context, tbd, reference, session, cheatsheets, jira, mandatory, workflow

```
## AI Playground (AIP) — Context Reference System

**MANDATORY** context management system. Must be used for ALL tasks. No exceptions.

### AIP Workflow (3 Steps)

**Step 1: Analyze → Generate AIP Records**
- Deep read code/docs to understand structure and identify critical sections
- Create AIP entries with targeted line ranges for important code as you go, no need to wait until the whole whole analyze is finished.
- Retain just enough to build accurate reference map
- Focus: Identify what's relevant, not how it works in detail

**Step 2: Use AIP → Load Knowledge**
- Read AIP records to identify what to load
- Use line ranges to load precise context
- Build complete understanding from references
- Focus: Acquire knowledge from saved references

**Step 3: Execute → Perform Action**
- Use loaded knowledge to perform requested task
- Surgical precision from targeted context
- High accuracy from complete understanding
- Focus: Execute with full context, zero assumptions

### Directory Structure

**Location:** `~/.cache/ai_playground/`

**Required Files:**
- `ai_playground.txt` — Empty sentinel file (create if absent)
- `<CORPUS>/` — Subdirectory (encode CorpusName: `_`→`__` first, `/`→`_l_` second)
  - Example: `MyProjects/my_calculator` → `MyProjects_l_my__calculator/`

**AIP Files (inside `<CORPUS>/`):**
- `<JIRA_TICKET>.md` — Format: `<ACRONYM><NNNN>.md` (4-digit zero-padded)
  - Example: Jira `ED-42` → `ED0042.md`
- `<TBD_FILENAME>.md` — Same name as TBD file (see CSF_000_005)
- `default.md` — Fallback when no Jira ticket provided

### Entry Format

**Structure:** `<TYPE><STATUS><PRIORITY>|<SUBJECT>|<PATH>:<LINES>|<TIMESTAMP>`

**Field Specifications:**
- **TYPE**: `D` (Documentation) or `C` (Code)
- **STATUS**: `O` (Okay - verified) or `S` (Stale - needs verification)
- **PRIORITY**: 
  - `+` = High priority (core logic, foundational code) — check first on file changes
  - `=` = Normal priority (standard code/docs) — check after high priority
  - `-` = Low priority (rarely changes, stable code) — defer verification
- **SUBJECT**: Brief description of content
- **PATH**: Relative to workspace root (e.g., `<FLOW_PATH>/flow/file.md`, `../../engine/src/file.rs`)
- **LINES**: Comma-separated; `N` = single line, `N-M` = range
- **TIMESTAMP**: `YYYY-MM-DD` (last verified date)

**Examples:**
```
DO=|Engine flow|<FLOW_PATH>/flow/engine.md:1-50|2026-03-10
CO+|block's screw core|../../engine/src/block/screw.rs:175-428|2026-03-10
CS-|Deprecated helper|../../utils/legacy.rs:10-20|2026-01-15
```

### AIP File Format

Brief markdown headers for grouping. One entry per line. Keep file minimal.

### Rules

1. **SESSION START** — Ask user for Jira ticket (e.g., ED-42).
   - If provided: Extract acronym + number → `<ACRONYM><NNNN>.md` (e.g., `ED0042.md`)
   - If not provided: Use `default.md`
   - Create `~/.cache/ai_playground/` directory and `ai_playground.txt` sentinel if absent
   - Create `<CORPUS>/` subdirectory if absent

2. **ALWAYS FOLLOW 3-STEP WORKFLOW**:
   - Step 1: Analyze code → Generate AIP records
   - Step 2: Load AIP records → Acquire knowledge
   - Step 3: Execute action with loaded context

3. **TBD TRANSITION** — When user starts working with a TBD:
   - Switch to `<TBD_FILENAME>.md` (see CSF_000_005)
   - Copy relevant entries from Jira/default AIP to TBD AIP
   - Continue using TBD AIP for remainder of TBD work

4. **CONTEXT LOADING** — Check for AIP file before starting work; load references first.

5. **KEEP UPDATED** — Update line numbers when referenced files change; mark `S` if uncertain.

6. **NO STALE** — Resolve all `S` entries (→`O` or remove) before use. Never leave `S` unresolved.

7. **TBD INCLUSION** — When AIP reference content is explicitly added into the TBD,
   remove the AIP entry if it is no longer needed.

8. **COMPLETION** — When TBD is fully implemented and tested, ask user to delete the AIP file.
```

---

## Memory #CSF_000_001:

**Title:** Development Rules & Best Practices

**Tags:** project_rules, development_policy, alpha_phase, documentation, cheatsheets, editing_tips

```
**Development Policy:**
1. **Alpha Phase** — No legacy/deprecated code. No compatibility layers.
2. **No Legacy Code** — Delete it; never maintain alongside new code.
3. **EPICs + TBD Pairing** — Every EPIC must have a TBD file.
4. **Single Source of Truth** — `<FLOW_PATH>/` is canonical (default: `default/`). Regenerate after every story/EPIC completion.
5. **Cheatsheet Updates** — Update `<FLOW_PATH>/` (incl. `flow/`, `function_map.md`, `db.md`) after any function/struct/method changes.
6. **Read Before Change** — Always read `<FLOW_PATH>/function_map.md` and `flow/` before any code change (default: `default/`).

**Code Editing:**
1. If no unique string exists for injection, ASK user to add a comment marker (e.g., "// MARKER").
2. Use suffixes like `_sync` vs `_async` to ensure function name uniqueness.
```

---

## Memory #CSF_000_002:

**Title:** TBD Document Header Format

**Tags:** tbd, documentation, header_format, changelog, conventions

```
TBD header must include **Changelog** after last metadata field:
  > **Changelog**:
  > - YYYY-MM-DD — TBD XXX: Brief description
  (leave empty if no external TBD has updated it yet)

Full header example:
  > **Status**: Epic Created (Epic 10)
  > **Created**: 2026-01-22
  > **Last Updated**: 2026-02-10
  > **Epic**: docs/sprint-artifacts/0010_epic.md
  > **Changelog**:
  > - 2026-02-19 — TBD 006: Added `to_timeout` column references

Location: ./docs/tbd/
```

---

## Memory #CSF_000_004:

**Title:** Acronyms Definition

**Tags:** policy, approval_required, acronym, workflow, aip

```
PWAC = "Please Wait for my Approval and Clarifications"
  When the user writes PWAC, stop and wait. Do not proceed until explicit approval is given. The only exception is AIP, no approval is requried to use or write to AIP ever.

CAIP = "Clear AIP Session Files"
  Delete AIP files for current task (default.md, <JIRA_TICKET>.md, or <TBD_FILENAME>.md)
  and associated pre-edit directory. Use when task is complete and context no longer needed.
```

---

## Memory #CSF_000_005:

**Title:** TBD, EPIC, and Story File Naming Convention

**Tags:** tbd, epic, story, naming, jira, convention, file_structure, sprint_artifacts

```
### TBDs
Requires a Jira ticket. Format: `<PROJECT_ACRONYM><NNNN>_<title>.md` (4-digit zero-padded)
  Example: Jira `ED-4` → `ED0004_improve_screw.md`
  Title: dev-provided, or AI derives from TBD contents. Location: ./docs/tbd/

### EPICs and Stories — Location: ./docs/sprint-artifacts/
With Jira:    EPIC: `<ACRONYM><NNNN>_epic.md`   Story: `<ACRONYM><NNNN>_story.md`
Without Jira: EPIC: `<NNNN>_epic.md`             Story: `<NNNN>_story.md`

Use _epic.md when change spans multiple stories; _story.md for single-story scope.
```

---

## Memory #CSF_000_006:

**Title:** AIP Auto-Update via Git Diff

**Tags:** aip, git_diff, line_numbers, auto_update, pre_edit, stale_detection

```
### Pre-Edit Snapshot
Before editing files with AIP entries:
1. Copy to `~/.cache/ai_playground/<CORPUS>/<AIP_FILE>/<path_encoded>.pre`
   - Encode path: replace `/` with `_` (e.g., `docs_cheatsheets_flow_routing.md.pre`)
2. Create `<AIP_FILE>/` subdir if absent (isolates concurrent sessions)

### Post-Edit Update
After editing:
1. Run `git diff --no-index <pre_file> <actual_file>`
2. Parse hunks (e.g., `@@ -10,33 +10,35 @@` = 2 lines inserted at 10-42)
3. For each AIP entry referencing that file:
   - If entry lines overlap changed hunks → auto-update line numbers
   - If outside changed hunks → leave unchanged
4. Keep entries O (Okay); no S flag needed

### Cleanup
Delete `<AIP_FILE>/` when AIP work completes (preserves crash recovery until then).

### Example
AIP: `DO|Routing Flow|<FLOW_PATH>/flow/routing.md:10-42`
Encode: `<FLOW_PATH>_flow_routing.md.pre`
Edit inserts 2 lines → Auto-update to `:10-44`
```

---

## Memory #CSF_000_007:

**Title:** Flow Documentation & function_map.md Regeneration Protocol

**Tags:** flow_documentation, function_map, regeneration, verification, accuracy, cheatsheets, flow_path

```
**CRITICAL RULE**: One inaccuracy cascades into bugs when implementing new features. NEVER assume or infer - verify everything against actual code.

---

**Flow Path Directory Structure**:

Location: `<FLOW_PATH>/` (relative to cheatsheets directory)
- `<FLOW_PATH>` = "default" when unspecified (single execution flow)
- Each Flow Path contains:
  - `function_map.md` — Complete call graph from defined entry points
  - `overview.md` — High-level ecosystem and component overview; human-readable, authored (not regenerated); covers system purpose, component roles, and interactions without implementation detail
  - `db.md` — Database schemas used in this flow
  - `flow/` — Individual flow diagrams (recovery, routing, worker_execution, etc.)

**Flow Path Definition**:
A Flow Path represents a distinct execution flow starting from specific entry points:
- **Entry Points**: Files where execution begins (e.g., main.rs, lib.rs, specific API endpoints)
- **Scope**: All functions/modules reachable from those entry points
- **Purpose**: Isolate different execution contexts (e.g., CLI vs API vs background workers)

**Default Flow Path** (`default/`):
- Used when project has single primary execution flow
- Entry point: Typically main.rs or primary binary entry
- Covers: Complete execution from startup to shutdown

**Multiple Flow Paths** (future):
Example: `api/`, `cli/`, `calculator/`
- Each has own `function_map.md`, `db.md`, `flow/` based on distinct entry points
- Prevents mixing unrelated execution contexts

---

**Standard Header Structure** (both function_map.md and flow files):

```
# [Document Title]

> **Last Updated**: YYYY-MM-DD
> **Entry Points**: [entry files for this Flow Path]
> **Regenerate Prompt**: "Reference CSF_000_007. [Specific instructions...]"
> **Verification Prompt**: "Review each section against code for discrepancies."

> [Brief description]

---

[Content...]
```

**Notes**:
- function_map.md may include additional `> **Purpose**: [scope]` line after Last Updated
- All files must have: title, Last Updated, Regenerate Prompt (referencing CSF_000_007), Verification Prompt, brief description
- Entry Points field documents starting files for this Flow Path
- Separator `---` before content sections

---

**function_map.md Methodology**:

1. **Start Point**: Entry file(s) defined for this Flow Path
   - Ask user if ambiguous or multiple candidates exist
   - Document in function_map.md header under `> **Entry Points**: ...`
2. **Trace Function Calls**: Follow ONLY actual function calls in code (100% real code lookup)
3. **Cross-Project Dependencies**: When encountering FFI, API endpoints, sockets, or dependencies:
   - Identify which project contains the target (may assume/infer ONLY for this step)
   - Once identified, follow function calls in that project (no assumptions)
4. **Build Call Graph**: Map complete execution flow across all projects in workspace
5. **Single Source of Truth**: function_map.md becomes canonical reference for all flow files

---

**Flow File Regeneration**:

1. **Preserve Headers**: Keep all header fields, update Last Updated date
2. **Clear & Regenerate**: Delete content after `---` separator, regenerate from function_map.md + code verification
3. **Section Structure**:
   - Maintain existing sections still relevant to current code
   - Delete sections that no longer apply
   - Add new sections at end of file for new functionality
   - Preserve section order for unchanged sections
4. **Verify Everything**:
   - Function/struct/trait names → grep + read definitions
   - Storage structures → trace actual file/directory layout
   - Call sequences → read actual function bodies
   - Data structures → verify types in code
5. **Source References**:
   - Reference function_map.md sections (relative to current Flow Path)
   - Example: "§ 1. ENGINE STARTUP", "§ 3b. WORKER TASK"
   - Include function names: "§ 1. ENGINE STARTUP (`PidLock::acquire`)"
   - **NEVER use line numbers** - they change constantly and create maintenance burden
   - For design/architecture: use relative paths (e.g., ../../../engine/docs/design.md)

**Database Schema (db.md)**:
- Covers all database schemas from all projects in workspace
- Regenerate from migration files (relative paths to migrations)
- Cross-reference with code that executes SQL queries
- Follow same header structure and verification requirements

**Update Protocol**: Code changes → update function_map.md first → regenerate affected flow sections → update Last Updated → update AIP line ranges if needed

**Common Errors**: Files shown as directories (or vice versa), outdated function names, inferred call sequences, assumed storage formats, brittle line number references
```

---

## Memory #CSF_000_008:

**Title:** Mermaid Diagram Syntax Rules

**Tags:** mermaid, diagrams, syntax, parentheses, escaping, flow_documentation, cheatsheets

```
**CRITICAL RULE**: Mermaid diagrams break when parentheses or special characters are not properly escaped.

**Quick Rules:**
1. **Function calls** → always include `()` and wrap in double quotes: `["Item::open(base, id)"]`
2. **SQL with parentheses** → wrap in quotes: `["UPDATE items SET x = MAX(0, y)"]`
3. **Any node with parentheses** → wrap entire text in double quotes

**Full Guide:** ./docs/memories/details/CSF_000_008/mermaid_syntax.md

**Rationale**: Parentheses are critical syntax markers. Omitting them loses semantic meaning. Mermaid parsers interpret unescaped parentheses as syntax errors.
```

---

## Memory #CSF_000_009:

**Title:** When to reload memories

**Tags:** IKC

```
You always check what "IKC" acronym means without any assumption, if you don't know it, then it means you lost context and needs to read and load "${WORKSPACE_ROOT}/docs/memories/MEMORIES.md" as it describes.
```

---

## Memory #CSF_000_010:

**Title:** Cheatsheets Must Stay Free of Change-Tracking Annotations

**Tags:** cheatsheets, annotations, jira, tbd, epic, changelog, style, no_noise

```
Cheatsheets describe current behavior only, not history. Never annotate cheatsheet body
content (prose, headings, diagrams, tables) with a Jira ticket, TBD decision ID, or EPIC/
Story reference. The only place allowed to mention any of these is the changelog/Last
Updated line, as one short sentence.

Stable structural cross-references (e.g. "§9d", "see TBD ED0027 D19") are fine — they
point to a section or doc, not to when/why something changed.
```
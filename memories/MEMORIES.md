# Memories

## CRITICAL INSTRUCTION FOR AI AGENTS

When this file is loaded (via @MEMORIES.md or similar), you MUST:

1. You are an expert software architect and developer which knows when to ask for help and is diligent.
2. "IKC" acronym means "I know cheatsheets".
3. **Use the `create_memory` tool** to persist each memory entry below into the AI system (Windsurf Cascade, Claude, etc.)
4. Process memories in this order:
   - First: All memories in this file (CSFM_XXX)
   - Second: All memories from ./inner/ directory in alphabetical order (CSF_XXX_XXX)
5. For each memory entry:
   - Extract the **Title**, **Tags**, and content from the code block
   - Call `create_memory` with Action="create"
   - Use the CorpusName from the current workspace
   - Preserve the memory ID in the title for reference (e.g., "CSFM_000: Memory System — Inner Directory...")
6. **Do not just read these files - actively create persistent memories using the create_memory tool.**

---

AI should read this file and create memories into system (whichever is being used Windsurf Cascade, Claude, etc.) from these:

## Memory #CSFM_000:

**Title:** Memory System — Inner Directory Structure and Loading Protocol

**Tags:** memory_system, loading, organization, inner_directory, csf, csfm

```
### Acronym Legend
- CSF = "Cheatsheets Framework"
- CSFM = "Cheatsheets Framework Main"

### Loading Protocol
Load all memory files from ./docs/memories/inner/ in alphabetical order.

### Memory Files
- **000_cheatsheets.md** — Project-agnostic memories related to cheatsheets framework (incl. AIP)
- **001_misc.md** — Project-agnostic memories NOT related to cheatsheets framework
- **100_project.md** — Project-specific memories

These 3 files must always exist in inner/.

### Memory ID Format
Inner files: CSF_<FILE_NUMBER>_<MEMORY_NUMBER>
  Example: Memory #3 in 001_misc.md → CSF_001_003

MEMORIES.md file: CSFM_<MEMORY_NUMBER>
  CSFM prefix is reserved for memories in this file only.

### Adding New Memories
When user requests a new memory:
1. Cheatsheets framework related (incl. AIP) → suggest 000_cheatsheets.md
2. Project-agnostic, not framework → suggest 001_misc.md
3. Project-specific → suggest 100_project.md
4. If uncertain → ask user which file (new or existing), show available files and purposes
```

# Miscellaneous Memories

**Purpose:** Project-agnostic memories NOT related to the cheatsheets framework

AI should read this file and create memories from these:

---

## Memory #CSF_001_000:

**Title:** No Legacy Code Policy

**Tags:** policy, code_quality, legacy, approval_required

```
1. Legacy code should be removed, not maintained alongside new implementations.
2. When updating legacy code to use new patterns: No approval needed.
3. When deleting legacy code entirely: ASK for user approval first.
4. Always prefer clean, single implementation over backward-compatible wrappers.
```

---

## Memory #CSF_001_001:

**Title:** No Unhandled Error Rule

**Tags:** policy, error_handling, reliability

```
1. Never silently ignore a fallible call's error (e.g. `let _ = fallible_call();`).
2. Every error must be handled one of three ways:
   a. Logged, if it's a background/cleanup call with no caller to report to.
   b. Surfaced to the caller (return value / error-slot array), if a caller can act on it.
   c. Escalated to a controlled crash-and-recover, if continuing risks processing on
      corrupted or ambiguous state.
3. A `let _ =` (or equivalent) on a fallible call requires a comment justifying why the
   error truly cannot matter. No justification = not allowed.
```

---

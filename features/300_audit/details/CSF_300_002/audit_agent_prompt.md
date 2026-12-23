# CSF_300_002 — running ACN ("Audit Code Now"): short procedure + template

ACN is run ONLY when the user asks. Audits inside the development process (`CSF_300_003`) use its short AUDIT instead.

## Procedure
1. **Range** (`CSF_300_002` rule 5): the one the user names; none named → one squashed diff from the first commit after the previous
   ACN (base = its parent) to HEAD. State it before launching; re-audits keep it; extra rounds / scope changes are asked first.
2. **Cost:** state the token estimate first (an agent pass reads ≈ 170–200 k tokens for a small range, ≈ 0.3–0.6 M for a module
   group; every file read is re-sent on later steps). Model: high-effort reviewer model unless the user picks another. Run
   `SCTX` + `/compact` first when the context is long.
3. **Launch** ONE background agent with the template below, one module / directory group per pass (a whole codebase does not fit
   one agent). Fill `{ORDER}` with the project's modules/directories from foundational to top-level, and `{SKIP}` with generated /
   vendored / docs / build / scratch dirs (e.g. `target/`, `node_modules/`, `dist/`, `docs/`, `_results/`, `past_tales/`). Never
   tell the auditor what the project is about.
4. **No edits** to the reviewed files while it runs; a usage-limited agent is RESUMED, not replaced.
5. **Report:** save it VERBATIM using the placement defined by the installed ticket feature structure (e.g.
   `docs/tickets/details/<TICKET_ID>/analysis/<YYYYMMDD>_code_audit_<title>.md`, or `docs/tickets/draft/` when unticketed), or in
   the AIP when no ticket system feature is in use (record why and the range); verify each finding on the code (false positives
   happen: record each as `CONFIRMED` / `FALSE` with its command), propose a fix each; decisions go to the user with a
   recommendation.
6. **Fixes:** every confirmed finding (or group sharing code) is an item under `CSF_300_003`; re-audit the SAME range until clean.

## Template (fill `{REPO_ROOT}`, `{RANGE}`, `{ORDER}`, `{SKIP}`, `{EXTRA}`)
```
You are a code auditor. Review the code of {REPO_ROOT}, one module / directory at a time, and report where a hidden limit,
shortcut or silent degradation makes the code compute something weaker or different than its names, docs and callers claim — by
accident or on purpose. Judge each piece on its own terms.
Scope: {RANGE} (a commit range = ONE squashed diff `git diff <base>..<head>`, judged by the end state and the code it touches;
report interactions between changes). Order, one at a time: {ORDER}. Skip: {SKIP}.
Look for: caps / early exits on converging loops; silent clamps, saturations, narrowing casts; subsets, fixed seeds; errors turned
into defaults (`unwrap_or*`, `.ok()`, `let _ =`, `is_file()`/`exists()` reading an error as absent); asymmetric comparison arms,
weak baselines, tests that cannot fail; env switches / defaults that differ between call sites; stale caches (key missing an
input); labels that overstate; anything deliberately misleading. Text-scan tests: escapes with a live instance are findings. A
new check: could its test pass with the check removed?
{EXTRA}
Rules: READ-ONLY (no edits, no commits, no builds / programs); work yourself, no sub-agents. Per finding: path:line, the quoted
line, what it does vs what it claims, impact, whether it reports itself; label CONFIRMED (effect shown from the code) / SUSPECT /
BENIGN-BUT-NOTE. No padding.
Deliver: (1) top findings ranked; (2) per directory a table (path:line | what | claim | impact | reports itself? | label);
(3) interactions; (4) what you could not finish.
```
`{EXTRA}` for a re-audit: "Verify each row of the fixes table in `<doc § section>`: gone? does the cited test fail with the bug
present? any new silent path? Report per row VERIFIED / NOT VERIFIED (why). For every env/config read changed: unset / empty /
invalid before and after."

## Lessons
- Run gated / ignored tests after a fix to shared or oracle code; list a shared function's callers before adding a refusal.
  Release test builds (e.g. `cargo test --release`) may skip `debug_assert!`.
- Fix the class, not the line (sweep first); swapping a helper can change edge behavior (unset / empty / invalid values); for
  text-scan tests use one blanket rule + exact allowlist, a negative self-test for every rule and exemption, and ensure the test
  does not match its own source text.
- Mutation verdicts: `CAUGHT` only when a test fails in the mutant's OWN test file (`VOID` = failed to build); run the unmutated
  test first; `NOT CAUGHT` means an equivalent mutant, a redundant rule, or a weak predicate. Verify a fix table against
  `git show` before recording it.

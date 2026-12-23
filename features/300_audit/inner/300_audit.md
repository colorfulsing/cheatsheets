# Audit & Development Flow Memories (features/audit, band 300–349)

## Memory #CSF_300_000:

**Title:** Audit acronyms (ACR, DCAF, ACN)

**Tags:** acronyms, acr, dcaf, acn, audit, review, approval

```
ACR   Audit Code Review — review uncommitted changes (`git diff HEAD` + untracked, incl. submodules) or named scope against
      memory rules; record findings + fixes in an analysis doc; PWAC.
      Passes (some bugs need more than one look), at most 4: Pass 1 finds possible bugs (none → done);
      Pass 2 confirms/refutes each independently (fresh read, reproduce/test, no pass-1 reasoning; none
      confirmed → stop); passes 3–4 only while the previous pass changed something. The analysis doc
      records each finding's verdict per pass; only confirmed findings are reported. These passes are
      internal to one user-requested ACR review over the same scope/range; they are not the extra rounds
      of CSF_300_001 rule 3 / CSF_300_002 rule 5 (scope changes still ask first).
DCAF  Double-Check And Fix — re-check each finding on code; fix if still valid, else report back.
ACN   Audit Code Now — launch independent read-only audit agent for hidden shortcuts (caps, early exits, silent clamps/fallbacks,
      subsets, weak baselines, sabotage) per CSF_300_002 + `./docs/memories/details/CSF_300_002/audit_agent_prompt.md` (read
      only when running ACN): neutral brief, one module/dir group per pass; save report verbatim, verify, fix. Runs ONLY when
      user asks.
      Inside CSF_300_003, audits use its short self-run AUDIT (+ independent reviewer at steps 6 and 9) over the item's step-1
      site list only, never the whole repo, no PWAC.
```

---

## Memory #CSF_300_001:

**Title:** Verifiable claims and anti-sabotage evidence

**Tags:** verifiable_claims, sabotage, evidence, scope, call_sites, audit, policy

```
Reason: accidental or deliberate AI sabotage must be identifiable afterwards from the record:
1. Back every "verified"/"none found"/"no caller"/"all/every/only" claim with the exact command run and its output.
2. State search/test coverage explicitly; name anything uncovered (git-ignored dirs, scripts, docs, other modules).
3. Keep user-named scope: no narrowing, widening, or extra rounds without asking first.
4. Correct own errors in place where claimed, labelled as assistant error — never silently rewrite.
5. Every fix's test exercises the CALL SITE, not only the helper (mutate the call); new checks state affected existing callers
   up front in `unit.md`/`integration.md` (CSF_300_003 steps 1, 4–5).
```

---

## Memory #CSF_300_002:

**Title:** Audit code for hidden shortcuts — ACN procedure, external audits, and range rules

**Tags:** audit, shortcuts, caps, clamps, sabotage, acn, range, verification

```
1. Hunt for: iteration/round caps, early exits on converging loops, silent clamps/saturations/narrowing casts, subsets, fixed
   seeds, error-to-default fallbacks (`unwrap_or*`, `.ok()`, `let _ =`, `is_file()`/`exists()` swallowing errors), stale caches,
   differing defaults across call sites, weak baselines, and unfailable tests. Every cap/early exit must count and report hits.
2. ACN (CSF_300_000): run per `./docs/memories/details/CSF_300_002/audit_agent_prompt.md` (read only when running ACN): neutral
   brief (never describe project purpose), read-only, one module/dir group per pass; save report verbatim, verify every finding on
   code.
3. Standing fix rule: fix EVERY confirmed finding (or document why intentional) as an item under CSF_300_003 → re-audit SAME
   range until clean → then run final measurements. Escalate design decisions with a recommendation.
4. External audits (other AIs/humans): save verbatim, verify on code, fix confirmed findings via CSF_300_003, escalate decisions.
5. Range: user-named range; else one squashed diff from first commit after previous ACN (base = its parent) to HEAD. Re-audits
   under rule 3 keep the EXACT range (never narrow to latest fixes); ask before extra rounds or scope changes.
```

---

## Memory #CSF_300_003:

**Title:** Development process — the ONE ordered flow for every issue / problem / new feature

**Tags:** process, development, design, tests_first, tdd, audit, evidence, aip, cheatsheets, commit, call_sites

```
Scope: every issue/problem/feature follows steps 1–14 IN ORDER, each as its own action — never merged, skipped, or reordered; a
defect in an earlier step's output goes BACK to that step, then forward again.

Self-run AUDIT (over step-1 site list only; no PWAC — findings go to `audit.md`, reported at step 13; decisions asked immediately):
one line/finding with proving command/line checking: (1) sites: re-grep pattern, all hits in site list with verdict; (2) errors:
no silent error-as-default, caps/clamps/fallbacks counted & reported, error kinds/codes kept; (3) call sites: tested through call
site; (4) red/green: fails at own assertion before (`todo!()` for new fn), passes after, zero stub compile errors; (5) mutants:
each caught by own test, none equivalent; (6) strings/fixtures: traced from real format/error paths, isolated sandbox; (7) claims:
every claim backed by command, no overbroad quantifiers; (8) active project/feature constraints.
Loop: fix + re-check failed points only; stop and tell user after 3 loops on same point.
Doc limits: `README.md` ≤ 30 lines, `design.md` ≤ 60 lines, `unit.md`/`integration.md` ≤ 5 lines/test.
Independent reviewer agent (same AUDIT prompt, high-effort model, one agent) runs once after step-6 self-loops and once after
step-9 self-loops. ACN runs only when asked.

EXPERIMENTS (step 3, when design depends on an unknown): run small, shortcut-audited probes first, record outcomes, pick winner,
then build winner through steps 4–14.

Steps:
1. Identify item; read related research/analysis/outcomes (CSF_001_007); find all affected sites (cheatsheets + AIP); sweep
   codebase for same defect class/pattern; list every site (`path:line`, behavior, verdict).
2. Create `<AIP_DIR>/<AIP_FILE>/work/<item>/<sub-item>/` (CSF_000_000) and write `README.md` (item, source, step-1 sites).
3. If EXPERIMENTS needed: plan, shortcut-audit, run, log in `experiments.md` (+ outcomes record), pick design. Write `design.md`:
   changes at every step-1 site, call-site behavior, test stubs, doc/commit claims, required checks.
4. Design unit tests in `unit.md`: behavior + call site, edge/error cases, red-before assertion or guard, mutant to catch.
5. Design integration tests (if any) in `integration.md` with same fields.
6. Self-run AUDIT on `design.md`/`unit.md`/`integration.md` in a loop until clean (`audit.md`), then run independent reviewer and
   fix findings.
7. Implement `design.md` stubs (new fns get `todo!()` body, never placeholder return; existing fns unchanged until step 9).
   Implement `unit.md`, run, verify expected red failures (zero compile errors; guards pass without hitting stubs), record failure
   points, audit against `unit.md`, loop until matching.
8. Implement `integration.md` (if any), verify expected red failures, audit against `integration.md`, loop until matching.
9. Implement `design.md`, audit against `design.md` (loop), run step 7–8 tests (loop until green), run listed mutants + project
   mutation tool on touched files (record uncaught as missing test or equivalent), run independent code reviewer + fix, then run
   full regression (all suites, linter, cross-checks, gated tests) until clean. Final regression = evidence run (tooling frozen &
   hashed beforehand, sandboxed, logs saved).
10. Collect evidence: verify tooling hash after run, gather logs/mutations/required measurements, verify every quantifier claim
    with command + output (CSF_300_001).
11. Update cheatsheets (CSF_000_001).
12. Update AIP (entries, lines, status) and repo records using the placement defined by the installed ticket feature structure
    (or AIP records when no ticket system feature is in use): analysis doc summary of `design.md`/`experiments.md` + site list +
    evidence.
13. Deliver feedback to user with proofs (commands, results, logs; covered vs uncovered).
14. On user approval of feedback, commit with explicit paths (CSF_001_003).
```

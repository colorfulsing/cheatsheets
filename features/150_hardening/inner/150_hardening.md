# Hardening Memories (features/hardening, band 150–199)

## Memory #CSF_150_000:

**Title:** Strict error, refusal, and silent-degradation rules

**Tags:** hardening, errors, refusals, caps, clamps, fallbacks, invariants

```
1. Never read an error as absent, default, empty, 0, or "unknown" silently (`is_file()`/`exists()`, `.ok()`, `unwrap_or*`
   swallowing I/O or permission errors); preserve error kinds and status codes.
2. Every cap, clamp, saturation, early exit, fallback, or floor that alters behavior MUST count and report when it triggers.
3. Refusals on malformed, wrong-kind, or unauthorized inputs must be loud; list all callers before adding a refusal to a shared fn.
4. Never weaken invariants, baselines, or assertions to make a check pass.
```

---

## Memory #CSF_150_001:

**Title:** Resource and RAM resilience — minimize footprint, stream/mmap over private copies

**Tags:** ram, memory, mmap, streaming, page_cache, low_power, hardening

```
1. Report peak/mean RAM (private vs file-backed) with every feature or optimization; a RAM saving at equal speed/quality is a
   reason to keep or offer a speed-neutral change.
2. Minimize private and mapped RAM everywhere: compact storage of used data only, bounded batches, streaming, zero-copy views
   over private/widened duplicates.
3. Phase-end release: drop temp buffers, trim allocator heap after large frees (e.g. glibc), release finished inputs from page
   cache.
4. Low-RAM resilience: mmap or stream re-readable disk data sequentially with prefetch (`WILLNEED`) and release after use rather
   than holding private copies; prefer re-reading over temporary disk writes (flash wear); nothing sizeable in `/tmp` (CSF_001_005).
5. RAM checklist: (a) per-phase private peak/mean, PSS, input page cache (name peak phase); (b) phase-end releases verified;
   (c) no duplicate mapped copies; (d) bounded storage (RSS counts touched pages); (e) recompute vs cache measured; (f) shared
   data measured by PSS; (g) nothing sizeable in `/tmp`.
```

---

## Memory #CSF_150_002:

**Title:** Test isolation, sandboxing, and mutation-check hygiene

**Tags:** sandbox, isolation, mutation_testing, signals, build_cache, tooling_hash, hardening

```
1. Sandbox all test/mutation runs (`XDG_DATA_HOME`, `XDG_CACHE_HOME`, temp dirs under build dir) and verify real user dirs
   before/after.
2. Drivers that temporarily edit sources (mutation checks) MUST restore sources in `SIGINT`/`SIGTERM` handlers too, verify no
   mutant text remains, and `touch` restored files (moved backups keep old mtime, causing incremental builds to reuse stale
   artifacts).
3. Kill test/mutation drivers by interpreter PID (`pgrep -f '^python3 .*script.py'`), never wrapper shell, and confirm exit with
   `pgrep`.
4. Evidence integrity: run gates on own edits first, freeze and hash test/audit tooling before the final evidence run, verify
   hash after, never edit tooling afterwards. Release test builds (e.g. `cargo test --release`) may strip `debug_assert!`.
```

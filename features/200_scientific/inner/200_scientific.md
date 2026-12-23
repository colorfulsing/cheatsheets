# Scientific & Research Memories (features/scientific, band 200–249)

## Memory #CSF_200_000:

**Title:** Benchmarking — interleaved A/B, power / AC / boost / thermal state, end-to-end, RAM

**Tags:** benchmark, ab, performance, power_profile, ac, boost, thermal, ram, worktree, perf

```
1. Speed ONLY from interleaved A/B in ONE session (alternating order, e.g. A B B A A B, medians + spread); never compare across
   sessions, power states, or machines (A = unmodified baseline, B = change).
2. Record with every timing: power profile (`/sys/firmware/acpi/platform_profile` or `powerprofilesctl get`), AC
   (`/sys/class/power_supply/A*/online`), CPU boost (`/sys/devices/system/cpu/cpu*/cpufreq/boost` all 1, `cpuinfo_max_freq` >
   base). Never ask to change a configured benchmark power profile. Quality runs may use battery; timing runs require AC = 1
   checked IN the command (`[ "$(cat /sys/class/power_supply/A*/online)" = 1 ] || exit 1`) and boost on. AC = 0 or boost off →
   do not start, notify user; battery/no-boost timings are preliminary and must be repeated under AC + boost (baselines too).
3. Deterministic accuracy/quality metrics do not depend on power state.
4. Like-for-like: same hardware tier (CPU vs CPU, GPU vs GPU), fixed thread counts, enough work for stable timings, warm-up
   before timed rounds and profiles.
5. Kernel/dispatch changes require END-TO-END old-vs-new binary A/B (previous commit in `git worktree` with its own target dir,
   same inputs, interleaved), not micro-benchmarks alone; locate losses with `perf record`/`perf annotate` + per-phase profiling.
6. RAM on EVERY run: sample full process tree (~50 ms) → peak/mean/min/p50/p90/p99, private (anon) vs file-backed (and PSS where
   relevant); sample competitor/server processes too; report next to timings.
7. Thermal state beside timings: CPU temp (Tctl), mean clock, fan, recent load; start cool (e.g. ≤ 50 °C, else label HOT) or
   interleave; re-measure surprising regressions from cool.
8. Format-change A/Bs run each side on its own era's inputs and log input identities; output-identity hashes cover stdout only.
```

---

## Memory #CSF_200_001:

**Title:** Measurement & optimization discipline — wall-time profiling, generic speedups, reference proofs

**Tags:** measurement, profiling, perf, wall_time, generality, optimization, reference, proof, thread_pool

```
1. Split per-stage WALL time before optimizing (`perf cycles:u` shows CPU time and counts spinning threads as sync). Instrument
   wall time (dispatches vs serial caller work, per-worker job vs idle). Never run a second thread pool beside a spinning team.
2. Run `perf annotate` and inspect disassembly (`objdump -d`) before designing from a cost model (check SIMD inlining / scalar
   fallbacks).
3. Keep an optimization ONLY if end-to-end interleaved A/B wins (or saves RAM at equal speed/quality); log losses with numbers
   (CSF_001_007).
4. Executable reference & proof: keep the replaced algorithm EXECUTABLE as proof oracle while the optimized path exists; document
   equivalence in doc comments; back with identity tests, mutation checks against the oracle, and an A/B entry in analysis docs.
5. Generic speedups only: gate by input SHAPE and HARDWARE (dimensions, batch, workers, SIMD), never dataset/model names. Mark
   single-machine thresholds as calibration knobs, re-measure tuned thresholds/shape rules whenever the code path changes, and
   validate across a size/shape ladder.
6. Estimate and speed up slow measurement/test loops first (keeping slow path as reference) before multi-hour sweeps. Verify
   config-derived sizes with instrumentation (RAM counts resident touched pages, not capacity).
```

---

## Memory #CSF_200_002:

**Title:** Lab/POC-first experiments, per-hardware modes, multi-machine testing, research/POC outcomes

**Tags:** experiments, lab, poc, shortcuts, hardware_modes, simd, multi_machine, ssh, outcomes

```
1. Lab/POC first: prototype at small scale before heavy production work; prove equivalence to reference (exhaustive if domain
   allows, else real fixtures + edge cases + mutations), time pinned vs reference, predict end-to-end gain from cycle share;
   promote only winners.
2. Pre-experiment shortcut audit: review harness and production paths before launching for caps, early exits, clamps, subsets,
   fixed seeds, error fallbacks, stale caches, arm default mismatches, and weak baselines. Report hit caps; log audit before run.
3. Per-hardware modes: keep portable scalar reference and every hardware mode (AVX2, AVX-512, NEON, RVV, GPU) selectable via
   runtime feature detection or per-machine calibration — never flip global defaults from one CPU or delete modes that can win
   elsewhere. Expose env/flag overrides for A/Bs (scalar reference always selectable); on ties prefer wider instruction support.
4. Multi-machine testing: optimize current machine first; tuning another machine only adds/re-selects its modes without
   regressing the current one. Test via controlled SSH, store logs and independent baselines per machine (same AC/profile/memory
   rules apply).
5. Research/POC outcomes: each research/POC records its own outcome in the repo, inside that research/POC's directory (project
   convention in `900_project.md`, e.g. `_results/<research>/`) — every measured win, loss, and tie (what vs what, numbers,
   hardware, conditions, evidence, rules); large raw datasets and build output stay under `{MCSK_heavy_dev}/<project>/...` and are
   cited from the outcome; a single ticket may run many research/POCs, each with its own outcome. Read outcomes BEFORE designing
   new kernels/algorithms/scheduling, append immediately after every measurement.
```

---

## Memory #CSF_200_003:

**Title:** `past_tales/` — past versions without parallel source trees

**Tags:** history, past_tales, tales, versions, git, tags, comparison

```
ONE directory per project, always (never `project2/`). Retired/branched versions live in `past_tales/` at repo root:
  `past_tales/README.md`   catalogue: dir name, ref (tag/branch/commit/"artifact"), summary, retirement reason, checkout steps
  `past_tales/.gitignore`  `"tales/*" + "!tales/a__*"`
  `tales/b__<branch>` `c__<commit>` `t__<tag>`  git checkouts — NEVER committed
  `tales/a__<name>`                             non-git artifacts — committed
Clone git tales on demand (`git clone <url> past_tales/tales/t__<tag>; git -C … checkout <tag>`). Prefer tags; on logic branch,
tag last commit, add README entry, keep working in the SAME directory.
```

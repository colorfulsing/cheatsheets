# Patent & Licence Compliance Memories (features/patent, band 100–149)

## Memory #CSF_100_000:

**Title:** Licence and copyleft boundaries

**Tags:** licence, copyleft, gpl, agpl, lgpl, clean_room, legal

```
1. Never link, embed, or package copyleft code/assets (GPL/AGPL/LGPL) that bind the project's licence into shipped binaries.
   Copyleft tools are allowed strictly offline when outputs are unencumbered.
2. Never ship, redistribute, or build shipped artifacts from non-commercial/research-only code, models, or assets (offline
   evaluation/comparison only).
3. Prefer clean-room re-implementation of published algorithms over copying code; check licences and patents first.
4. Rules 1–2 bind what we ship or claim as ours; never host/redistribute third-party user-supplied inputs (users fetch from
   upstream and convert locally under the upstream licence).
```

---

## Memory #CSF_100_001:

**Title:** Permissive data and provenance manifests

**Tags:** data, training, datasets, provenance, manifest, memorisation, legal

```
1. Train/build shipped artifacts ONLY on public-domain or permissive data — never scraped, copyrighted, or research-only data;
   record per-file licence and provenance in each dataset manifest.
2. Provenance classes: A = clean documented permissive; B = undisclosed web/mixed (opt-in, flagged); C = known-restricted (never
   default, explicit user choice only). Every artifact carries a provenance manifest (licence, source + revision, data statement,
   class, notices).
3. User-local adaptation/learning defaults to "personal, user-local"; export/sharing offers a verbatim-memorisation check;
   shipped artifacts learn only from clean inputs.
```

---

## Memory #CSF_100_002:

**Title:** Patent landscape and design-around policy

**Tags:** patents, fto, design_around, clearance_list, legal

```
1. Replace any design reading on a known patent with our own better design (or a royalty-free open standard) — never ignore or
   silently ship it.
2. Maintain a project CLEARANCE LIST of patent-encumbered techniques never built without explicit user approval after counsel.
3. Document a patent check (landscape + targeted search) in every new algorithm design; "none found" is weak evidence — flag
   novel core mechanisms for a professional FTO search before commercial release.
```

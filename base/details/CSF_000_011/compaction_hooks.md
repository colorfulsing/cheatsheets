# Compaction hooks — automatic SCTX warning, LCTX after compaction, transcript archive

> Detail of memory **CSF_000_011** (`docs/memories/inner/000_cheatsheets.md`). Read only when asked to
> set up, change or debug these hooks. Project-agnostic: one user-level install serves every project;
> provider-agnostic archive layout (one session/chat subdirectory per session).

## What it does

| Moment | Hook event | Action |
|---|---|---|
| After every tool call and every user prompt | `PostToolUse`, `UserPromptSubmit` | Measures the session's context (the last main-chain reply's usage in the transcript: `input_tokens + cache_creation_input_tokens + cache_read_input_tokens`). When it crosses a warning level (70, 80, 85, 90, 95 % of the auto-compaction window; severity per level in the config: 70 / 80 normal, 85 high, 90 / 95 critical) it injects ONCE per level a text by severity — normal: "at the next safe checkpoint (the in-flight improvement fully applied) SCTX, then ask for /compact"; high: "finish the improvement in flight completely, then SCTX and ask for /compact, start nothing else"; critical: "stop now, finish only the edit in progress, SCTX immediately, ask for /compact". Re-arms when the context drops below the first level (after a compaction). |
| Right after any compaction | `SessionStart` with matcher `compact` | Injects: "re-read `docs/memories/MEMORIES.md` in full (read only), then LCTX, then continue where you left off" (a generic text when the file does not exist). |
| Right before any compaction (manual or auto) | `PreCompact` | Copies the transcript JSONL to `<archive_dir>/<session>/` (`archive_dir` = local `MCSK_transcript_archive` value) as `<timestamp>-<trigger>-<session>.jsonl`. Never blocks. |
| Right after any compaction | `PostCompact` | Writes the generated summary to `<archive_dir>/<session>/` as `<timestamp>-<session>.summary.md`. |

The workflow it enables: the warning arrives → the assistant finishes the current step, performs
SCTX (CSF_000_011) and asks the user to run `/compact` → the user runs it → the SessionStart hook
makes the assistant re-read the memories and LCTX → work continues. Auto-compaction stays on as the
safety net; if it fires first, the archive keeps the full pre-compaction transcript.

## Limits (from the Claude Code docs, checked 2026-11-01)

- A hook cannot make the model do anything or run `/compact`: hooks are commands; only
  `additionalContext` text reaches the model, and only the USER can run `/compact`.
- `PreCompact` can only block (exit 2) — never used here: blocking an auto compaction only postpones
  it and fails the request when the context is truly full. It cannot add text to the summary.
- `SessionStart` output is context, not an enforced command (the model is expected to follow it).
- The transcript file is written asynchronously: an archive copy may miss the last few entries.
- Transcripts are deleted after `cleanupPeriodDays` (default 30) — the archive keeps them.
- The context size includes cached input; the warning uses the last main-chain reply (subagent
  replies, `isSidechain`, are skipped).
- Right after a compaction no reply exists yet, so the last usage in the transcript is the
  pre-compaction one: the reader stops at the `compact_boundary` entry and measures nothing until
  the first new reply (without this, the first prompt after /compact got a false "81 %" warning —
  observed 2026-11-01).

## Install (per machine, once)

Requirements: `python3` (standard library only). Set `archive_dir` to the local `MCSK_transcript_archive` key's value
(provider-agnostic: Claude, DeepSeek, Roo Code, Zoo Code, … all write the same session/chat under
`{MCSK_transcript_archive}/{SESSION}/`; default `{MCSK_heavy_dev}/transcript_archive`).

1. Save the script below as `~/.claude/hooks/context_watch.py` and make it executable
   (`chmod +x ~/.claude/hooks/context_watch.py`).
2. Create `~/.claude/hooks/context_watch.conf` (JSON):
   ```json
   {
     "limit_tokens": 1000000,
     "warn_pct": [70, 80, 85, 90, 95],
     "severity": {"70": "normal", "80": "normal", "85": "high", "90": "critical", "95": "critical"},
     "archive_dir": "<value of MCSK_transcript_archive>",
     "memories_file": "docs/memories/MEMORIES.md"
   }
   ```
   `limit_tokens` is the auto-compaction window used when neither the env `CONTEXT_WATCH_LIMIT` nor
   the user settings' `modelSettings.<model>.autoCompactWindow` / `autoCompactWindow` set one (the
   window "tuned for the model" is not exposed; 1,000,000 matched Claude Opus 5.5 in 2026-11).
   Ensure the archive root exists (`mkdir -p` of the `MCSK_transcript_archive` directory); the script creates per-session subdirs.
3. Merge into `~/.claude/settings.json` (user scope: every project) — READ the file first and merge,
   never replace existing keys or hook arrays:
   ```json
   {
     "hooks": {
       "PostToolUse":      [{"hooks": [{"type": "command", "command": "~/.claude/hooks/context_watch.py", "timeout": 15}]}],
       "UserPromptSubmit": [{"hooks": [{"type": "command", "command": "~/.claude/hooks/context_watch.py", "timeout": 15}]}],
       "SessionStart":     [{"matcher": "compact", "hooks": [{"type": "command", "command": "~/.claude/hooks/context_watch.py", "timeout": 15}]}],
       "PreCompact":       [{"hooks": [{"type": "command", "command": "~/.claude/hooks/context_watch.py", "timeout": 120}]}],
       "PostCompact":      [{"hooks": [{"type": "command", "command": "~/.claude/hooks/context_watch.py", "timeout": 15}]}]
     }
   }
   ```
   Validate: `jq -e '.hooks.PostToolUse[].hooks[].command' ~/.claude/settings.json` (exit 0). A
   malformed settings.json silently disables every setting in it.
4. Pipe-test (no session needed; use a real transcript path from `~/.claude/projects/…/*.jsonl`):
   ```sh
   echo '{"hook_event_name":"PostToolUse","session_id":"t","transcript_path":"<path>","cwd":"<repo>"}' | ~/.claude/hooks/context_watch.py
   echo '{"hook_event_name":"SessionStart","source":"compact","session_id":"t","cwd":"<repo>"}' | ~/.claude/hooks/context_watch.py
   rm -f ~/.claude/hooks/state/t.json
   ```
   The first prints the warning JSON only when the context is above the first level.
5. Live check: after a tool call, `~/.claude/hooks/state/<session_id>.json` exists once a level was
   crossed, and the warning appears as hook context. A running session may pick up the new
   settings after a short delay (observed: a few tool calls in the VS Code extension); if it never
   does, open `/hooks` once or reload the editor.

Tuning: change `warn_pct` / `limit_tokens` in the conf; to compact earlier or later set
`autoCompactWindow` (100k–1M; `/autocompact`); to disable the warning remove the PostToolUse /
UserPromptSubmit entries. State per session: `~/.claude/hooks/state/<session_id>.json`.

## The script (`~/.claude/hooks/context_watch.py`)

```python
#!/usr/bin/env python3
"""Context watch for Claude Code (project-agnostic; documented in a project's
docs/memories/details/CSF_000_011/compaction_hooks.md).

One script for five hook events (it reads the event from the hook JSON on stdin):
  PostToolUse / UserPromptSubmit  measure the session's context (the last main-chain reply's
                                  usage in the transcript) and, once per threshold crossing,
                                  inject: "perform SCTX at the next checkpoint, then ask the
                                  user to run /compact".
  SessionStart (source compact)   inject: "re-read MEMORIES.md (read-only), LCTX, continue".
  PreCompact                      archive the transcript (copy) before any compaction.
  PostCompact                     archive the generated compaction summary.
It never blocks anything and always exits 0 (a failure is reported on stderr only).

Config: ~/.claude/hooks/context_watch.conf (JSON, optional):
  {"limit_tokens": 1000000, "warn_pct": [70, 80, 85, 90, 95], "archive_dir": "<value of MCSK_transcript_archive>",
   "memories_file": "docs/memories/MEMORIES.md"}
The limit is taken, in order, from the env CONTEXT_WATCH_LIMIT, the user settings'
modelSettings.<model>.autoCompactWindow / autoCompactWindow, then the config.
"""
import json
import os
import shutil
import sys
import time

HOME = os.path.expanduser("~")
CONF = os.path.join(HOME, ".claude", "hooks", "context_watch.conf")
STATE_DIR = os.path.join(HOME, ".claude", "hooks", "state")
DEFAULTS = {"limit_tokens": 1_000_000, "warn_pct": [70, 80, 85, 90, 95], "severity": {"70": "normal", "80": "normal", "85": "high", "90": "critical", "95": "critical"}, "archive_dir": "", "memories_file": "docs/memories/MEMORIES.md"}
TAIL_BYTES = 8 << 20  # the last replies are near the end of the transcript


def load_json(path, default):
    try:
        with open(path) as f:
            return json.load(f)
    except (OSError, ValueError):
        return default


def config():
    c = dict(DEFAULTS)
    c.update(load_json(CONF, {}))
    return c


def last_usage(transcript):
    """(context tokens, model) of the last main-chain assistant reply, or (None, None)."""
    try:
        size = os.path.getsize(transcript)
        with open(transcript, "rb") as f:
            f.seek(max(0, size - TAIL_BYTES))
            lines = f.read().split(b"\n")
    except OSError:
        return None, None
    for raw in reversed(lines):
        try:
            m = json.loads(raw)
        except ValueError:
            continue
        if m.get("subtype") == "compact_boundary":
            return None, None  # no reply since the last compaction: older usage is stale
        msg = m.get("message")
        if m.get("type") != "assistant" or m.get("isSidechain") or not isinstance(msg, dict):
            continue
        u = msg.get("usage")
        if not u:
            continue
        tokens = u.get("input_tokens", 0) + u.get("cache_creation_input_tokens", 0) + u.get("cache_read_input_tokens", 0)
        return tokens, msg.get("model")
    return None, None


def limit_for(model, c):
    env = os.environ.get("CONTEXT_WATCH_LIMIT")
    if env and env.isdigit():
        return int(env)
    s = load_json(os.path.join(HOME, ".claude", "settings.json"), {})
    per = (s.get("modelSettings") or {}).get(model or "", {}).get("autoCompactWindow")
    for v in (per, s.get("autoCompactWindow")):
        if isinstance(v, int):
            return v
    return int(c["limit_tokens"])


def state_path(session):
    os.makedirs(STATE_DIR, exist_ok=True)
    return os.path.join(STATE_DIR, f"{session}.json")


def emit(event, text):
    print(json.dumps({"hookSpecificOutput": {"hookEventName": event, "additionalContext": text}}))


def watch(event, data, c):
    tokens, model = last_usage(data.get("transcript_path", ""))
    if tokens is None:
        return
    limit = limit_for(model, c)
    pct = 100 * tokens / limit
    sp = state_path(data.get("session_id", "unknown"))
    st = load_json(sp, {"warned": 0})
    levels = sorted(c["warn_pct"])
    if pct < levels[0]:  # below the first threshold (e.g. after a compaction): re-arm
        if st.get("warned"):
            json.dump({"warned": 0}, open(sp, "w"))
        return
    reached = max(p for p in levels if pct >= p)
    if reached <= st.get("warned", 0):
        return
    json.dump({"warned": reached}, open(sp, "w"))
    sev = (c.get("severity") or {}).get(str(reached), "normal")
    where = f"this session's context is at {tokens:,} tokens ({pct:.0f} % of the {limit:,}-token auto-compaction window; warning level {reached} %)"
    if sev == "critical":
        text = f"CRITICAL — CONTEXT WATCH: {where}. Stop now: start nothing new, finish only the edit in progress so no change is left half applied, then perform SCTX (save context, memory CSF_000_011) IMMEDIATELY and ask the user to run /compact."
    elif sev == "high":
        text = f"HIGH IMPORTANCE — CONTEXT WATCH: {where}. Finish the improvement in flight completely (every path it applies to — never half applied), then perform SCTX (save context, memory CSF_000_011) and ask the user to run /compact. Do not start anything else."
    else:
        text = f"CONTEXT WATCH: {where}. At the next safe checkpoint (the improvement in flight fully applied — never half applied), pause the current work and perform SCTX (save context, memory CSF_000_011), then ask the user to run /compact. Do not start new long tasks before that."
    emit(event, text)


def after_compact(data, c):
    sp = state_path(data.get("session_id", "unknown"))
    json.dump({"warned": 0}, open(sp, "w"))
    mem = os.path.join(data.get("cwd", "."), c["memories_file"])
    if os.path.exists(mem):
        text = f"CONTEXT WATCH: a context compaction just happened. Re-read {c['memories_file']} in full and follow its loading protocol (read only: do not create or update memories), then perform LCTX (load context, memory CSF_000_011), then continue where you left off if you were in the middle of something."
    else:
        text = "CONTEXT WATCH: a context compaction just happened. Re-read the project's memory / instruction files (read only), restore your saved context if the project defines how, then continue where you left off."
    emit("SessionStart", text)


def archive(event, data, c):
    if not c.get("archive_dir"):
        print("context_watch: archive_dir (MCSK_transcript_archive) is not configured; skipping archive", file=sys.stderr)
        return
    stamp = time.strftime("%Y%m%d-%H%M%S")
    session = data.get("session_id", "unknown")
    d = os.path.join(os.path.expanduser(c["archive_dir"]), session)  # {MCSK_transcript_archive}/{SESSION}/
    os.makedirs(d, exist_ok=True)
    if event == "PreCompact":
        src = os.path.expanduser(data.get("transcript_path", ""))
        if os.path.isfile(src):
            shutil.copy2(src, os.path.join(d, f"{stamp}-{data.get('trigger', 'unknown')}-{session}.jsonl"))
    elif data.get("compact_summary"):
        with open(os.path.join(d, f"{stamp}-{session}.summary.md"), "w") as f:
            f.write(data["compact_summary"])


def main():
    data = json.load(sys.stdin)
    event = data.get("hook_event_name", "")
    c = config()
    if event in ("PostToolUse", "UserPromptSubmit"):
        watch(event, data, c)
    elif event == "SessionStart" and data.get("source") == "compact":
        after_compact(data, c)
    elif event in ("PreCompact", "PostCompact"):
        archive(event, data, c)


if __name__ == "__main__":
    try:
        main()
    except Exception as e:  # never block or break the session
        print(f"context_watch: {e}", file=sys.stderr)
    sys.exit(0)
```

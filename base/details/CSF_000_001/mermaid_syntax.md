# Mermaid Diagram Syntax Guide

> **Memory Reference:** CSF_000_001  
> **Last Updated:** 2026-03-16

This document provides detailed examples and explanations for Mermaid diagram syntax rules in flow documentation.

---

## Function Call Syntax

### ❌ WRONG (omits parentheses)

```mermaid
flowchart TD
    A --> B[Item::open]
    B --> C[route_items]
```

**Problem:** Loses semantic meaning - unclear if these are function calls or just labels.

### ❌ WRONG (unescaped parentheses)

```mermaid
flowchart TD
    A --> B[Item::open(base, id)]
    B --> C[route_items()]
```

**Problem:** Mermaid parser interprets parentheses as syntax, causing rendering errors.

### ✅ CORRECT (escaped with double quotes)

```mermaid
flowchart TD
    A --> B["Item::open(base, id)"]
    B --> C["route_items()"]
```

**Why:** Double quotes tell Mermaid to treat entire content as literal text, preserving parentheses.

---

## SQL Statements

### ❌ WRONG

```mermaid
flowchart TD
    A --> B[UPDATE items SET x = MAX(0, y)]
```

**Problem:** `MAX(0, y)` contains parentheses that break parsing.

### ✅ CORRECT

```mermaid
flowchart TD
    A --> B["UPDATE items SET x = MAX(0, y)"]
```

---

## Multi-line Nodes with `<br/>`

### ✅ CORRECT

```mermaid
flowchart TD
    A --> B["thread_save_all_items(tid)<br/>Save vars for outputs + events"]
    B --> C["thread_build_result(tid)"]
```

**Rule:** If ANY line contains parentheses, wrap entire node text in quotes.

---

## Complete Example

```mermaid
flowchart TD
    START["PidLock::acquire()"] --> CHECK{File exists?}
    CHECK -->|Yes| SQL["UPDATE items SET status = Ready"]
    CHECK -->|No| CALL["workflow.route_items()"]
    CALL --> DONE["apply_stats_delta()"]
```

---

## Escaping Rules Summary

1. **Any node containing parentheses** → wrap entire text in double quotes
2. **Function calls** → always include `()` and wrap in quotes
3. **SQL statements** → wrap in quotes if they contain parentheses or special chars
4. **Multi-line with `<br/>`** → wrap in quotes if any line has parentheses

---

## Rationale

**For Humans:**
- Parentheses indicate function calls vs. properties/labels
- Complete signatures aid understanding of parameter flow
- Consistent syntax reduces cognitive load

**For AI:**
- Function signatures are critical for code generation
- Parentheses signal callable vs. data structures
- Proper escaping prevents hallucination of broken syntax

**For Mermaid Parser:**
- Unescaped parentheses are interpreted as grouping/nesting syntax
- Double quotes force literal interpretation
- Prevents rendering failures and diagram corruption

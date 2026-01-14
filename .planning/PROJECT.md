# llm-discover

## What This Is

An LLM-native file discovery tool that provides deterministic, structured fuzzy search. Replaces `fd`/`fzf` workflows for AI agents with stable ordering and JSON output designed for machine consumption.

## Core Value

**Determinism above all** — same inputs always yield identical ordered results. LLMs cannot work with tools that return different outputs on identical runs.

## Requirements

### Validated

(None yet — ship to validate)

### Active

- [ ] Fuzzy file search with deterministic scoring
- [ ] CLI: `--root <DIR> --query <STRING> [--glob <GLOB>]... [--limit <N>] [--json]`
- [ ] JSON output with `execution_id`, `results` (path, score, reason)
- [ ] Stable sort by `(score desc, path asc)`
- [ ] Respect .gitignore via `ignore` crate
- [ ] Execution logging to `execution_log.db`

### Out of Scope

- Windows support — Linux only for v1 (POSIX paths only)
- Integration with OdinCode tool mapper — future phase
- AST-aware search — that's `llm-ast-search` (separate tool)
- Regex search — that's `llm-search` (separate tool)

## Context

Part of a larger LLM-native toolset vision documented in `docs/`. The full suite includes `llm-search` (ripgrep replacement), `llm-ast-search` (ast-grep replacement), `llm-transform` (sed/awk replacement), and `llm-discover` (this tool).

A Cargo.toml was started but this is otherwise greenfield.

Specs reference:
- `docs/LLM_NATIVE_TOOLING_IDEAS.md` — full tool specs
- `docs/PLAN_LLM_NATIVE_TOOLSET_SCOPING.md` — build order and scaffolding notes

Recommended Rust crates: `ignore`, `skim`, `serde`, `serde_json`, `uuid`.

## Constraints

- **Platform**: Linux only — POSIX file paths, no UTF-16 edge cases in v1
- **Language**: Rust — matches Magellan/Splice/OdinCode ecosystem
- **Determinism**: Non-negotiable — stable ordering required for LLM grounding

## Key Decisions

| Decision | Rationale | Outcome |
|----------|-----------|---------|
| Standalone crate | Focus on shipping one tool first vs. multi-crate workspace complexity | — Pending |
| Include execution logging | LLMs need to query past runs via execution_id after compaction | — Pending |
| Linux-only for v1 | Avoid Windows path normalization complexity until tool proves useful | — Pending |

---
*Last updated: 2026-01-14 after initialization*

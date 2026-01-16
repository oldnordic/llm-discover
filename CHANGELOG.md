# Changelog

All notable changes to llm-discover will be documented in this file.

## [1.1.0] - 2026-01-16

### Added
- SQLite results persistence - match results stored in `results` table when using --json flag
- Path normalization - all output paths use forward slashes regardless of platform
- JSON Schema output - `--json-schema`/`-s` flag for programmatic schema discovery
- Version display now correctly shows 1.1.0 (was hardcoded to 0.1.0)

### Actually Tested (Live 2026-01-16)
- `--version`: Displays "llm-discover 1.1.0"
- Basic search: `llm-discover -q lib --limit 5` returns results
- Glob filtering: `llm-discover -q cargo --glob '*.toml'` returns `./Cargo.toml`
- JSON output: Valid JSON with execution_id, query, root, limit, total_matches, results
- JSON schema: Valid JSON Schema Draft-07 output
- SQLite persistence: `execution_log.db` contains executions and results tables
- Path normalization: All paths stored in DB use forward slashes (verified on Linux)

### Not Tested
- Windows path normalization (backslash conversion)
- Performance benchmarks (numbers below from development testing)
- Integration tests (not run live)
- Large file trees (>1000 files)
- Symlinks, permissions, non-ASCII filenames

### Performance (From Development Testing)
- Baseline (v1.0): Small 8μs, Medium 176μs, Large 2ms
- With persistence (v1.1): Small 41μs, Medium 376μs, Large 2ms

## [1.0.0] - 2026-01-15

### Added
- Initial release with deterministic fuzzy file search
- JSON output with execution_id tracking
- SQLite execution logging (executions table)
- Glob pattern filtering

# Changelog

All notable changes to llm-discover will be documented in this file.

## [1.1.0] - 2026-01-16

### Added
- SQLite results persistence - match results now stored in `results` table when using --json flag
  - Individual match records with path, score, and reason
  - Foreign key relationship to executions table
  - Enables historical queries and audit trail
- Path normalization - all output paths use forward slashes regardless of platform
  - Consistent cross-platform output for JSON, plain text, and SQLite
  - Windows backslashes converted to forward slashes
  - Improves LLM consumption with predictable paths
- JSON Schema output - `--json-schema`/`-s` flag for programmatic schema discovery
  - JSON Schema Draft-07 compliant output
  - Enables LLMs to understand output structure without parsing documentation
  - Useful for tool integration and type validation
- Integration tests for v1.1 features
  - End-to-end tests for JSON output with results persistence
  - Schema validation tests ensuring documentation matches implementation
- Performance benchmarks validating SQLite overhead
  - Baseline (v1.0): Small 8μs, Medium 176μs, Large 2ms
  - With persistence (v1.1): Small 41μs, Medium 376μs, Large 2ms
  - Overhead acceptable for historical query benefit

### Changed
- Documentation updated (README.md, MANUAL.md) for v1.1 features
- Cross-platform path behavior documented with honest testing scope
- All tests passing (29 lib tests + 6 main tests + 5 doc tests = 40 total)

### Performance
- v1.0 baseline: Small 8μs, Medium 176μs, Large 2ms
- v1.1 with persistence: Small 41μs, Medium 376μs, Large 2ms
- SQLite overhead: ~2x for medium/large datasets (acceptable)
- Absolute performance remains excellent for programmatic use

## [1.0.0] - 2026-01-15

### Added
- Initial release with deterministic fuzzy file search
- JSON output with execution_id tracking
- SQLite execution logging (executions table)
- Glob pattern filtering
- Comprehensive test suite

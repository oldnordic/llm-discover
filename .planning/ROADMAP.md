# Roadmap: llm-discover

## Milestones

- ✅ **v1.0 MVP** - Phases 1-8 (shipped 2026-01-15)
- 🚧 **v1.1 Completeness** - Phases 9-16 (in progress)

## Overview

Build an LLM-native file discovery tool that provides deterministic, structured fuzzy search. Starting from project scaffolding through to validation, each phase delivers a complete, verifiable capability. The tool will replace `fd`/`fzf` workflows for AI agents with stable ordering and JSON output designed for machine consumption.

## Domain Expertise

None

## Phases

<details>
<summary>✅ v1.0 MVP (Phases 1-8) - SHIPPED 2026-01-15</summary>

- [x] **Phase 1: Foundation** - Project setup, CLI scaffolding, basic file walking with ignore crate
- [x] **Phase 2: Fuzzy Matching** - Integrate skim crate, implement deterministic scoring
- [x] **Phase 3: Structured Output** - JSON serialization, execution_id generation with UUID
- [x] **Phase 4: Execution Logging** - SQLite integration, execution_log.db schema
- [x] **Phase 5: Determinism Hardening** - Stable sorting, edge cases, comprehensive tests
- [x] **Phase 6: CLI Polish** - --help, error messages, glob patterns, limit handling
- [x] **Phase 7: Integration Prep** - Clean API surface, library vs binary separation
- [x] **Phase 8: Validation** - End-to-end tests, determinism verification suite

</details>

- [ ] **Phase 9: SQLite Results** - Persist match results and scores to database
- [ ] **Phase 10: Path Normalization** - Cross-platform path handling
- [ ] **Phase 11: JSON Schema** - Dynamic schema discovery flag
- [ ] **Phase 12: Documentation Updates** - Update docs for new features
- [ ] **Phase 13: Cross-Platform Testing** - Verify Windows/macOS path handling
- [ ] **Phase 14: Integration Testing** - End-to-end with new features
- [ ] **Phase 15: Performance Validation** - Ensure no regression
- [ ] **Phase 16: Release Preparation** - Version bump, changelog, tag

## Phase Details

### Phase 1: Foundation
**Goal**: Project scaffolding with CLI and basic file walking
**Depends on**: Nothing (first phase)
**Research**: Complete
**Plans**: 2 plans

Plans:
- [x] 01-02: CLI argument structure with clap derive
- [x] 01-03: Basic file walking with ignore crate (no scoring yet)

### Phase 2: Fuzzy Matching
**Goal**: Deterministic fuzzy scoring using skim
**Depends on**: Phase 1
**Research**: Complete
**Plans**: 4 plans

Plans:
- [x] 02-01: Integrate skim crate for fuzzy matching
- [x] 02-02: Implement scoring algorithm with stable output
- [x] 02-03: Add match reason categorization (filename, path, extension)
- [x] 02-04: Unit tests for scoring determinism

### Phase 3: Structured Output
**Goal**: JSON output format with execution_id
**Depends on**: Phase 2
**Research**: Complete
**Plans**: 3 plans

Plans:
- [x] 03-01: Define output structs (ExecutionOutput, MatchResult)
- [x] 03-02: UUID generation for execution_id
- [x] 03-03: JSON serialization with --json flag

### Phase 4: Execution Logging
**Goal**: SQLite integration for execution history
**Depends on**: Phase 3
**Research**: Complete
**Plans**: 4 plans

Plans:
- [x] 04-01: Add rusqlite dependency
- [x] 04-02: Define execution_log.db schema
- [x] 04-03: Implement logging API
- [x] 04-04: Log every execution with timestamp and args

### Phase 5: Determinism Hardening
**Goal**: Ensure stable, reproducible output
**Depends on**: Phase 4
**Research**: Complete
**Plans**: 5 plans

Plans:
- [x] 05-01: Stable sort by (score desc, path asc)
- [x] 05-02: Handle file system edge cases (symlinks, permissions)
- [x] 05-03: UTF-8 path handling verification
- [x] 05-04: Determinism test suite (same inputs = same outputs)
- [x] 05-05: Performance baseline testing

### Phase 6: CLI Polish
**Goal**: Complete CLI with help and error messages
**Depends on**: Phase 5
**Research**: Complete
**Plans**: 3 plans

Plans:
- [x] 06-01: Implement --glob patterns (multiple, with .gitignore respect)
- [x] 06-02: Implement --limit with proper sorting interaction
- [x] 06-03: Error messages and --help documentation

### Phase 7: Integration Prep
**Goal**: Clean API for future OdinCode integration
**Depends on**: Phase 6
**Research**: Complete
**Plans**: 2 plans

Plans:
- [x] 07-01: Separate library crate from binary
- [x] 07-02: Public API documentation (rustdoc)

### Phase 8: Validation
**Goal**: End-to-end validation and test coverage
**Depends on**: Phase 7
**Research**: Complete
**Plans**: 3 plans

Plans:
- [x] 08-01: Integration tests with real file trees
- [x] 08-02: Cross-run determinism verification
- [x] 08-03: Performance benchmarks vs fd/fzf

---

## 🚧 v1.1 Completeness (In Progress)

**Milestone Goal:** Add features discovered during post-validation testing - results persistence, cross-platform paths, and JSON schema discovery.

### Phase 9: SQLite Results
**Goal**: Persist match results and scores to database for historical queries
**Depends on**: Phase 8
**Research**: Unlikely (extends existing SQLite schema)
**Plans**: TBD

Plans:
- [ ] 09-01: Add results table schema
- [ ] 09-02: Persist results on each execution
- [ ] 09-03: Query API for historical results

### Phase 10: Path Normalization
**Goal**: Cross-platform path handling (Windows \ to /)
**Depends on**: Phase 9
**Research**: Unlikely (std::path::MAIN_SEPARATOR)
**Plans**: TBD

Plans:
- [ ] 10-01: Implement path normalization function
- [ ] 10-02: Apply normalization to all output paths

### Phase 11: JSON Schema
**Goal**: Add --json-schema flag for dynamic schema discovery
**Depends on**: Phase 10
**Research**: Unlikely (static JSON schema)
**Plans**: TBD

Plans:
- [ ] 11-01: Define JSON schema for output
- [ ] 11-02: Add --json-schema CLI flag

### Phase 12: Documentation Updates
**Goal**: Update README, MANUAL, and rustdoc for new features
**Depends on**: Phase 11
**Research**: Unlikely
**Plans**: TBD

Plans:
- [ ] 12-01: Update README.md with new features
- [ ] 12-02: Update MANUAL.md with schema and persistence docs

### Phase 13: Cross-Platform Testing
**Goal**: Verify Windows/macOS path handling works correctly
**Depends on**: Phase 12
**Research**: Likely (no Windows/macOS access)
**Research topics**: Windows path edge cases, macOS behavior
**Plans**: TBD

Plans:
- [ ] 13-01: Add cross-platform path tests
- [ ] 13-02: Document platform-specific behavior

### Phase 14: Integration Testing
**Goal**: End-to-end testing with all new features
**Depends on**: Phase 13
**Research**: Unlikely
**Plans**: TBD

Plans:
- [ ] 14-01: Integration tests for SQLite results
- [ ] 14-02: Integration tests for --json-schema

### Phase 15: Performance Validation
**Goal**: Ensure no performance regression from SQLite writes
**Depends on**: Phase 14
**Research**: Unlikely
**Plans**: TBD

Plans:
- [ ] 15-01: Benchmark with results persistence
- [ ] 15-02: Compare to v1.0 baseline

### Phase 16: Release Preparation
**Goal**: Version bump, changelog, and release tag
**Depends on**: Phase 15
**Research**: Unlikely
**Plans**: TBD

Plans:
- [ ] 16-01: Update Cargo.toml version to 1.1.0
- [ ] 16-02: Write CHANGELOG.md
- [ ] 16-03: Create git tag

## Progress

| Phase | Milestone | Plans Complete | Status | Completed |
|-------|-----------|----------------|--------|-----------|
| 1. Foundation | v1.0 | 2/2 | **Complete** | 2026-01-15 |
| 2. Fuzzy Matching | v1.0 | 4/4 | **Complete** | 2026-01-15 |
| 3. Structured Output | v1.0 | 3/3 | **Complete** | 2026-01-15 |
| 4. Execution Logging | v1.0 | 4/4 | **Complete** | 2026-01-15 |
| 5. Determinism Hardening | v1.0 | 5/5 | **Complete** | 2026-01-15 |
| 6. CLI Polish | v1.0 | 3/3 | **Complete** | 2026-01-15 |
| 7. Integration Prep | v1.0 | 2/2 | **Complete** | 2026-01-15 |
| 8. Validation | v1.0 | 3/3 | **Complete** | 2026-01-15 |
| 9. SQLite Results | v1.1 | 0/3 | Not started | - |
| 10. Path Normalization | v1.1 | 0/2 | Not started | - |
| 11. JSON Schema | v1.1 | 0/2 | Not started | - |
| 12. Documentation Updates | v1.1 | 0/2 | Not started | - |
| 13. Cross-Platform Testing | v1.1 | 0/2 | Not started | - |
| 14. Integration Testing | v1.1 | 0/2 | Not started | - |
| 15. Performance Validation | v1.1 | 0/2 | Not started | - |
| 16. Release Preparation | v1.1 | 0/3 | Not started | - |

**v1.0 MVP: 26/26 plans complete**
**v1.1 Completeness: 0/18 plans — Ready to plan**

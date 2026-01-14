# Roadmap: llm-discover

## Overview

Build an LLM-native file discovery tool that provides deterministic, structured fuzzy search. Starting from project scaffolding through to validation, each phase delivers a complete, verifiable capability. The tool will replace `fd`/`fzf` workflows for AI agents with stable ordering and JSON output designed for machine consumption.

## Domain Expertise

None

## Phases

- [ ] **Phase 1: Foundation** - Project setup, CLI scaffolding, basic file walking with ignore crate
- [ ] **Phase 2: Fuzzy Matching** - Integrate skim crate, implement deterministic scoring
- [ ] **Phase 3: Structured Output** - JSON serialization, execution_id generation with UUID
- [ ] **Phase 4: Execution Logging** - SQLite integration, execution_log.db schema
- [ ] **Phase 5: Determinism Hardening** - Stable sorting, edge cases, comprehensive tests
- [ ] **Phase 6: CLI Polish** - --help, error messages, glob patterns, limit handling
- [ ] **Phase 7: Integration Prep** - Clean API surface, library vs binary separation
- [ ] **Phase 8: Validation** - End-to-end tests, determinism verification suite

## Phase Details

### Phase 1: Foundation
**Goal**: Project scaffolding with CLI and basic file walking
**Depends on**: Nothing (first phase)
**Research**: Unlikely (standard Rust project setup, established patterns)
**Plans**: 3 plans

Plans:
- [ ] 01-01: Cargo.toml with dependencies (clap, ignore, serde, skim, uuid)
- [ ] 01-02: CLI argument structure with clap derive
- [ ] 01-03: Basic file walking with ignore crate (no scoring yet)

### Phase 2: Fuzzy Matching
**Goal**: Deterministic fuzzy scoring using skim
**Depends on**: Phase 1
**Research**: Likely (skim crate API and deterministic configuration)
**Research topics**: skim API, fuzzy matcher configuration, ensuring deterministic output
**Plans**: 4 plans

Plans:
- [ ] 02-01: Integrate skim crate for fuzzy matching
- [ ] 02-02: Implement scoring algorithm with stable output
- [ ] 02-03: Add match reason categorization (filename, path, extension)
- [ ] 02-04: Unit tests for scoring determinism

### Phase 3: Structured Output
**Goal**: JSON output format with execution_id
**Depends on**: Phase 2
**Research**: Unlikely (standard serde/serde_json patterns)
**Plans**: 3 plans

Plans:
- [ ] 03-01: Define output structs (ExecutionOutput, MatchResult)
- [ ] 03-02: UUID generation for execution_id
- [ ] 03-03: JSON serialization with --json flag

### Phase 4: Execution Logging
**Goal**: SQLite integration for execution history
**Depends on**: Phase 3
**Research**: Likely (SQLite schema design for execution logs)
**Research topics**: Rust SQLite crates (rusqlite), execution_log.db schema from docs
**Plans**: 4 plans

Plans:
- [ ] 04-01: Add rusqlite dependency
- [ ] 04-02: Define execution_log.db schema
- [ ] 04-03: Implement logging API
- [ ] 04-04: Log every execution with timestamp and args

### Phase 5: Determinism Hardening
**Goal**: Ensure stable, reproducible output
**Depends on**: Phase 4
**Research**: Unlikely (internal testing and sorting logic)
**Plans**: 5 plans

Plans:
- [ ] 05-01: Stable sort by (score desc, path asc)
- [ ] 05-02: Handle file system edge cases (symlinks, permissions)
- [ ] 05-03: UTF-8 path handling verification
- [ ] 05-04: Determinism test suite (same inputs = same outputs)
- [ ] 05-05: Performance baseline testing

### Phase 6: CLI Polish
**Goal**: Complete CLI with help and error messages
**Depends on**: Phase 5
**Research**: Unlikely (standard CLI UX patterns)
**Plans**: 3 plans

Plans:
- [ ] 06-01: Implement --glob patterns (multiple, with .gitignore respect)
- [ ] 06-02: Implement --limit with proper sorting interaction
- [ ] 06-03: Error messages and --help documentation

### Phase 7: Integration Prep
**Goal**: Clean API for future OdinCode integration
**Depends on**: Phase 6
**Research**: Unlikely (API design patterns from existing tools)
**Plans**: 2 plans

Plans:
- [ ] 07-01: Separate library crate from binary
- [ ] 07-02: Public API documentation (rustdoc)

### Phase 8: Validation
**Goal**: End-to-end validation and test coverage
**Depends on**: Phase 7
**Research**: Unlikely (testing patterns established)
**Plans**: 3 plans

Plans:
- [ ] 08-01: Integration tests with real file trees
- [ ] 08-02: Cross-run determinism verification
- [ ] 08-03: Performance benchmarks vs fd/fzf

## Progress

| Phase | Plans Complete | Status | Completed |
|-------|----------------|--------|-----------|
| 1. Foundation | 0/3 | Not started | - |
| 2. Fuzzy Matching | 0/4 | Not started | - |
| 3. Structured Output | 0/3 | Not started | - |
| 4. Execution Logging | 0/4 | Not started | - |
| 5. Determinism Hardening | 0/5 | Not started | - |
| 6. CLI Polish | 0/3 | Not started | - |
| 7. Integration Prep | 0/2 | Not started | - |
| 8. Validation | 0/3 | Not started | - |

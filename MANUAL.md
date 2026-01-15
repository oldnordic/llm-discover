# llm-discover Manual

Detailed reference based on actual testing.

## Command Reference

```
llm-discover [OPTIONS] --query <QUERY>
```

## Options

### `-q, --query <QUERY>` (required)

Fuzzy search query. Matches against file paths.

**Tested with:**
- `main` - found `main.rs`
- `lib` - found `lib.rs`
- `plan` - found PLAN.md files
- `rs` - found .rs files

### `-r, --root <DIR>` (default: `.`)

Directory to search.

**Tested with:**
- `.` (current directory)
- `./src`
- `./.planning`

### `-g, --glob <GLOB>`

Filter by glob pattern. Can be specified multiple times (untested).

**Tested with:**
- `*.rs` - only Rust files
- `*.md` - only Markdown files

**NOT tested:** Multiple glob patterns at once.

### `-l, --limit <NUM>` (default: 20)

Maximum results to return.

**Tested with:** `--limit 5`, `--limit 10`

### `-j, --json`

Output as JSON instead of plain text.

**Tested output structure:**
```json
{
  "execution_id": "<uuid>",
  "query": "<your query>",
  "root": "<search root>",
  "limit": <number>,
  "total_matches": <count>,
  "results": [
    {
      "path": "./path/to/file",  // Always uses forward slashes
      "score": <number>,
      "reason": "filename|path|extension"
    }
  ]
}
```

### `-s, --json-schema`

Output JSON Schema describing the JSON output format. Useful for LLMs and tools to programmatically understand the structure.

**Tested with:**
- `llm-discover --json-schema` - outputs valid JSON Schema (Draft-07)
- `llm-discover -s` - short form works

The schema describes `ExecutionOutput` and `MatchResult` structures.

## Behavior

### What Happens When You Run It

1. Walks directory tree (respects `.gitignore`)
2. Filters files by `--glob` patterns if provided
3. Fuzzy matches all file paths against query
4. Sorts by score (highest first), then alphabetically
5. Returns top N results

## Path Normalization

All file paths in output are normalized to use forward slashes (`/`), regardless of host platform.

**Applies to:**
- JSON output (`path` field)
- Plain text output
- SQLite storage (`results.path` column)

**Purpose:** Cross-platform consistency for LLM consumption and querying.

**Implementation:**
- Uses `String::replace('\\', "/")` - simple character substitution
- Runs on output paths only (after scoring)
- Does not affect file system operations

### Platform Behavior

**Linux:**
- Input paths from filesystem use `/`
- normalize_path() passes through unchanged
- Output uses `/` (native format)

**Windows:**
- Input paths from filesystem use `\`
- normalize_path() converts to `/`
- Output uses `/` (normalized for cross-platform consistency)

**macOS:**
- Same behavior as Linux (native `/`)
- No conversion needed

**Why String Replacement:**
- Simple, deterministic, zero dependencies
- Works on any platform (the character replacement is platform-agnostic)
- Does not rely on std::path::MainSeparator which varies by platform

**Tested:** Paths on Linux use forward slashes. Windows behavior inferred from deterministic string replacement implementation.

### Test Verification

```bash
$ cargo test normalize_path -- --nocapture

running 4 tests
test lib::tests::test_normalize_path_empty ... ok
test lib::tests::test_normalize_path_forward_slash ... ok
test lib::tests::test_normalize_path_backslash ... ok
test lib::tests::test_normalize_path_mixed_separators ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured
```

The `test_normalize_path_backslash` test uses backslash string literals on Linux, confirming the conversion logic without requiring a Windows host.

### Determinism

**Tested:** Ran `llm-discover -q main -r ./src` three times. Output was identical.

### Performance

**Measured on actual runs:**
- `./src` (2 files): ~3ms
- `./.planning` (~50 files): ~4ms

### File Exclusions

The tool respects `.gitignore`. If no `.gitignore` exists, everything is searched.

**Tested:** Added `.gitignore` with `target/` and `execution_log.db`. Re-ran query. `target/` files no longer appeared.

## Execution Logging

Creates `execution_log.db` in the working directory.

**Verified contents:**
```sql
SELECT execution_id, query, root, "limit", total_matches, datetime(timestamp, 'unixepoch')
FROM executions
```

**NOT tested:**
- Concurrent writes
- Database corruption handling
- Long-term usage

## Results Persistence

When `--json` is set, individual match results are stored in the `results` table:

```sql
CREATE TABLE results (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    execution_id TEXT NOT NULL,
    path TEXT NOT NULL,
    score INTEGER NOT NULL,
    reason TEXT NOT NULL,
    FOREIGN KEY (execution_id) REFERENCES executions(execution_id) ON DELETE CASCADE
);
```

**Query examples:**
```sql
-- All results for an execution
SELECT path, score, reason FROM results WHERE execution_id = '<uuid>';

-- Historical searches for similar files
SELECT path, MAX(score) as best_score FROM results GROUP BY path ORDER BY best_score DESC;
```

**Note:** Results are ONLY persisted when `--json` flag is set.

## Exit Codes

**NOT tested.** Check with `echo $?` after running.

## Error Messages

**Seen in testing:**
- `Error: Root directory '...' does not exist`
- `Warning: Invalid glob pattern '...'`

## Library Usage

The tool installs a library crate `llm_discover`. Functions:

```rust
use llm_discover::score_paths;

let paths = vec!["./src/main.rs".to_string()];
let results = score_paths(paths, "main", 10);
```

**NOT tested:** Actually using this from another Rust project.

## Limitations (Based on Actual Testing)

1. No built-in excludes without `.gitignore`
2. Database written to working directory (not `~/.local/share` or similar)
3. Path normalization tested on Linux only; Windows inferred
4. Only tested with ASCII filenames
5. Performance data only for small directories

## Uncharted Territory

Things that exist in the code but I didn't test:

- Symlink handling
- UTF-8 path validation
- Error recovery
- Large file tree performance (>1000 files)
- Multiple `--glob` patterns
- The `MatchReason` enum beyond basic cases

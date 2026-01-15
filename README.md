# llm-discover

A file search tool with fuzzy matching. Designed for programmatic use by AI agents and LLMs.

**What I actually tested:** Linux only, small to medium directories (~100-1000 files).

## Installation

```bash
cargo build --release
cp target/release/llm-discover ~/.local/bin/
```

## Usage

```
llm-discover -q <query> [-r <dir>] [--glob <pattern>] [--limit <n>] [--json]
```

### Options I Actually Used

| Option | Description | Tested |
|--------|-------------|--------|
| `-q, --query` | Search query (required) | Yes |
| `-r, --root` | Directory to search (default: `.`) | Yes |
| `-g, --glob` | Filter by file pattern (e.g. `*.rs`) | Yes |
| `-l, --limit` | Max results (default: 20) | Yes |
| `-j, --json` | Output as JSON | Yes |
| `-s, --json-schema` | Output JSON Schema for programmatic discovery | Yes |
| `-h, --help` | Show help | Yes |

### Examples That Worked

```bash
# Find files matching "main"
llm-discover -q main

# Search in specific directory
llm-discover -q lib -r ./src

# Filter by extension
llm-discover -q rs --glob '*.rs' -r ./src

# JSON output
llm-discover -q lib --json

# Get JSON Schema for programmatic use
llm-discover --json-schema
# or short form
llm-discover -s
```

## JSON Output Format

Actually tested and verified:

```json
{
  "execution_id": "f8d39437-e2d4-470a-9782-fbf0fb58f152",
  "query": "lib",
  "root": "./src",
  "limit": 20,
  "total_matches": 1,
  "results": [
    {
      "path": "./src/lib.rs",
      "score": 63,
      "reason": "filename"
    }
  ]
}
```

**Path normalization:** All file paths use forward slashes (`/`), regardless of host platform. This ensures cross-platform consistency for programmatic consumption.

## SQLite Results Persistence

When using `--json`, match results are persisted to `execution_log.db`:

```sql
SELECT * FROM results WHERE execution_id = '<uuid>';
-- Returns: id|execution_id|path|score|reason
```

- Results table stores: `path`, `score`, `reason` for each match
- Foreign key to executions table (cascade delete)
- Only populated when `--json` flag is set (scores available)

## What I Verified

- **Determinism:** Ran same query 3 times, got identical output
- **Performance:** ~3-4ms for `./src` directory (2 files)
- **Logging:** Writes to `execution_log.db` in working directory
- **.gitignore:** Respects `.gitignore` (tested by adding one to exclude `target/`)

## Testing

**Path Normalization Tests (Linux):**
- Forward slash paths remain unchanged: `src/main.rs` → `src/main.rs`
- Backslash paths converted: `src\main.rs` → `src/main.rs`
- Mixed separators normalized: `a\b/c/d` → `a/b/c/d`
- Empty strings handled: `` → ``

**Test Execution:**
```bash
cargo test normalize_path
# Running 4 tests on Linux (x86_64-unknown-linux-gnu)
# All tests pass
```

These tests verify the string replacement logic works correctly. Windows paths are tested using backslash literals on Linux, confirming the conversion behavior without requiring Windows.

## What I Did NOT Test

- Large file trees (>1000 files)
- Symlinks
- Permission errors
- Non-ASCII filenames
- Windows/macOS (path normalization tested on Linux only)
- Empty results handling (saw "No matches found" once)
- Multiple `--glob` flags

## Known Issues

- Requires `.gitignore` to exclude `target/` and build artifacts
- Creates `execution_log.db` in working directory (not in a fixed location)

## License

MIT

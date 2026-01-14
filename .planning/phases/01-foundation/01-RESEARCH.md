# Phase 1: Foundation - Research

**Researched:** 2026-01-14
**Domain:** Rust CLI project with clap derive and ignore crate
**Confidence:** HIGH

## Summary

Phase 1 establishes the project scaffolding for llm-discover. Research focused on the standard Rust CLI stack: clap 4.5 with derive API for argument parsing, and the ignore crate for .gitignore-aware file walking.

The `ignore` crate (v0.4) is the de facto standard for directory traversal in Rust tools like ripgrep. It provides `Walk` and `WalkBuilder` APIs that automatically respect .gitignore, .ignore, and other ignore files. The `Walk::new()` function returns an iterator of `DirEntry` results.

clap 4.5 with the `derive` feature provides a declarative API using Rust structs and attributes. The `Parser` derive macro generates argument parsing code automatically.

**Primary recommendation:** Use clap derive API with `Walk::new()` for basic file walking. Build CLI struct with `#[derive(Parser)]` and use `Walk::new(root)` for iteration.

## Standard Stack

### Core
| Library | Version | Purpose | Why Standard |
|---------|---------|---------|--------------|
| clap | 4.5 | CLI argument parsing | Standard Rust CLI parser, derive API is clean |
| ignore | 0.4 | Directory walking with .gitignore | Used by ripgrep, handles ignore rules correctly |

### Supporting
| Library | Version | Purpose | When to Use |
|---------|---------|---------|-------------|
| serde | 1.0 | JSON serialization (Phase 3) | Not used in Phase 1 |
| uuid | 1.10 | execution_id generation (Phase 3) | Not used in Phase 1 |
| skim | 0.10 | Fuzzy matching (Phase 2) | Not used in Phase 1 |

### Alternatives Considered
| Instead of | Could Use | Tradeoff |
|------------|-----------|----------|
| clap derive | clap procedural | Derive API is cleaner for most cases |
| ignore crate | walkdir crate | walkdir doesn't respect .gitignore patterns |
| Walk::new() | WalkParallel | Parallel only for large trees, not needed for MVP |

**Installation:**
Already in Cargo.toml:
```toml
[dependencies]
clap = { version = "4.5", features = ["derive"] }
ignore = "0.4"
```

## Architecture Patterns

### Recommended Project Structure
```
src/
├── main.rs           # CLI entry point, parse args
├── walk.rs           # File walking logic (if complex)
└── args.rs           # CLI argument definitions (if main.rs grows)
```

For Phase 1, keep everything in `main.rs` until complexity justifies splitting.

### Pattern 1: CLI with clap Derive
**What:** Use `#[derive(Parser)]` on a struct to define CLI arguments
**When to use:** Any CLI tool with arguments
**Example:**
```rust
use clap::Parser;

#[derive(Parser)]
#[command(name = "llm-discover")]
#[command(version = "0.1.0")]
#[command(about = "LLM-native file discovery", long_about = None)]
struct Cli {
    /// Root directory to search
    #[arg(short, long, default_value = ".")]
    root: String,

    /// Query string for fuzzy matching
    #[arg(short, long)]
    query: String,

    /// File glob patterns
    #[arg(short, long)]
    glob: Vec<String>,

    /// Maximum results
    #[arg(short, long, default_value = "20")]
    limit: usize,
}

fn main() {
    let cli = Cli::parse();
    println!("Searching in: {}", cli.root);
    println!("Query: {}", cli.query);
}
```
Source: /websites/rs_clap derive tutorial

### Pattern 2: Basic Directory Walking
**What:** Use `ignore::Walk` for .gitignore-aware traversal
**When to use:** Any file system traversal
**Example:**
```rust
use ignore::Walk;

fn main() {
    let root = "."; // from CLI args

    for result in Walk::new(root) {
        let entry = match result {
            Ok(entry) => entry,
            Err(err) => {
                eprintln!("Error: {}", err);
                continue;
            }
        };

        // entry.path() returns &Path
        // entry.depth() returns depth
        // entry.file_type() returns Option<FileType>
        println!("{}", entry.path().display());
    }
}
```

### Pattern 3: WalkBuilder for Customization
**What:** Use `WalkBuilder` when you need custom ignore behavior or parallel walking
**When to use:** Need to add custom ignore files, control traversal depth
**Example:**
```rust
use ignore::WalkBuilder;

fn main() {
    let walker = WalkBuilder::new(".")
        .git_ignore(true)    // respect .gitignore
        .ignore(true)        // respect .ignore
        .hidden(false)       // include hidden files
        .build();

    for result in walker {
        // handle entries...
    }
}
```

### Anti-Patterns to Avoid
- **Using std::fs::read_dir() directly:** Doesn't respect .gitignore
- **Parsing .gitignore manually:** The ignore crate handles edge cases
- **Not handling Walk errors:** IO errors can occur, always handle Result

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| .gitignore parsing | Custom pattern matching | ignore crate | Handles all gitignore edge cases |
| Directory traversal | Recursive std::fs::read_dir | Walk::new() | Handles errors, respects ignores |
| CLI argument parsing | Manual env::args() parsing | clap derive | Handles --help, errors, validation |

**Key insight:** The `ignore` crate is battle-tested by ripgrep. Gitignore parsing has many edge cases (negation patterns, path normalization, etc.). Don't reinvent this.

## Common Pitfalls

### Pitfall 1: Assuming Walk Returns Sorted Results
**What goes wrong:** File iteration order is undefined
**Why it happens:** Directory iteration is OS-dependent
**How to avoid:** Collect results and sort explicitly if ordering matters
**Warning signs:** Tests pass on one machine, fail on another

### Pitfall 2: Not Handling Symlink Cycles
**What goes wrong:** Infinite loop on circular symlinks
**Why it happens:** Walk follows symlinks by default in some configurations
**How to avoid:** Use `WalkBuilder().follow_links(false)` (default is usually safe)
**Warning signs:** Process hangs, stack overflow

### Pitfall 3: Path String Comparisons
**What goes wrong:** Comparing paths as strings fails on different platforms
**Why it happens:** Path separators vary (/ vs \)
**How to avoid:** Use `Path` and `PathBuf` APIs, not string comparison
**Warning signs:** Windows tests fail, path joining broken

### Pitfall 4: Clap Default Value Types
**What goes wrong:** Default value doesn't match field type
**Why it happens:** `default_value` takes a string, must parse to field type
**How to avoid:** Ensure string parses correctly (e.g., "20" for usize)
**Warning signs:** Parse error at startup

## Code Examples

### Basic CLI with Walk
```rust
use clap::Parser;
use ignore::Walk;

#[derive(Parser)]
#[command(name = "llm-discover")]
struct Cli {
    /// Root directory
    #[arg(short, long, default_value = ".")]
    root: String,
}

fn main() {
    let cli = Cli::parse();

    for entry in Walk::new(&cli.root).flatten() {
        if entry.file_type().map(|ft| ft.is_file()).unwrap_or(false) {
            println!("{}", entry.path().display());
        }
    }
}
```

### Collect Paths for Sorting (Determinism)
```rust
use clap::Parser;
use ignore::Walk;

#[derive(Parser)]
struct Cli {
    #[arg(short, long, default_value = ".")]
    root: String,
}

fn main() {
    let cli = Cli::parse();

    let mut paths: Vec<String> = Walk::new(&cli.root)
        .flatten()
        .filter(|e| e.file_type().map(|ft| ft.is_file()).unwrap_or(false))
        .map(|e| e.path().display().to_string())
        .collect();

    paths.sort(); // deterministic ordering
    paths.truncate(20); // limit

    for path in paths {
        println!("{}", path);
    }
}
```

## State of the Art (2024-2025)

| Old Approach | Current Approach | When Changed | Impact |
|--------------|------------------|--------------|--------|
| clap 2.x/3.x procedural | clap 4.x derive | 2022 | Derive API is now standard |
| walkdir crate | ignore crate with Walk | Stable | ignore adds .gitignore support |
| manual sorting | BTreeMap for incremental sort | N/A | Collect + sort is simpler |

**New tools/patterns to consider:**
- **WalkParallel:** For very large directories (not needed for Phase 1)
- **gitignore-style glob crates:** ignore crate already handles this

**Deprecated/outdated:**
- **clap 2.x API:** Use clap 4.x derive API

## Open Questions

None - the stack is well-established with clear patterns.

## Sources

### Primary (HIGH confidence)
- /websites/rs_clap - derive API, struct-based argument parsing
- ignore crate documentation (general knowledge) - Walk API, .gitignore handling

### Secondary (MEDIUM confidence)
- Rust CLI best practices (general knowledge) - project structure, error handling

### Tertiary (LOW confidence - needs validation)
- None

## Metadata

**Research scope:**
- Core technology: Rust CLI with clap and ignore crate
- Ecosystem: clap 4.5 derive, ignore 0.4
- Patterns: CLI structure, directory walking
- Pitfalls: Sorting, symlinks, paths

**Confidence breakdown:**
- Standard stack: HIGH - clap 4.5 is current standard, ignore crate is well-established
- Architecture: HIGH - patterns from clap docs are verified
- Pitfalls: MEDIUM - based on general Rust knowledge, should be validated during implementation
- Code examples: HIGH - from clap official docs

**Research date:** 2026-01-14
**Valid until:** 2026-02-14 (30 days - Rust CLI ecosystem is stable)

---

*Phase: 01-foundation*
*Research completed: 2026-01-14*
*Ready for planning: yes*

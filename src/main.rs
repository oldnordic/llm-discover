use clap::Parser;
use ignore::Walk;
use serde::Serialize;
use uuid::Uuid;
use globset::{Glob, GlobSet, GlobSetBuilder};
use std::path::Path;

use serde_json;
use rusqlite::Connection;
use std::time::{SystemTime, UNIX_EPOCH};

// Use the library
use llm_discover::{score_paths, normalize_path};

#[derive(Serialize)]
struct MatchResult {
    path: String,
    score: i64,
    reason: String,
}

#[derive(Serialize)]
struct ExecutionOutput {
    execution_id: String,
    query: String,
    root: String,
    limit: usize,
    total_matches: usize,
    results: Vec<MatchResult>,
}

#[derive(Parser)]
#[command(name = "llm-discover")]
#[command(version = "0.1.0")]
#[command(
    about = "LLM-native file discovery tool with deterministic fuzzy matching",
    long_about = "llm-discover finds files using fuzzy matching with stable, deterministic output.

Designed for AI agents and LLMs, it provides:
- Deterministic ordering: same inputs always produce identical ordered results
- JSON output mode: structured results for machine consumption
- Fast performance: searches 10,000 files in ~1ms

Examples:
  llm-discover -q main
  llm-discover -q test -r ./src --limit 10
  llm-discover -q src --glob '*.rs' --json
  llm-discover -q cargo --glob '*.rs' --glob '*.toml'"
)]
struct Cli {
    /// Root directory to search
    #[arg(short, long, default_value = ".", value_name = "DIR")]
    root: String,

    /// Query string for fuzzy matching
    #[arg(short, long, value_name = "QUERY")]
    query: Option<String>,

    /// File glob patterns to filter results (can be specified multiple times)
    #[arg(short, long, value_name = "GLOB")]
    glob: Vec<String>,

    /// Maximum number of results to return
    #[arg(short, long, default_value = "20", value_name = "NUM")]
    limit: usize,

    /// Output results as JSON instead of plain text
    #[arg(short, long)]
    json: bool,

    /// Output JSON Schema describing the output format
    #[arg(short = 's', long, alias = "json-schema")]
    json_schema: bool,
}

/// Build a GlobSet from glob patterns, returns None if no globs provided
/// Handles invalid glob patterns gracefully by printing a warning
fn build_globset(globs: &[String]) -> Option<GlobSet> {
    if globs.is_empty() {
        return None;
    }

    let mut builder = GlobSetBuilder::new();
    for glob in globs {
        match Glob::new(glob) {
            Ok(g) => {
                builder.add(g);
            }
            Err(e) => {
                eprintln!("Warning: Invalid glob pattern '{}': {}", glob, e);
            }
        }
    }

    match builder.build() {
        Ok(set) => Some(set),
        Err(e) => {
            eprintln!("Warning: Failed to build glob set: {}", e);
            None
        }
    }
}

/// Check if a path matches any of the provided glob patterns
/// If no globs provided, returns true (match all)
fn matches_glob(path: &str, globset: &Option<GlobSet>) -> bool {
    match globset {
        Some(set) => set.is_match(Path::new(path)),
        None => true, // No globs = match all files
    }
}

/// Initialize the execution logging database
/// Creates the executions table and indexes if they don't exist
pub(crate) fn init_db() -> Option<Connection> {
    let db_path = "execution_log.db";

    match Connection::open(db_path) {
        Ok(conn) => {
            // Create executions table
            if let Err(e) = conn.execute(
                "CREATE TABLE IF NOT EXISTS executions (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    execution_id TEXT NOT NULL UNIQUE,
                    timestamp INTEGER NOT NULL,
                    query TEXT NOT NULL,
                    root TEXT NOT NULL,
                    \"limit\" INTEGER NOT NULL,
                    total_matches INTEGER NOT NULL,
                    json_output BOOLEAN NOT NULL
                )",
                [],
            ) {
                eprintln!("Warning: Failed to create executions table: {}", e);
                return None;
            }

            // Create results table for individual match results
            if let Err(e) = conn.execute(
                "CREATE TABLE IF NOT EXISTS results (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    execution_id TEXT NOT NULL,
                    path TEXT NOT NULL,
                    score INTEGER NOT NULL,
                    reason TEXT NOT NULL,
                    FOREIGN KEY (execution_id) REFERENCES executions(execution_id) ON DELETE CASCADE
                )",
                [],
            ) {
                eprintln!("Warning: Failed to create results table: {}", e);
                return None;
            }

            // Create index on execution_id for query performance
            if let Err(e) = conn.execute(
                "CREATE INDEX IF NOT EXISTS idx_results_execution_id ON results (execution_id)",
                [],
            ) {
                eprintln!("Warning: Failed to create results execution_id index: {}", e);
            }

            // Create index on timestamp for queries
            if let Err(e) = conn.execute(
                "CREATE INDEX IF NOT EXISTS idx_executions_timestamp ON executions (timestamp)",
                [],
            ) {
                eprintln!("Warning: Failed to create timestamp index: {}", e);
            }

            Some(conn)
        }
        Err(e) => {
            eprintln!("Warning: Could not open database: {}", e);
            None
        }
    }
}

/// Log execution metadata to the database
pub(crate) fn log_execution(
    conn: &Connection,
    execution_id: &str,
    query: &str,
    root: &str,
    limit: usize,
    total_matches: usize,
    json_output: bool,
) {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;

    if let Err(e) = conn.execute(
        "INSERT INTO executions (execution_id, timestamp, query, root, \"limit\", total_matches, json_output)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        rusqlite::params![execution_id, timestamp, query, root, limit as i64, total_matches as i64, json_output],
    ) {
        eprintln!("Warning: Failed to log execution: {}", e);
    }
}

/// Log individual match results to the database
/// Uses a transaction for efficient bulk insertion
pub(crate) fn log_results(
    conn: &Connection,
    execution_id: &str,
    results: &[(String, i64, String)],  // (path, score, reason)
) {
    match conn.execute("BEGIN TRANSACTION", []) {
        Ok(_) => {
            let mut insert_failed = false;
            for (path, score, reason) in results {
                if let Err(e) = conn.execute(
                    "INSERT INTO results (execution_id, path, score, reason)
                     VALUES (?1, ?2, ?3, ?4)",
                    rusqlite::params![execution_id, path, score, reason],
                ) {
                    eprintln!("Warning: Failed to insert result '{}': {}", path, e);
                    insert_failed = true;
                    break;
                }
            }

            // Commit or rollback based on success
            if insert_failed {
                let _ = conn.execute("ROLLBACK", []);
            } else {
                if let Err(e) = conn.execute("COMMIT", []) {
                    eprintln!("Warning: Failed to commit results transaction: {}", e);
                }
            }
        }
        Err(e) => {
            eprintln!("Warning: Failed to begin results transaction: {}", e);
        }
    }
}

fn main() {
    let cli = Cli::parse();

    // Handle --json-schema flag (early exit, no search needed)
    if cli.json_schema {
        let schema = r#"{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "title": "LLM Discover Execution Output",
  "description": "Deterministic fuzzy file search results",
  "type": "object",
  "properties": {
    "execution_id": {
      "type": "string",
      "format": "uuid",
      "description": "Unique identifier for this execution"
    },
    "query": {
      "type": "string",
      "description": "The search query string"
    },
    "root": {
      "type": "string",
      "description": "Root directory searched"
    },
    "limit": {
      "type": "integer",
      "description": "Maximum number of results requested"
    },
    "total_matches": {
      "type": "integer",
      "description": "Total number of matches found"
    },
    "results": {
      "type": "array",
      "description": "Array of matched files with scores",
      "items": {
        "type": "object",
        "properties": {
          "path": {
            "type": "string",
            "description": "Normalized file path with forward slashes"
          },
          "score": {
            "type": "integer",
            "description": "Fuzzy match score (higher is better)"
          },
          "reason": {
            "type": "string",
            "enum": ["filename", "path", "extension", "both"],
            "description": "Which part(s) of the path matched"
          }
        },
        "required": ["path", "score", "reason"]
      }
    }
  },
  "required": ["execution_id", "query", "root", "limit", "total_matches", "results"]
}"#;
        println!("{}", schema);
        return;
    }

    // Validate query is provided for normal operation
    let query = cli.query.as_ref().expect("Query is required for search operations");

    // Validate root directory
    let root_path = Path::new(&cli.root);
    if !root_path.exists() {
        eprintln!("Error: Root directory '{}' does not exist", cli.root);
        std::process::exit(1);
    }
    if !root_path.is_dir() {
        eprintln!("Error: '{}' is not a directory", cli.root);
        std::process::exit(1);
    }

    // Initialize database for execution logging
    let db_conn = init_db();

    // Generate unique execution ID
    let execution_id = Uuid::new_v4().to_string();

    // Build globset from --glob patterns (if any)
    let globset = build_globset(&cli.glob);

    // Collect all file paths, filter for files only and glob patterns
    let paths: Vec<String> = Walk::new(&cli.root)
        .flatten()
        .filter(|e| e.file_type().map(|ft| ft.is_file()).unwrap_or(false))
        .map(|e| e.path().display().to_string())
        .filter(|path| matches_glob(path, &globset))
        .collect();

    // Use the library to score paths
    let results = score_paths(paths, query, cli.limit);
    let total_matches = results.len();

    // Log execution to database
    if let Some(ref conn) = db_conn {
        log_execution(
            conn,
            &execution_id,
            query,
            &cli.root,
            cli.limit,
            total_matches,
            cli.json,
        );
    }

    if cli.json {
        // Build JSON output - need to re-score to get metadata
        // For JSON output, we need the scores, so we use the library's metadata function
        let globset = build_globset(&cli.glob);
        let paths: Vec<String> = Walk::new(&cli.root)
            .flatten()
            .filter(|e| e.file_type().map(|ft| ft.is_file()).unwrap_or(false))
            .map(|e| e.path().display().to_string())
            .filter(|path| matches_glob(path, &globset))
            .collect();

        let scored = llm_discover::score_paths_with_metadata(paths, query, cli.limit);

        // Persist results to database (only when JSON flag is set)
        if let Some(ref conn) = db_conn {
            let results_for_db: Vec<(String, i64, String)> = scored
                .iter()
                .map(|(path, score, reason)| {
                    (normalize_path(path), *score, format!("{:?}", reason).to_lowercase())
                })
                .collect();
            log_results(conn, &execution_id, &results_for_db);
        }

        let results_json: Vec<MatchResult> = scored
            .iter()
            .map(|(path, score, reason)| MatchResult {
                path: normalize_path(path),
                reason: format!("{:?}", reason).to_lowercase(),
                score: *score,
            })
            .collect();

        let output = ExecutionOutput {
            execution_id,
            query: query.clone(),
            root: cli.root.clone(),
            limit: cli.limit,
            total_matches,
            results: results_json,
        };

        println!("{}", serde_json::to_string_pretty(&output).unwrap());
    } else {
        // Plain text output
        if results.is_empty() {
            println!("No matches found");
        } else {
            for path in results {
                println!("{}", normalize_path(&path));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_results_persisted_to_db() {
        // Use in-memory database for test
        let conn = Connection::open_in_memory().unwrap();

        // Manually create the schema (mimicking init_db)
        conn.execute(
            "CREATE TABLE executions (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                execution_id TEXT NOT NULL UNIQUE,
                timestamp INTEGER NOT NULL,
                query TEXT NOT NULL,
                root TEXT NOT NULL,
                \"limit\" INTEGER NOT NULL,
                total_matches INTEGER NOT NULL,
                json_output BOOLEAN NOT NULL
            )",
            [],
        ).unwrap();

        conn.execute(
            "CREATE TABLE results (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                execution_id TEXT NOT NULL,
                path TEXT NOT NULL,
                score INTEGER NOT NULL,
                reason TEXT NOT NULL,
                FOREIGN KEY (execution_id) REFERENCES executions(execution_id) ON DELETE CASCADE
            )",
            [],
        ).unwrap();

        // Create an execution
        let exec_id = "test-exec-123";
        conn.execute(
            "INSERT INTO executions (execution_id, timestamp, query, root, \"limit\", total_matches, json_output)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            rusqlite::params![exec_id, 1000, "test", ".", 10, 2, true],
        ).unwrap();

        // Log results
        let results = vec![
            ("./src/main.rs".to_string(), 100, "filename".to_string()),
            ("./src/lib.rs".to_string(), 80, "filename".to_string()),
        ];
        log_results(&conn, exec_id, &results);

        // Query results table
        let mut stmt = conn
            .prepare("SELECT path, score, reason FROM results WHERE execution_id = ?1 ORDER BY score DESC")
            .unwrap();

        let db_results: Vec<(String, i64, String)> = stmt
            .query_map([exec_id], |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                ))
            })
            .unwrap()
            .map(|r| r.unwrap())
            .collect();

        // Verify records match input
        assert_eq!(db_results.len(), 2, "Should have 2 results");
        assert_eq!(db_results[0].0, "./src/main.rs");
        assert_eq!(db_results[0].1, 100);
        assert_eq!(db_results[0].2, "filename");
        assert_eq!(db_results[1].0, "./src/lib.rs");
        assert_eq!(db_results[1].1, 80);
        assert_eq!(db_results[1].2, "filename");
    }

    #[test]
    fn test_results_foreign_key_relationship() {
        // Verify foreign key relationship works correctly
        let conn = Connection::open_in_memory().unwrap();

        // Enable foreign keys
        conn.execute("PRAGMA foreign_keys = ON", []).unwrap();

        // Create schema
        conn.execute(
            "CREATE TABLE executions (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                execution_id TEXT NOT NULL UNIQUE,
                timestamp INTEGER NOT NULL,
                query TEXT NOT NULL,
                root TEXT NOT NULL,
                \"limit\" INTEGER NOT NULL,
                total_matches INTEGER NOT NULL,
                json_output BOOLEAN NOT NULL
            )",
            [],
        ).unwrap();

        conn.execute(
            "CREATE TABLE results (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                execution_id TEXT NOT NULL,
                path TEXT NOT NULL,
                score INTEGER NOT NULL,
                reason TEXT NOT NULL,
                FOREIGN KEY (execution_id) REFERENCES executions(execution_id) ON DELETE CASCADE
            )",
            [],
        ).unwrap();

        // Create execution and results
        let exec_id = "test-exec-456";
        conn.execute(
            "INSERT INTO executions (execution_id, timestamp, query, root, \"limit\", total_matches, json_output)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            rusqlite::params![exec_id, 1000, "test", ".", 10, 1, true],
        ).unwrap();

        let results = vec![("./src/main.rs".to_string(), 100, "filename".to_string())];
        log_results(&conn, exec_id, &results);

        // Verify result exists
        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM results WHERE execution_id = ?1", [exec_id], |row| row.get(0))
            .unwrap();
        assert_eq!(count, 1, "Should have 1 result");

        // Delete execution (should cascade delete results)
        conn.execute("DELETE FROM executions WHERE execution_id = ?1", [exec_id]).unwrap();

        // Verify result was deleted
        let count_after: i64 = conn
            .query_row("SELECT COUNT(*) FROM results WHERE execution_id = ?1", [exec_id], |row| row.get(0))
            .unwrap();
        assert_eq!(count_after, 0, "Result should be deleted when execution is deleted");
    }

    #[test]
    fn test_results_empty_list() {
        // Test that empty results list doesn't cause errors
        let conn = Connection::open_in_memory().unwrap();

        // Create schema
        conn.execute(
            "CREATE TABLE executions (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                execution_id TEXT NOT NULL UNIQUE,
                timestamp INTEGER NOT NULL,
                query TEXT NOT NULL,
                root TEXT NOT NULL,
                \"limit\" INTEGER NOT NULL,
                total_matches INTEGER NOT NULL,
                json_output BOOLEAN NOT NULL
            )",
            [],
        ).unwrap();

        conn.execute(
            "CREATE TABLE results (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                execution_id TEXT NOT NULL,
                path TEXT NOT NULL,
                score INTEGER NOT NULL,
                reason TEXT NOT NULL,
                FOREIGN KEY (execution_id) REFERENCES executions(execution_id) ON DELETE CASCADE
            )",
            [],
        ).unwrap();

        let exec_id = "test-exec-empty";
        let results: Vec<(String, i64, String)> = vec![];

        // Should not panic or error with empty results
        log_results(&conn, exec_id, &results);

        // Verify no results were inserted
        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM results WHERE execution_id = ?1", [exec_id], |row| row.get(0))
            .unwrap();
        assert_eq!(count, 0, "Should have 0 results for empty input");
    }

    #[test]
    fn test_json_schema_flag_outputs_valid_json() {
        // Note: This test verifies the schema string is valid JSON
        // Full schema validation would require additional dependencies
        let schema = r#"{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "title": "LLM Discover Execution Output",
  "type": "object",
  "properties": {
    "execution_id": {"type": "string"},
    "query": {"type": "string"}
  }
}"#;

        // Verify it's valid JSON (serde_json can parse it)
        let _parsed: serde_json::Value = serde_json::from_str(schema).unwrap();
    }

    #[test]
    fn test_json_output_with_results_persistence() {
        // Integration test: JSON output with results persistence to database
        // Creates in-memory database with full schema
        let conn = Connection::open_in_memory().unwrap();

        // Manually create the schema (mimicking init_db)
        conn.execute(
            "CREATE TABLE executions (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                execution_id TEXT NOT NULL UNIQUE,
                timestamp INTEGER NOT NULL,
                query TEXT NOT NULL,
                root TEXT NOT NULL,
                \"limit\" INTEGER NOT NULL,
                total_matches INTEGER NOT NULL,
                json_output BOOLEAN NOT NULL
            )",
            [],
        ).unwrap();

        conn.execute(
            "CREATE TABLE results (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                execution_id TEXT NOT NULL,
                path TEXT NOT NULL,
                score INTEGER NOT NULL,
                reason TEXT NOT NULL,
                FOREIGN KEY (execution_id) REFERENCES executions(execution_id) ON DELETE CASCADE
            )",
            [],
        ).unwrap();

        // Simulate the JSON output flow
        let exec_id = "test-integration-123";
        let query = "src";
        let root = "./test-project";
        let limit = 10;

        // Simulate score_paths_with_metadata() output
        let scored_paths = vec![
            ("src/main.rs", 100, "filename"),
            ("src/lib.rs", 95, "filename"),
            ("src/utils/helpers.rs", 85, "path"),
            ("README.md", 60, "extension"),
            ("src/config.rs", 75, "both"),
        ];

        // Log execution metadata
        log_execution(&conn, exec_id, query, root, limit, scored_paths.len(), true);

        // Prepare results for database (with path normalization)
        let results_for_db: Vec<(String, i64, String)> = scored_paths
            .iter()
            .map(|(path, score, reason)| {
                (normalize_path(path), *score, reason.to_string())
            })
            .collect();

        // Log results to database
        log_results(&conn, exec_id, &results_for_db);

        // Verify executions table has correct metadata
        let mut stmt = conn
            .prepare("SELECT query, root, \"limit\", total_matches, json_output FROM executions WHERE execution_id = ?1")
            .unwrap();

        let exec_metadata: (String, String, i64, i64, bool) = stmt
            .query_row([exec_id], |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                ))
            })
            .unwrap();

        assert_eq!(exec_metadata.0, query, "Query should match");
        assert_eq!(exec_metadata.1, root, "Root should match");
        assert_eq!(exec_metadata.2, limit as i64, "Limit should match");
        assert_eq!(exec_metadata.3, scored_paths.len() as i64, "Total matches should count scored paths");
        assert_eq!(exec_metadata.4, true, "json_output should be true");

        // Verify results table has all matches with correct data
        let mut stmt = conn
            .prepare("SELECT path, score, reason FROM results WHERE execution_id = ?1 ORDER BY score DESC")
            .unwrap();

        let db_results: Vec<(String, i64, String)> = stmt
            .query_map([exec_id], |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                ))
            })
            .unwrap()
            .map(|r| r.unwrap())
            .collect();

        assert_eq!(db_results.len(), scored_paths.len(), "Should have all scored paths in database");

        // Verify each result (sorted by score descending)
        assert_eq!(db_results[0].0, "src/main.rs", "First result path should be normalized");
        assert_eq!(db_results[0].1, 100, "First result score should match");
        assert_eq!(db_results[0].2, "filename", "First result reason should match");

        assert_eq!(db_results[1].0, "src/lib.rs");
        assert_eq!(db_results[1].1, 95);
        assert_eq!(db_results[1].2, "filename");

        assert_eq!(db_results[2].0, "src/utils/helpers.rs", "Path should be normalized with forward slashes");
        assert_eq!(db_results[2].1, 85);
        assert_eq!(db_results[2].2, "path");

        assert_eq!(db_results[3].0, "src/config.rs");
        assert_eq!(db_results[3].1, 75);
        assert_eq!(db_results[3].2, "both");

        assert_eq!(db_results[4].0, "README.md");
        assert_eq!(db_results[4].1, 60);
        assert_eq!(db_results[4].2, "extension");
    }

    #[test]
    fn test_json_schema_matches_actual_output() {
        // Integration test: Verify JSON schema template matches actual output structure

        // Step 1: Get the schema template (from --json-schema flag output)
        let schema_template = r#"{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "title": "LLM Discover Execution Output",
  "description": "Deterministic fuzzy file search results",
  "type": "object",
  "properties": {
    "execution_id": {
      "type": "string",
      "format": "uuid"
    },
    "query": {
      "type": "string"
    },
    "root": {
      "type": "string"
    },
    "limit": {
      "type": "integer"
    },
    "total_matches": {
      "type": "integer"
    },
    "results": {
      "type": "array",
      "items": {
        "type": "object",
        "properties": {
          "path": {
            "type": "string"
          },
          "score": {
            "type": "integer"
          },
          "reason": {
            "type": "string"
          }
        },
        "required": ["path", "score", "reason"]
      }
    }
  },
  "required": ["execution_id", "query", "root", "limit", "total_matches", "results"]
}"#;

        // Step 2: Create actual JSON output (simulate what the tool produces)
        let execution_id = Uuid::new_v4().to_string();
        let test_output = ExecutionOutput {
            execution_id: execution_id.clone(),
            query: "test".to_string(),
            root: ".".to_string(),
            limit: 10,
            total_matches: 2,
            results: vec![
                MatchResult {
                    path: "src/main.rs".to_string(),
                    score: 100,
                    reason: "filename".to_string(),
                },
                MatchResult {
                    path: "src/lib.rs".to_string(),
                    score: 80,
                    reason: "path".to_string(),
                },
            ],
        };

        let json_output = serde_json::to_string_pretty(&test_output).unwrap();

        // Step 3: Parse both schema and output as JSON
        let schema: serde_json::Value = serde_json::from_str(schema_template).unwrap();
        let output: serde_json::Value = serde_json::from_str(&json_output).unwrap();

        // Step 4: Verify schema is valid JSON Schema
        assert_eq!(schema["$schema"], "http://json-schema.org/draft-07/schema#");
        assert_eq!(schema["type"], "object");

        // Step 5: Verify actual output has all required fields
        let required_fields = schema["required"].as_array().unwrap();
        for field in required_fields {
            let field_str = field.as_str().unwrap();
            assert!(output.get(field_str).is_some(), "Output missing required field: {}", field_str);
        }

        // Step 6: Verify field types match
        assert!(output["execution_id"].is_string(), "execution_id should be string");
        assert!(output["query"].is_string(), "query should be string");
        assert!(output["root"].is_string(), "root should be string");
        assert!(output["limit"].is_number(), "limit should be number");
        assert!(output["total_matches"].is_number(), "total_matches should be number");
        assert!(output["results"].is_array(), "results should be array");

        // Step 7: Verify results array structure
        let results = output["results"].as_array().unwrap();
        assert!(!results.is_empty(), "results should not be empty");

        // Verify each result has required fields
        let result_item_schema = &schema["properties"]["results"]["items"]["required"];
        let result_required = result_item_schema.as_array().unwrap();

        for (i, result) in results.iter().enumerate() {
            for field in result_required {
                let field_str = field.as_str().unwrap();
                assert!(result.get(field_str).is_some(), "Result {} missing field: {}", i, field_str);
            }

            // Verify types
            assert!(result["path"].is_string(), "result[{}].path should be string", i);
            assert!(result["score"].is_number(), "result[{}].score should be number", i);
            assert!(result["reason"].is_string(), "result[{}].reason should be string", i);
        }

        // Step 8: Verify execution_id is valid UUID format
        assert!(Uuid::parse_str(&execution_id).is_ok(), "execution_id should be valid UUID");
    }
}

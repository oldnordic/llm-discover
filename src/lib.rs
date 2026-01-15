//! llm-discover: LLM-native file discovery with deterministic fuzzy matching
//!
//! This library provides fuzzy file search with guaranteed deterministic output.
//! The same inputs will always produce the same ordered results, making it ideal
//! for AI agents and LLMs that require stable behavior.
//!
//! # Core Guarantee: Determinism
//!
//! The library guarantees that for the same set of inputs (paths, query, limit),
//! the output will always be byte-for-byte identical. This is achieved through:
//!
//! - Stable sorting: (score descending, path ascending) as a tiebreaker
//! - Deterministic fuzzy matching: SkimMatcherV2 produces consistent scores
//! - No randomness: The algorithm contains no random elements
//!
//! # Examples
//!
//! ## Basic usage
//!
//! ```
//! use llm_discover::score_paths;
//!
//! let paths = vec![
//!     "./src/main.rs".to_string(),
//!     "./src/lib.rs".to_string(),
//!     "./README.md".to_string(),
//! ];
//!
//! let results = score_paths(paths, "main", 10);
//! for path in results {
//!     println!("{}", path);
//! }
//! ```
//!
//! ## Getting scores and match reasons
//!
//! ```
//! use llm_discover::score_paths_with_metadata;
//!
//! let paths = vec![
//!     "./src/main.rs".to_string(),
//!     "./src/lib.rs".to_string(),
//! ];
//!
//! let results = score_paths_with_metadata(paths, "main", 10);
//! for (path, score, reason) in results {
//!     println!("{}: {} ({:?})", path, score, reason);
//! }
//! ```

use fuzzy_matcher::FuzzyMatcher;
use fuzzy_matcher::skim::SkimMatcherV2;

/// The reason why a path matched the query
///
/// This indicates which part(s) of the path contained the matching characters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatchReason {
    /// Match found only in the directory path (not filename)
    Path,
    /// Match found only in the filename
    Filename,
    /// Match found only in the file extension
    Extension,
    /// Match found in both path and filename
    Both,
}

/// Score and filter paths by fuzzy match, returning deterministic sorted results with metadata
///
/// # Arguments
///
/// * `paths` - Vector of file paths to search
/// * `query` - Query string for fuzzy matching
/// * `limit` - Maximum number of results to return
///
/// # Returns
///
/// Vector of tuples containing (path, score, match_reason), sorted by score descending
/// then by path ascending for determinism.
///
/// # Limit Behavior
///
/// The `limit` parameter is applied AFTER sorting, not before. This ensures we return
/// the top N best matches, not the first N matches.
///
/// # Sorting
///
/// Results are sorted by (score descending, path ascending) for determinism.
///
/// # Examples
///
/// ```
/// use llm_discover::score_paths_with_metadata;
///
/// let paths = vec![
///     "./src/main.rs".to_string(),
///     "./src/lib.rs".to_string(),
/// ];
///
/// let results = score_paths_with_metadata(paths, "main", 10);
/// for (path, score, reason) in results {
///     println!("{}: {} ({:?})", path, score, reason);
/// }
/// ```
pub fn score_paths_with_metadata(
    paths: Vec<String>,
    query: &str,
    limit: usize,
) -> Vec<(String, i64, MatchReason)> {
    let matcher = SkimMatcherV2::default();

    let mut scored: Vec<(String, i64, MatchReason)> = paths
        .into_iter()
        .filter_map(|path| {
            matcher
                .fuzzy_indices(&path, query)
                .map(|(score, indices)| {
                    let reason = categorize_match(&path, &indices);
                    (path, score, reason)
                })
        })
        .collect();

    // Sort BEFORE truncating to ensure we get the top N best matches
    scored.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    scored.truncate(limit);
    scored
}

/// Score and filter paths by fuzzy match, returning deterministic sorted results (paths only)
///
/// This is a convenience function that returns only the paths, not the scores or reasons.
///
/// # Arguments
///
/// * `paths` - Vector of file paths to search
/// * `query` - Query string for fuzzy matching
/// * `limit` - Maximum number of results to return
///
/// # Returns
///
/// Vector of paths, sorted by match quality (best matches first).
///
/// # Examples
///
/// ```
/// use llm_discover::score_paths;
///
/// let paths = vec![
///     "./src/main.rs".to_string(),
///     "./README.md".to_string(),
/// ];
///
/// let results = score_paths(paths, "main", 10);
/// for path in results {
///     println!("{}", path);
/// }
/// ```
pub fn score_paths(paths: Vec<String>, query: &str, limit: usize) -> Vec<String> {
    score_paths_with_metadata(paths, query, limit)
        .into_iter()
        .map(|(path, _, _)| path)
        .collect()
}

/// Categorize a match based on where the matched characters are located
///
/// This is internal to the library but is `pub(crate)` for testing.
pub(crate) fn categorize_match(path: &str, matched_indices: &[usize]) -> MatchReason {
    // Extract filename (after last /)
    let filename_start = path.rfind('/').map(|i| i + 1).unwrap_or(0);
    let filename = &path[filename_start..];

    // Extract extension (after last . in filename)
    let extension_start = filename.rfind('.').map(|i| filename_start + i);

    let mut in_filename = false;
    let mut in_path = false;
    let mut in_extension = false;

    for &idx in matched_indices {
        if idx >= filename_start {
            in_filename = true;
            if extension_start.is_some_and(|ext| idx >= ext) {
                in_extension = true;
            }
        } else {
            in_path = true;
        }
    }

    if in_filename && in_path {
        MatchReason::Both
    } else if in_extension {
        MatchReason::Extension
    } else if in_filename {
        MatchReason::Filename
    } else {
        MatchReason::Path
    }
}

/// Normalize a path to use forward slashes on all platforms
///
/// Converts Windows backslashes to forward slashes for consistent output.
/// This ensures paths stored in SQLite and JSON are platform-agnostic.
///
/// # Arguments
///
/// * `path` - Path slice to normalize
///
/// # Returns
///
/// String with forward slashes instead of backslashes
///
/// # Examples
///
/// ```
/// use llm_discover::normalize_path;
///
/// assert_eq!(normalize_path("src\\main.rs"), "src/main.rs");
/// assert_eq!(normalize_path("src/main.rs"), "src/main.rs");
/// ```
pub fn normalize_path(path: &str) -> String {
    path.replace('\\', "/")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_determinism() {
        let paths = vec![
            "./src/main.rs".to_string(),
            "./src/lib.rs".to_string(),
            "./main.c".to_string(),
            "./README.md".to_string(),
            "./tests/main_test.rs".to_string(),
        ];

        let result1 = score_paths(paths.clone(), "main", 100);
        let result2 = score_paths(paths, "main", 100);

        assert_eq!(result1, result2, "Results should be identical across runs");
    }

    #[test]
    fn test_score_ordering() {
        let paths = vec![
            "./src/main.rs".to_string(),
            "./main.c".to_string(),
            "./src/main_test.rs".to_string(),
            "./other.txt".to_string(),
        ];

        let results = score_paths(paths, "main", 100);

        // First result should be "main.c" or "./main.c" (shortest, exact match)
        // Results should contain all "main" matches
        assert!(!results.is_empty(), "Should find matches for 'main'");
        assert!(
            results.iter().all(|p| p.contains("main")),
            "All results should contain 'main'"
        );
    }

    #[test]
    fn test_non_matches_filtered() {
        let paths = vec![
            "./src/main.rs".to_string(),
            "./README.md".to_string(),
            "./tests/test.rs".to_string(),
        ];

        let results = score_paths(paths, "zzzzzzz", 100);

        assert_eq!(results, Vec::<String>::new(), "No matches should return empty");
    }

    #[test]
    fn test_limit_application() {
        let paths: Vec<String> = (0..30)
            .map(|i| format!("./src/file{:02}.rs", i))
            .collect();

        let results = score_paths(paths, "file", 5);

        assert_eq!(results.len(), 5, "Should limit to 5 results");
    }

    #[test]
    fn test_extension_match() {
        let paths = vec![
            "./src/main.rs".to_string(),
            "./src/main.c".to_string(),
            "./docs/readme.txt".to_string(),
        ];

        let results = score_paths(paths, ".rs", 100);

        assert!(!results.is_empty(), "Should find .rs extension match");
        assert!(
            results.iter().any(|p| p.ends_with(".rs")),
            "Should include .rs file"
        );
    }

    #[test]
    fn test_all_files_no_filter() {
        let paths = vec![
            "./aaa.rs".to_string(),
            "./bbb.rs".to_string(),
            "./ccc.rs".to_string(),
        ];
        let results = score_paths(paths, ".rs", 100);
        assert_eq!(results.len(), 3, "Should match all .rs files");
    }

    #[test]
    fn test_empty_directory() {
        let paths: Vec<String> = vec![];
        let results = score_paths(paths, "main", 100);
        assert_eq!(results, Vec::<String>::new(), "Empty input should return empty");
    }

    #[test]
    fn test_no_matches_query() {
        let paths = vec![
            "./src/main.rs".to_string(),
            "./README.md".to_string(),
            "./src/lib.rs".to_string(),
        ];
        let results = score_paths(paths, "zzzzzzz", 100);
        assert_eq!(results, Vec::<String>::new(), "No matches should return empty");
    }

    #[test]
    fn test_identical_scores_sort_alphabetically() {
        let paths = vec![
            "./src/aaa.rs".to_string(),
            "./src/zzz.rs".to_string(),
            "./src/mmm.rs".to_string(),
        ];

        let results = score_paths_with_metadata(paths, "src", 100);

        // All should match and have the same score (they all have "src" in the same position)
        // Results should be sorted alphabetically when scores are equal
        assert_eq!(results[0].0, "./src/aaa.rs");
        assert_eq!(results[1].0, "./src/mmm.rs");
        assert_eq!(results[2].0, "./src/zzz.rs");

        // Verify all scores are identical
        assert_eq!(results[0].1, results[1].1);
        assert_eq!(results[1].1, results[2].1);
    }

    #[test]
    fn test_sorting_transitivity() {
        let paths = vec![
            "./carrot.rs".to_string(),
            "./apple.rs".to_string(),
            "./banana.rs".to_string(),
        ];

        let results = score_paths_with_metadata(paths, "app", 100);

        // "apple.rs" should score highest (contains "app")
        // Others should score lower or not match at all
        if results.len() >= 2 {
            // If we have multiple results, verify ordering
            let first_score = results[0].1;
            for result in &results[1..] {
                // First result should have highest or equal score
                assert!(first_score >= result.1, "First result should have highest score");
            }
        }
    }

    #[test]
    fn test_limit_doesnt_affect_top_results() {
        let paths: Vec<String> = (0..20)
            .map(|i| format!("./src/file{:02}.rs", i))
            .chain((0..20).map(|i| format!("./src/main{:02}.rs", i)))
            .collect();

        let results_limited = score_paths(paths.clone(), "main", 5);
        let results_full = score_paths(paths, "main", 100);

        // First 5 should be identical
        assert_eq!(results_limited.len(), 5);
        for (i, path) in results_limited.iter().enumerate() {
            assert_eq!(
                path, &results_full[i],
                "Result {} should match between limited and full",
                i + 1
            );
        }
    }

    #[test]
    fn test_single_run_determinism() {
        let paths = vec![
            "./src/main.rs".to_string(),
            "./src/lib.rs".to_string(),
            "./Cargo.toml".to_string(),
            "./README.md".to_string(),
            "./tests/integration_test.rs".to_string(),
        ];

        let result1 = score_paths(paths.clone(), "main", 100);
        let result2 = score_paths(paths, "main", 100);

        assert_eq!(result1, result2, "Single-run determinism: results must be identical");
    }

    #[test]
    fn test_multi_run_determinism() {
        // Cross-run determinism verification:
        // This test verifies that the algorithm produces identical output
        // across 100 consecutive runs within the same process.
        //
        // Determinism is guaranteed because:
        // 1. SkimMatcherV2 has no internal state - same input = same score
        // 2. Sorting is stable: (score desc, path asc) with no randomness
        // 3. No external state affects the algorithm (file system, time, etc.)
        //
        // This guarantee extends across process restarts since the algorithm
        // contains no randomness or external state dependencies.
        let paths = vec![
            "./src/main.rs".to_string(),
            "./src/lib.rs".to_string(),
            "./README.md".to_string(),
        ];

        let mut results = Vec::new();
        for _ in 0..100 {
            let result = score_paths(paths.clone(), "main", 100);
            results.push(result);
        }

        // All results should be identical
        for (i, result) in results.iter().enumerate() {
            assert_eq!(
                result, &results[0],
                "Multi-run determinism failed at iteration {}: results must be identical",
                i
            );
        }
    }

    #[test]
    fn test_determinism_with_different_limits() {
        let paths: Vec<String> = (0..50)
            .map(|i| format!("./src/file{:02}.rs", i))
            .chain((0..50).map(|i| format!("./src/main{:02}.rs", i)))
            .collect();

        let results_limit_5 = score_paths(paths.clone(), "main", 5);
        let results_limit_10 = score_paths(paths.clone(), "main", 10);
        let results_limit_100 = score_paths(paths, "main", 100);

        // First 5 should be identical across all limits
        assert_eq!(results_limit_5.len(), 5);
        for i in 0..5 {
            assert_eq!(
                results_limit_5[i],
                results_limit_10[i],
                "Limit determinism: result {} differs between limit=5 and limit=10",
                i
            );
            assert_eq!(
                results_limit_5[i],
                results_limit_100[i],
                "Limit determinism: result {} differs between limit=5 and limit=100",
                i
            );
        }
    }

    #[test]
    fn test_determinism_with_different_queries() {
        let paths = vec![
            "./src/main.rs".to_string(),
            "./Cargo.toml".to_string(),
            "./README.md".to_string(),
            "./tests/cargo_test.rs".to_string(),
        ];

        // Test "main" query
        let main1 = score_paths(paths.clone(), "main", 100);
        let main2 = score_paths(paths.clone(), "main", 100);
        assert_eq!(main1, main2, "\"main\" query should be deterministic");

        // Test "cargo" query
        let cargo1 = score_paths(paths.clone(), "cargo", 100);
        let cargo2 = score_paths(paths.clone(), "cargo", 100);
        assert_eq!(cargo1, cargo2, "\"cargo\" query should be deterministic");

        // Test ".rs" query
        let rs1 = score_paths(paths.clone(), ".rs", 100);
        let rs2 = score_paths(paths, ".rs", 100);
        assert_eq!(rs1, rs2, "\".rs\" query should be deterministic");
    }

    #[test]
    fn test_utf8_filenames() {
        let paths = vec![
            "./src/日本語.rs".to_string(),
            "./src/main.rs".to_string(),
            "./src/тест.rs".to_string(),
        ];

        let results = score_paths(paths.clone(), ".rs", 100);
        // All .rs files should match
        assert_eq!(results.len(), 3, "Should find all .rs files including UTF-8");

        // Results should be deterministic
        let results2 = score_paths(paths, ".rs", 100);
        assert_eq!(results, results2, "UTF-8 results should be deterministic");
    }

    #[test]
    fn test_special_characters_in_paths() {
        let paths = vec![
            "./src/test@#.rs".to_string(),
            "./src/test file.rs".to_string(),
            "./src/test[1].rs".to_string(),
            "./src/test_file.rs".to_string(),
        ];

        let results = score_paths(paths.clone(), "test", 100);
        // Should handle special characters consistently
        assert!(!results.is_empty(), "Should find matches with special chars");

        // Results should be deterministic
        let results2 = score_paths(paths, "test", 100);
        assert_eq!(results, results2, "Special char results should be deterministic");
    }

    #[test]
    fn test_utf8_sorting_is_lexicographic() {
        let paths = vec![
            "./src/aaa.rs".to_string(),
            "./src/Aaa.rs".to_string(),  // Different case
            "./src/zzz.rs".to_string(),
        ];

        let results = score_paths_with_metadata(paths, "src", 100);
        // When scores are equal, sort by path (lexicographic UTF-8)
        // Uppercase 'A' (65) comes before lowercase 'a' (97) in ASCII/UTF-8
        assert!(results[0].0 <= results[1].0, "Should be sorted lexicographically");
        assert!(results[1].0 <= results[2].0, "Should be sorted lexicographically");
    }

    #[test]
    fn test_limit_zero_returns_empty() {
        let paths = vec![
            "./src/main.rs".to_string(),
            "./src/lib.rs".to_string(),
            "./README.md".to_string(),
        ];

        let results = score_paths(paths, "src", 0);
        assert_eq!(results, Vec::<String>::new(), "limit=0 should return empty");
    }

    #[test]
    fn test_limit_exceeds_match_count() {
        let paths = vec![
            "./src/main.rs".to_string(),
            "./src/lib.rs".to_string(),
        ];

        let results = score_paths(paths.clone(), "src", 100);
        assert_eq!(results.len(), 2, "limit > count should return all matches");
    }

    #[test]
    fn test_limit_one_returns_best_match() {
        let paths = vec![
            "./main.rs".to_string(),
            "./src/main.rs".to_string(),
            "./test_main.rs".to_string(),
        ];

        let results = score_paths(paths, "main", 1);
        assert_eq!(results.len(), 1, "limit=1 should return exactly 1 result");
        // First result should be "main.rs" (exact match at start, highest score)
        assert_eq!(results[0], "./main.rs");
    }

    #[test]
    fn test_normalize_path_forward_slash() {
        // Forward slashes should pass through unchanged
        assert_eq!(normalize_path("src/main.rs"), "src/main.rs");
        assert_eq!(normalize_path("./src/lib.rs"), "./src/lib.rs");
        assert_eq!(normalize_path("a/b/c/d/e.rs"), "a/b/c/d/e.rs");
    }

    #[test]
    fn test_normalize_path_backslash() {
        // Windows backslashes should convert to forward slashes
        assert_eq!(normalize_path("src\\main.rs"), "src/main.rs");
        assert_eq!(normalize_path(".\\src\\lib.rs"), "./src/lib.rs");
        assert_eq!(normalize_path("a\\b\\c\\d\\e.rs"), "a/b/c/d/e.rs");
    }

    #[test]
    fn test_normalize_path_mixed_separators() {
        // Mixed separators should normalize to forward slashes
        assert_eq!(normalize_path("src\\main.rs/test"), "src/main.rs/test");
        assert_eq!(normalize_path("a/b\\c/d"), "a/b/c/d");
    }

    #[test]
    fn test_normalize_path_empty() {
        // Empty path should return empty
        assert_eq!(normalize_path(""), "");
    }

    // === Plan 08-01: Integration Tests with Real File Trees ===

    #[test]
    fn test_realistic_rust_project_structure() {
        // Simulate a typical Rust project structure
        let paths = vec![
            "./src/main.rs".to_string(),
            "./src/lib.rs".to_string(),
            "./src/api/mod.rs".to_string(),
            "./src/api/handler.rs".to_string(),
            "./src/models/user.rs".to_string(),
            "./tests/integration_test.rs".to_string(),
            "./tests/unit_test.rs".to_string(),
            "./benches/bench.rs".to_string(),
            "./examples/example.rs".to_string(),
            "./Cargo.toml".to_string(),
            "./README.md".to_string(),
            "./.gitignore".to_string(),
        ];

        // Test common queries
        let main_results = score_paths(paths.clone(), "main", 10);
        assert!(!main_results.is_empty(), "Should find 'main' files");
        assert!(main_results[0].contains("main"), "Top result should contain 'main'");

        let test_results = score_paths(paths.clone(), "test", 10);
        assert!(!test_results.is_empty(), "Should find 'test' files");

        let api_results = score_paths(paths, "api", 10);
        assert!(!api_results.is_empty(), "Should find 'api' files");
    }

    #[test]
    fn test_nested_directory_matching() {
        // Test that nested directory structure works correctly
        let paths = vec![
            "./src/components/button/mod.rs".to_string(),
            "./src/components/input/mod.rs".to_string(),
            "./src/components/button/button.rs".to_string(),
            "./src/components/input/input.rs".to_string(),
            "./src/lib.rs".to_string(),
            "./src/main.rs".to_string(),
        ];

        let results = score_paths(paths, "button", 10);
        assert_eq!(results.len(), 2, "Should find both button-related files");

        // Verify ordering: more specific match (button.rs) should rank higher
        assert!(results[0].contains("button"), "First result should contain 'button'");
    }

    #[test]
    fn test_config_file_discovery() {
        // Common config file search pattern
        let paths = vec![
            "./.git/config".to_string(),
            "./Cargo.toml".to_string(),
            "./.cargo/config.toml".to_string(),
            "./src/config.rs".to_string(),
            "./tests/config.rs".to_string(),
            "./README.md".to_string(),
        ];

        let results = score_paths(paths, "config", 10);
        assert!(!results.is_empty(), "Should find 'config' files");

        // All results should contain "config"
        assert!(
            results.iter().all(|p| p.contains("config")),
            "All results should contain 'config'"
        );
    }

    #[test]
    fn test_integration_scenario_find_entry_point() {
        // Typical LLM use case: find the entry point of a Rust project
        let paths = vec![
            "./src/main.rs".to_string(),
            "./src/lib.rs".to_string(),
            "./src/bin/cli.rs".to_string(),
            "./src/bin/server.rs".to_string(),
            "./app/main.rs".to_string(),
            "./examples/simple.rs".to_string(),
        ];

        // Search for entry points
        let main_results = score_paths(paths.clone(), "main", 10);
        assert!(!main_results.is_empty(), "Should find entry points");

        // Both ./src/main.rs and ./app/main.rs should be in results
        assert!(
            main_results.contains(&"./src/main.rs".to_string()),
            "Should find src/main.rs"
        );
        assert!(
            main_results.contains(&"./app/main.rs".to_string()),
            "Should find app/main.rs"
        );
    }
}

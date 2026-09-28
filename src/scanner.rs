use crate::models::{ExtractedIssue, ExtractedMetric, ExtractedTask};
use crate::toon::parse_toon_header;
use aho_corasick::{AhoCorasick, AhoCorasickBuilder};
use ignore::WalkBuilder;
use rayon::prelude::*;
use regex::Regex;
use std::fs;
use std::path::Path;
use std::sync::LazyLock;

static KEYWORD_MATCHER: LazyLock<AhoCorasick> = LazyLock::new(|| {
    let patterns = &[
        "todo", "fixme", "bug", "hack", "optimize", "refactor",
        "coverage", "cc", "complexity", "errors", "warnings", "performance",
    ];
    AhoCorasickBuilder::new()
        .ascii_case_insensitive(true)
        .build(patterns)
        .unwrap()
});

static ISSUE_PATTERNS: LazyLock<Vec<(&'static str, Regex, &'static str, &'static str)>> =
    LazyLock::new(|| {
        vec![
            (
                "todo",
                Regex::new(r"(?i)TODO\s*[:#]?\s*(.+)").unwrap(),
                "medium",
                "feature",
            ),
            (
                "fixme",
                Regex::new(r"(?i)FIXME\s*[:#]?\s*(.+)").unwrap(),
                "critical",
                "bug",
            ),
            (
                "bug",
                Regex::new(r"(?i)BUG\s*[:#]?\s*(.+)").unwrap(),
                "critical",
                "bug",
            ),
            (
                "hack",
                Regex::new(r"(?i)HACK\s*[:#]?\s*(.+)").unwrap(),
                "high",
                "technical_debt",
            ),
            (
                "optimize",
                Regex::new(r"(?i)OPTIMIZE\s*[:#]?\s*(.+)").unwrap(),
                "medium",
                "performance",
            ),
            (
                "refactor",
                Regex::new(r"(?i)REFACTOR\s*[:#]?\s*(.+)").unwrap(),
                "medium",
                "refactor",
            ),
            (
                "test",
                Regex::new(r"(?i)TEST\s*[:#]?\s*(.+)").unwrap(),
                "low",
                "test",
            ),
            (
                "doc",
                Regex::new(r"(?i)DOC\s*[:#]?\s*(.+)").unwrap(),
                "low",
                "documentation",
            ),
        ]
    });

static METRIC_PATTERNS: LazyLock<Vec<(&'static str, Regex)>> = LazyLock::new(|| {
    vec![
        ("coverage", Regex::new(r"(?i)coverage[:\s=]+(\d+\.?\d*)%?").unwrap()),
        ("cc", Regex::new(r"(?i)CC[=_]?(\d+\.?\d*)").unwrap()),
        ("complexity", Regex::new(r"(?i)complexity[:\s=]+(\d+\.?\d*)").unwrap()),
        ("errors", Regex::new(r"(?i)errors?[:\s=]+(\d+)").unwrap()),
        ("warnings", Regex::new(r"(?i)warnings?[:\s=]+(\d+)").unwrap()),
        ("tests", Regex::new(r"(?i)tests?[:\s=]+(\d+)").unwrap()),
        ("performance", Regex::new(r"(?i)(\d+\.?\d*)\s*(ms|sec|s)").unwrap()),
    ]
});

const EXCLUDED_DIRS: &[&str] = &[
    "__pycache__",
    ".git",
    "node_modules",
    ".pytest_cache",
    ".planfile_analysis",
    ".venv",
    "venv",
    ".env",
    "site-packages",
    "vendor",
    "third_party",
    "dist",
    "build",
    ".tox",
    ".nox",
    ".mypy_cache",
    ".ruff_cache",
    "htmlcov",
    ".coverage",
    "coverage",
    ".cache",
    ".gradle",
    "target",
    ".terraform",
    ".next",
    ".nuxt",
    ".svelte-kit",
    "bower_components",
    ".subactor",
    ".worktrees",
];

pub fn is_excluded_path(p: &Path) -> bool {
    for comp in p.components() {
        if let std::path::Component::Normal(c) = comp {
            let s = c.to_string_lossy();
            if EXCLUDED_DIRS.contains(&s.as_ref()) || s.ends_with(".egg-info") {
                return true;
            }
        }
    }
    false
}

pub fn analyze_file(
    path: &Path,
) -> (Vec<ExtractedIssue>, Vec<ExtractedMetric>, Vec<ExtractedTask>) {
    let mut issues = Vec::new();
    let mut metrics = Vec::new();
    let tasks = Vec::new();

    let content = match fs::read_to_string(path) {
        Ok(c) => c,
        Err(_) => return (issues, metrics, tasks),
    };

    let path_str = path.to_string_lossy().to_string();

    // TOON file header check
    if path_str.ends_with(".toon.yaml") || path_str.ends_with(".toon.yml") {
        if let Some(first_line) = content.lines().next() {
            parse_toon_header(first_line, &path_str, &mut metrics, &mut issues);
        }
    }

    // Line-by-line pattern matching
    for (line_idx, line) in content.lines().enumerate() {
        if !KEYWORD_MATCHER.is_match(line) {
            continue;
        }
        let line_num = line_idx + 1;

        // Issues
        for (pattern_name, re, priority, category) in ISSUE_PATTERNS.iter() {
            if let Some(caps) = re.captures(line) {
                let desc = caps[1].trim().to_string();
                let short_desc = if desc.chars().count() > 50 {
                    format!("{}...", desc.chars().take(50).collect::<String>())
                } else {
                    desc.clone()
                };

                issues.push(ExtractedIssue {
                    name: format!("{}: {}", uppercase_first(pattern_name), short_desc),
                    description: desc,
                    priority: priority.to_string(),
                    category: category.to_string(),
                    file_path: path_str.clone(),
                    line_number: Some(line_num),
                    effort_estimate: None,
                    tags: vec![pattern_name.to_string()],
                });
            }
        }

        // Metrics
        for (metric_name, re) in METRIC_PATTERNS.iter() {
            if let Some(caps) = re.captures(line) {
                if let Ok(val) = caps[1].parse::<f64>() {
                    let (threshold, status) = match *metric_name {
                        "coverage" => (
                            Some(80.0),
                            Some(if val < 80.0 { "warning" } else { "good" }.to_string()),
                        ),
                        "cc" | "complexity" => (
                            Some(10.0),
                            Some(if val > 10.0 { "warning" } else { "good" }.to_string()),
                        ),
                        "errors" => (
                            Some(0.0),
                            Some(if val > 0.0 { "critical" } else { "good" }.to_string()),
                        ),
                        "warnings" => (
                            Some(0.0),
                            Some(if val > 0.0 { "warning" } else { "good" }.to_string()),
                        ),
                        _ => (None, None),
                    };

                    metrics.push(ExtractedMetric {
                        name: metric_name.to_string(),
                        value: val,
                        threshold,
                        status,
                        file_path: Some(path_str.clone()),
                    });
                }
            }
        }
    }

    (issues, metrics, tasks)
}

fn uppercase_first(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        None => String::new(),
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
    }
}

pub fn scan_directory_parallel(
    root: &Path,
) -> (Vec<ExtractedIssue>, Vec<ExtractedMetric>, Vec<ExtractedTask>) {
    let mut builder = WalkBuilder::new(root);
    builder
        .hidden(true)
        .git_ignore(true)
        .git_global(true)
        .git_exclude(true)
        .parents(true);

    let walker = builder.build();

    // 1. Zbierz pliki do analizy
    let mut files = Vec::new();
    for entry in walker.flatten() {
        let p = entry.path();
        if p.is_file() && !is_excluded_path(p) {
            // Skanuj tylko pliki tekstowe/kodu źródłowego
            if let Some(ext) = p.extension() {
                let ext_str = ext.to_string_lossy().to_lowercase();
                if matches!(
                    ext_str.as_str(),
                    "py" | "rs"
                        | "js"
                        | "ts"
                        | "jsx"
                        | "tsx"
                        | "go"
                        | "java"
                        | "c"
                        | "cpp"
                        | "h"
                        | "hpp"
                        | "yaml"
                        | "yml"
                        | "json"
                        | "md"
                        | "sh"
                        | "toml"
                ) {
                    files.push(p.to_path_buf());
                }
            }
        }
    }

    // 2. Przetwórz równolegle przez Rayon
    let results: Vec<_> = files.par_iter().map(|f| analyze_file(f)).collect();

    let mut all_issues = Vec::new();
    let mut all_metrics = Vec::new();
    let mut all_tasks = Vec::new();

    for (issues, metrics, tasks) in results {
        all_issues.extend(issues);
        all_metrics.extend(metrics);
        all_tasks.extend(tasks);
    }

    (all_issues, all_metrics, all_tasks)
}

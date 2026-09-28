use crate::models::{ExtractedIssue, ExtractedMetric};
use regex::Regex;
use std::sync::LazyLock;

static CC_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"CC̄=(\d+\.?\d*)").unwrap());
static CRITICAL_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"critical:(\d+)").unwrap());

pub fn parse_toon_header(
    line: &str,
    file_path: &str,
    metrics: &mut Vec<ExtractedMetric>,
    issues: &mut Vec<ExtractedIssue>,
) {
    if let Some(caps) = CC_RE.captures(line) {
        if let Ok(cc_val) = caps[1].parse::<f64>() {
            let status = if cc_val <= 3.0 {
                "good"
            } else if cc_val <= 5.0 {
                "warning"
            } else {
                "critical"
            };

            metrics.push(ExtractedMetric {
                name: "Average Cyclomatic Complexity".to_string(),
                value: cc_val,
                threshold: Some(3.0),
                status: Some(status.to_string()),
                file_path: Some(file_path.to_string()),
            });

            if cc_val > 3.5 {
                let priority = if cc_val > 4.5 { "high" } else { "medium" };
                issues.push(ExtractedIssue {
                    name: format!("Reduce average CC from {:.1} to ≤ 3.5", cc_val),
                    description: "Project has high average cyclomatic complexity".to_string(),
                    priority: priority.to_string(),
                    category: "refactor".to_string(),
                    file_path: file_path.to_string(),
                    line_number: Some(1),
                    effort_estimate: Some(format!("{}h", ((cc_val - 3.5) * 10.0) as usize)),
                    tags: vec!["complexity".to_string(), "quality".to_string()],
                });
            }
        }
    }

    if let Some(caps) = CRITICAL_RE.captures(line) {
        if let Ok(count) = caps[1].parse::<usize>() {
            metrics.push(ExtractedMetric {
                name: "Critical Functions".to_string(),
                value: count as f64,
                threshold: Some(0.0),
                status: Some(if count > 0 { "critical" } else { "good" }.to_string()),
                file_path: Some(file_path.to_string()),
            });

            if count > 0 {
                issues.push(ExtractedIssue {
                    name: format!("Refactor {} critical functions", count),
                    description: "Functions with CC > 15 need refactoring".to_string(),
                    priority: "critical".to_string(),
                    category: "refactor".to_string(),
                    file_path: file_path.to_string(),
                    line_number: Some(1),
                    effort_estimate: Some(format!("{}h", count * 4)),
                    tags: vec!["complexity".to_string(), "critical".to_string()],
                });
            }
        }
    }
}

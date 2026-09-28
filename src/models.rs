use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractedIssue {
    pub name: String,
    pub description: String,
    pub priority: String, // critical, high, medium, low
    pub category: String, // bug, feature, refactor, test, documentation, technical_debt
    pub file_path: String,
    pub line_number: Option<usize>,
    pub effort_estimate: Option<String>,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractedMetric {
    pub name: String,
    pub value: f64,
    pub threshold: Option<f64>,
    pub status: Option<String>, // good, warning, critical
    pub file_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractedTask {
    pub name: String,
    pub description: String,
    pub r#type: String, // development, testing, review, documentation
    pub dependencies: Vec<String>,
    pub acceptance_criteria: Vec<String>,
}

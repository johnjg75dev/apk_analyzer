// src/analysis/permission_analyzer.rs
use crate::analysis::{Permission, AndroidManifest};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PermissionRisk {
    pub permission: String,
    pub risk_level: RiskLevel,
    pub description: String,
    pub affected_data: Vec<String>,
    pub mitigations: Vec<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum RiskLevel {
    Critical,
    High,
    Medium,
    Low,
}

pub struct PermissionAnalyzer;

impl PermissionAnalyzer {
    pub fn analyze_manifest(manifest: &AndroidManifest) -> Vec<PermissionRisk> {
        let mut risks = Vec::new();

        for perm in &manifest.permissions {
            if let Some(risk) = Self::assess_permission(&perm.name, &perm.protection_level) {
                risks.push(risk);
            }
        }

        risks.sort_by(|a, b| {
            let a_level = match a.risk_level {
                RiskLevel::Critical => 0,
                RiskLevel::High => 1,
                RiskLevel::Medium => 2,
                RiskLevel::Low => 3,
            };
            let b_level = match b.risk_level {
                RiskLevel::Critical => 0,
                RiskLevel::High => 1,
                RiskLevel::Medium => 2,
                RiskLevel::Low => 3,
            };
            a_level.cmp(&b_level)
        });

        risks
    }

    fn assess_permission(perm_name: &str, protection_level: &str) -> Option<PermissionRisk> {
        let perm = perm_name.replace("android.permission.", "");

        let (risk_level, description, affected_data, mitigations) = match perm.as_str() {
            // CRITICAL
            "RECORD_AUDIO" => (
                RiskLevel::Critical,
                "Allows recording audio without user interaction",
                vec!["Audio data from microphone".to_string()],
                vec![
                    "Request permission explicitly".to_string(),
                    "Check permission at runtime".to_string(),
                    "Provide visual indicator when recording".to_string(),
                ],
            ),
            "CAMERA" => (
                RiskLevel::Critical,
                "Allows access to device camera",
                vec!["Video from camera".to_string()],
                vec![
                    "Request runtime permission".to_string(),
                    "Inform user about camera usage".to_string(),
                ],
            ),
            "ACCESS_FINE_LOCATION" => (
                RiskLevel::Critical,
                "Allows precise location tracking",
                vec!["GPS coordinates".to_string()],
                vec![
                    "Request runtime permission".to_string(),
                    "Allow location sharing toggle".to_string(),
                    "Collect location data only when needed".to_string(),
                ],
            ),
            // HIGH
            "READ_CONTACTS" => (
                RiskLevel::High,
                "Access to user contacts",
                vec!["Contact information".to_string()],
                vec![
                    "Request permission at runtime".to_string(),
                    "Encrypt data in transit".to_string(),
                ],
            ),
            "READ_SMS" | "RECEIVE_SMS" => (
                RiskLevel::High,
                "Access to SMS messages",
                vec!["SMS content and metadata".to_string()],
                vec!["Consider alternative authentication methods".to_string()],
            ),
            "READ_CALL_LOG" => (
                RiskLevel::High,
                "Access to call history",
                vec!["Call logs and durations".to_string()],
                vec!["Minimize data collection".to_string()],
            ),
            // MEDIUM
            "INTERNET" => (
                RiskLevel::Medium,
                "Network connectivity",
                vec!["All network traffic".to_string()],
                vec![
                    "Use HTTPS for data transmission".to_string(),
                    "Implement certificate pinning".to_string(),
                ],
            ),
            "WRITE_EXTERNAL_STORAGE" => (
                RiskLevel::Medium,
                "Write to device storage",
                vec!["Files on external storage".to_string()],
                vec!["Use scoped storage (Android 11+)".to_string()],
            ),
            // LOW
            "VIBRATE" => (
                RiskLevel::Low,
                "Control device vibration",
                vec![],
                vec![],
            ),
            _ => return None,
        };

        Some(PermissionRisk {
            permission: perm_name.to_string(),
            risk_level,
            description: description.to_string(),
            affected_data,
            mitigations,
        })
    }

    pub fn calculate_risk_score(risks: &[PermissionRisk]) -> f64 {
        let mut score = 0.0;
        for risk in risks {
            match risk.risk_level {
                RiskLevel::Critical => score += 10.0,
                RiskLevel::High => score += 5.0,
                RiskLevel::Medium => score += 2.0,
                RiskLevel::Low => score += 0.5,
            }
        }
        (score / (risks.len() as f64 + 1.0)).min(100.0)
    }
}

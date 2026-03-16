// src/analysis/threat_detection.rs
use crate::analysis::{ClassInfo, MethodInfo, CallType};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThreatAlert {
    pub threat_type: ThreatType,
    pub severity: Severity,
    pub class: String,
    pub method: Option<String>,
    pub description: String,
    pub recommendation: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Critical = 4,
    High = 3,
    Medium = 2,
    Low = 1,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ThreatType {
    WeakCrypto,
    InsecureStorage,
    SqlInjection,
    UnvalidatedIntents,
    ExportedComponents,
    HardcodedSecrets,
    DynamicCodeLoading,
    ReflectionAbuse,
    NativeCodeCalls,
    UnencryptedCommunication,
}

pub struct ThreatDetector;

impl ThreatDetector {
    pub fn scan(classes: &[ClassInfo]) -> Vec<ThreatAlert> {
        let mut alerts = Vec::new();

        for class in classes {
            alerts.extend(Self::detect_weak_crypto(class));
            alerts.extend(Self::detect_insecure_storage(class));
            alerts.extend(Self::detect_code_injection(class));
            alerts.extend(Self::detect_dynamic_loading(class));
            alerts.extend(Self::detect_native_code(class));
        }

        alerts.sort_by(|a, b| b.severity.cmp(&a.severity));
        alerts
    }

    fn detect_weak_crypto(class: &ClassInfo) -> Vec<ThreatAlert> {
        let mut alerts = Vec::new();

        const WEAK_CRYPTO_PATTERNS: &[&str] = &["MD5", "SHA1", "DES", "RC4", "ECB"];
        const WEAK_RANDOM: &[&str] = &["Random()", "Math.random"];

        for method in &class.methods {
            for pattern in WEAK_CRYPTO_PATTERNS {
                if method.name.contains(pattern) || method.signature.contains(pattern) {
                    alerts.push(ThreatAlert {
                        threat_type: ThreatType::WeakCrypto,
                        severity: Severity::High,
                        class: class.full_name.clone(),
                        method: Some(method.name.clone()),
                        description: format!("Uses weak cryptographic algorithm: {}", pattern),
                        recommendation: "Use AES-256 with authenticated encryption (AES-GCM)".to_string(),
                    });
                }
            }

            for pattern in WEAK_RANDOM {
                if method.signature.contains(pattern) {
                    alerts.push(ThreatAlert {
                        threat_type: ThreatType::WeakCrypto,
                        severity: Severity::High,
                        class: class.full_name.clone(),
                        method: Some(method.name.clone()),
                        description: "Uses weak random number generator".to_string(),
                        recommendation: "Use SecureRandom for cryptographic operations".to_string(),
                    });
                }
            }
        }

        alerts
    }

    fn detect_insecure_storage(class: &ClassInfo) -> Vec<ThreatAlert> {
        let mut alerts = Vec::new();

        const INSECURE_STORAGE_PATTERNS: &[(&str, &str)] = &[
            ("SharedPreferences", "Unencrypted shared preferences"),
            ("SQLiteDatabase", "Unencrypted SQLite database"),
            ("FileOutputStream", "Writing to unencrypted file"),
            ("getExternalFilesDir", "Storing sensitive data on external storage"),
        ];

        for method in &class.methods {
            for (pattern, description) in INSECURE_STORAGE_PATTERNS {
                if method.signature.contains(pattern) || method.name.contains(pattern) {
                    alerts.push(ThreatAlert {
                        threat_type: ThreatType::InsecureStorage,
                        severity: if method.signature.contains("getExternalFilesDir") {
                            Severity::Critical
                        } else {
                            Severity::High
                        },
                        class: class.full_name.clone(),
                        method: Some(method.name.clone()),
                        description: description.to_string(),
                        recommendation: "Use EncryptedSharedPreferences or Android Keystore".to_string(),
                    });
                }
            }
        }

        alerts
    }

    fn detect_code_injection(class: &ClassInfo) -> Vec<ThreatAlert> {
        let mut alerts = Vec::new();

        const INJECTION_PATTERNS: &[&str] = &[
            "SQL",
            "query",
            "execute",
            "rawQuery",
            "JavaScript",
            "eval",
            "ProcessBuilder",
            "Runtime.exec",
        ];

        for method in &class.methods {
            for call in &method.calls {
                for pattern in INJECTION_PATTERNS {
                    if call.target_method.contains(pattern) {
                        alerts.push(ThreatAlert {
                            threat_type: ThreatType::SqlInjection,
                            severity: if pattern.contains("SQL") {
                                Severity::Critical
                            } else {
                                Severity::High
                            },
                            class: class.full_name.clone(),
                            method: Some(method.name.clone()),
                            description: format!("Potential code injection via {}", pattern),
                            recommendation: "Use parameterized queries and input validation".to_string(),
                        });
                    }
                }
            }
        }

        alerts
    }

    fn detect_dynamic_loading(class: &ClassInfo) -> Vec<ThreatAlert> {
        let mut alerts = Vec::new();

        const DYNAMIC_LOAD_PATTERNS: &[&str] = &[
            "forName",
            "getMethod",
            "getField",
            "loadLibrary",
            "System.load",
            "DexClassLoader",
            "PathClassLoader",
        ];

        for method in &class.methods {
            for pattern in DYNAMIC_LOAD_PATTERNS {
                if method.signature.contains(pattern) {
                    alerts.push(ThreatAlert {
                        threat_type: ThreatType::DynamicCodeLoading,
                        severity: Severity::High,
                        class: class.full_name.clone(),
                        method: Some(method.name.clone()),
                        description: format!(
                            "Dynamic code loading detected: {} - potential for code injection",
                            pattern
                        ),
                        recommendation: "Avoid dynamic code loading; validate all inputs".to_string(),
                    });
                }
            }
        }

        alerts
    }

    fn detect_native_code(class: &ClassInfo) -> Vec<ThreatAlert> {
        let mut alerts = Vec::new();

        for method in &class.methods {
            if method.is_native {
                alerts.push(ThreatAlert {
                    threat_type: ThreatType::NativeCodeCalls,
                    severity: Severity::Medium,
                    class: class.full_name.clone(),
                    method: Some(method.name.clone()),
                    description: "Native code used - harder to analyze for vulnerabilities".to_string(),
                    recommendation: "Review native code separately with tools like Ghidra or IDA".to_string(),
                });
            }
        }

        alerts
    }

    pub fn calculate_threat_score(alerts: &[ThreatAlert]) -> f64 {
        let mut score = 0.0;
        for alert in alerts {
            score += match alert.severity {
                Severity::Critical => 10.0,
                Severity::High => 5.0,
                Severity::Medium => 2.0,
                Severity::Low => 0.5,
            };
        }
        (score / (alerts.len() as f64 + 1.0)).min(100.0)
    }
}

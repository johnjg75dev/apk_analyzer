// src/analysis/dataflow.rs
use crate::analysis::{ClassInfo, MethodInfo, MethodCall};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataFlowEdge {
    pub source: String,
    pub sink: String,
    pub path: Vec<String>,
    pub sensitive_data: Vec<String>,
    pub risk_level: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaintSource {
    pub class: String,
    pub method: String,
    pub data_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaintSink {
    pub class: String,
    pub method: String,
    pub operation: String,
}

pub struct DataFlowAnalyzer;

impl DataFlowAnalyzer {
    pub fn identify_taint_sources(classes: &[ClassInfo]) -> Vec<TaintSource> {
        let mut sources = Vec::new();

        const SOURCE_METHODS: &[(&str, &str)] = &[
            ("getLocation", "Location"),
            ("getContactData", "ContactData"),
            ("getCallLog", "CallLog"),
            ("getDeviceId", "DeviceId"),
            ("getSerialNumber", "SerialNumber"),
            ("readSmsMessage", "SMSData"),
            ("recordAudio", "AudioData"),
            ("captureImage", "ImageData"),
        ];

        for class in classes {
            for method in &class.methods {
                for (source_method, data_type) in SOURCE_METHODS {
                    if method.name.contains(source_method) {
                        sources.push(TaintSource {
                            class: class.full_name.clone(),
                            method: method.name.clone(),
                            data_type: data_type.to_string(),
                        });
                    }
                }
            }
        }

        sources
    }

    pub fn identify_taint_sinks(classes: &[ClassInfo]) -> Vec<TaintSink> {
        let mut sinks = Vec::new();

        const SINK_METHODS: &[(&str, &str)] = &[
            ("startActivity", "Intent"),
            ("sendBroadcast", "Broadcast"),
            ("startService", "Service"),
            ("write", "FileWrite"),
            ("log", "Logging"),
            ("sendData", "NetworkSend"),
            ("uploadFile", "Upload"),
            ("savePreference", "PreferenceStorage"),
        ];

        for class in classes {
            for method in &class.methods {
                for (sink_method, operation) in SINK_METHODS {
                    if method.name.contains(sink_method) {
                        sinks.push(TaintSink {
                            class: class.full_name.clone(),
                            method: method.name.clone(),
                            operation: operation.to_string(),
                        });
                    }
                }
            }
        }

        sinks
    }

    pub fn build_dataflow_graph(
        classes: &[ClassInfo],
        sources: &[TaintSource],
        sinks: &[TaintSink],
    ) -> Vec<DataFlowEdge> {
        let mut edges = Vec::new();
        let mut call_graph: HashMap<String, Vec<String>> = HashMap::new();

        // Build call graph
        for class in classes {
            for method in &class.methods {
                let caller = format!("{}::{}", class.full_name, method.name);
                for call in &method.calls {
                    let callee = format!("{}::{}", call.target_class, call.target_method);
                    call_graph
                        .entry(caller.clone())
                        .or_insert_with(Vec::new)
                        .push(callee);
                }
            }
        }

        // Find paths from sources to sinks
        for source in sources {
            let source_id = format!("{}::{}", source.class, source.method);

            for sink in sinks {
                let sink_id = format!("{}::{}", sink.class, sink.method);

                if let Some(path) = Self::find_path(&source_id, &sink_id, &call_graph) {
                    edges.push(DataFlowEdge {
                        source: source_id.clone(),
                        sink: sink_id.clone(),
                        path,
                        sensitive_data: vec![source.data_type.clone()],
                        risk_level: Self::assess_risk(&source.data_type, &sink.operation),
                    });
                }
            }
        }

        edges
    }

    fn find_path(
        source: &str,
        sink: &str,
        graph: &HashMap<String, Vec<String>>,
    ) -> Option<Vec<String>> {
        let mut visited = std::collections::HashSet::new();
        let mut queue = VecDeque::new();
        let mut parent = HashMap::new();

        queue.push_back(source.to_string());
        visited.insert(source.to_string());

        while let Some(current) = queue.pop_front() {
            if current == sink {
                let mut path = vec![current.clone()];
                let mut node = current;

                while let Some(p) = parent.get(&node) {
                    path.push(p.clone());
                    node = p.clone();
                }

                path.reverse();
                return Some(path);
            }

            if let Some(neighbors) = graph.get(&current) {
                for neighbor in neighbors {
                    if !visited.contains(neighbor) {
                        visited.insert(neighbor.clone());
                        parent.insert(neighbor.clone(), current.clone());
                        queue.push_back(neighbor.clone());
                    }
                }
            }
        }

        None
    }

    fn assess_risk(data_type: &str, operation: &str) -> u32 {
        match (data_type, operation) {
            ("Location", "NetworkSend") => 100,
            ("ContactData", "Upload") => 95,
            ("SMSData", "FileWrite") => 90,
            ("DeviceId", _) => 85,
            (_, "NetworkSend") => 70,
            (_, "Upload") => 60,
            (_, "FileWrite") => 50,
            (_, "Logging") => 30,
            _ => 20,
        }
    }

    pub fn detect_information_leakage(classes: &[ClassInfo]) -> Vec<String> {
        let mut leakage_patterns = Vec::new();

        const LEAKAGE_INDICATORS: &[(&str, &str)] = &[
            ("Log.d", "Debug logging - may expose sensitive data"),
            ("Log.w", "Warning logging - may expose sensitive data"),
            ("toString()", "toString override - may expose secrets"),
            ("printStackTrace", "Stack trace printing - may leak info"),
            ("System.out", "System output - uncontrolled logging"),
            ("sendBroadcast", "Sending data via broadcast - no encryption"),
        ];

        for class in classes {
            for method in &class.methods {
                for call in &method.calls {
                    for (indicator, description) in LEAKAGE_INDICATORS {
                        if call.target_method.contains(indicator) {
                            leakage_patterns.push(format!(
                                "{}::{} -> {} ({})",
                                class.full_name, method.name, indicator, description
                            ));
                        }
                    }
                }
            }
        }

        leakage_patterns
    }
}

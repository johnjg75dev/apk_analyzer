// src/analysis/mod.rs
pub mod dex_parser;
pub mod class_analyzer;
pub mod call_graph;
pub mod manifest;
pub mod semantic_graph;

pub use dex_parser::DexParser;
pub use class_analyzer::ClassAnalyzer;
pub use call_graph::CallGraphBuilder;
pub use manifest::ManifestParser;
pub use semantic_graph::SemanticGraph;

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisResult {
    pub classes: Vec<ClassInfo>,
    pub call_graph: CallGraph,
    pub manifest: AndroidManifest,
    pub statistics: AnalysisStats,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClassInfo {
    pub name: String,
    pub package: String,
    pub full_name: String,
    pub super_class: Option<String>,
    pub interfaces: Vec<String>,
    pub methods: Vec<MethodInfo>,
    pub fields: Vec<FieldInfo>,
    pub access_flags: u32,
    pub is_abstract: bool,
    pub is_interface: bool,
    pub is_final: bool,
    pub source_file: Option<String>,
    pub complexity_score: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MethodInfo {
    pub name: String,
    pub signature: String,
    pub return_type: String,
    pub parameters: Vec<Parameter>,
    pub access_flags: u32,
    pub is_abstract: bool,
    pub is_static: bool,
    pub is_final: bool,
    pub is_native: bool,
    pub cyclomatic_complexity: u32,
    pub calls: Vec<MethodCall>,
    pub bytecode_size: u32,
    pub line_number: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Parameter {
    pub name: String,
    pub type_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MethodCall {
    pub target_class: String,
    pub target_method: String,
    pub call_type: CallType,
    pub line_number: Option<u32>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum CallType {
    #[serde(rename = "invoke_virtual")]
    InvokeVirtual,
    #[serde(rename = "invoke_direct")]
    InvokeDirect,
    #[serde(rename = "invoke_static")]
    InvokeStatic,
    #[serde(rename = "invoke_interface")]
    InvokeInterface,
    #[serde(rename = "invoke_super")]
    InvokeSuper,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldInfo {
    pub name: String,
    pub type_name: String,
    pub access_flags: u32,
    pub is_static: bool,
    pub is_final: bool,
    pub initial_value: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CallGraph {
    pub nodes: Vec<CallGraphNode>,
    pub edges: Vec<CallGraphEdge>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CallGraphNode {
    pub id: String,
    pub class_name: String,
    pub method_name: String,
    pub call_count: u32,
    pub is_entry_point: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CallGraphEdge {
    pub from_id: String,
    pub to_id: String,
    pub call_type: CallType,
    pub count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AndroidManifest {
    pub package_name: String,
    pub version_code: u32,
    pub version_name: String,
    pub target_sdk: u32,
    pub min_sdk: u32,
    pub permissions: Vec<Permission>,
    pub activities: Vec<Component>,
    pub services: Vec<Component>,
    pub broadcast_receivers: Vec<Component>,
    pub content_providers: Vec<Component>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Permission {
    pub name: String,
    pub protection_level: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Component {
    pub name: String,
    pub full_name: String,
    pub exported: bool,
    pub enabled: bool,
    pub intent_filters: Vec<IntentFilter>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IntentFilter {
    pub actions: Vec<String>,
    pub categories: Vec<String>,
    pub data_schemes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisStats {
    pub total_classes: u32,
    pub total_methods: u32,
    pub total_fields: u32,
    pub entry_points: u32,
    pub avg_complexity: f64,
    pub max_complexity: f64,
    pub cyclomatic_complexity_distribution: Vec<(u32, u32)>,
}

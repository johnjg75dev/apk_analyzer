// src-tauri/src/main.rs
#![cfg_attr(all(not(debug_assertions), target_os = "windows"), windows_subsystem = "windows")]

mod analysis;
mod commands;

use tauri::{Manager, State};
use std::sync::Arc;
use parking_lot::RwLock;
use tokio::sync::mpsc;

type AnalysisState = Arc<RwLock<Option<analysis::AnalysisResult>>>;

#[tauri::command]
async fn load_apk(
    path: String,
    state: State<'_, AnalysisState>,
) -> Result<analysis::AnalysisResult, String> {
    let result = commands::load_and_analyze(&path)
        .await
        .map_err(|e| e.to_string())?;

    *state.write() = Some(result.clone());
    Ok(result)
}

#[tauri::command]
async fn get_class_details(
    class_name: String,
    state: State<'_, AnalysisState>,
) -> Result<Option<analysis::ClassInfo>, String> {
    let state = state.read();
    if let Some(analysis) = state.as_ref() {
        Ok(analysis
            .classes
            .iter()
            .find(|c| c.full_name == class_name)
            .cloned())
    } else {
        Ok(None)
    }
}

#[tauri::command]
async fn search_classes(
    query: String,
    state: State<'_, AnalysisState>,
) -> Result<Vec<analysis::ClassInfo>, String> {
    let state = state.read();
    if let Some(analysis) = state.as_ref() {
        let results: Vec<_> = analysis
            .classes
            .iter()
            .filter(|c| {
                c.name.to_lowercase().contains(&query.to_lowercase())
                    || c.full_name.to_lowercase().contains(&query.to_lowercase())
            })
            .take(100)
            .cloned()
            .collect();
        Ok(results)
    } else {
        Ok(Vec::new())
    }
}

#[tauri::command]
async fn get_call_graph(
    state: State<'_, AnalysisState>,
) -> Result<analysis::CallGraph, String> {
    let state = state.read();
    if let Some(analysis) = state.as_ref() {
        Ok(analysis.call_graph.clone())
    } else {
        Err("No APK loaded".to_string())
    }
}

#[tauri::command]
async fn get_manifest(
    state: State<'_, AnalysisState>,
) -> Result<analysis::AndroidManifest, String> {
    let state = state.read();
    if let Some(analysis) = state.as_ref() {
        Ok(analysis.manifest.clone())
    } else {
        Err("No APK loaded".to_string())
    }
}

#[tauri::command]
async fn get_statistics(
    state: State<'_, AnalysisState>,
) -> Result<analysis::AnalysisStats, String> {
    let state = state.read();
    if let Some(analysis) = state.as_ref() {
        Ok(analysis.statistics.clone())
    } else {
        Err("No APK loaded".to_string())
    }
}

#[tauri::command]
async fn trace_call_path(
    from: String,
    to: String,
    state: State<'_, AnalysisState>,
) -> Result<Option<Vec<String>>, String> {
    let state = state.read();
    if let Some(analysis) = state.as_ref() {
        Ok(analysis::CallGraphBuilder::trace_path(&analysis.call_graph, &from, &to))
    } else {
        Err("No APK loaded".to_string())
    }
}

#[tauri::command]
async fn get_inheritance_hierarchy(
    state: State<'_, AnalysisState>,
) -> Result<std::collections::HashMap<String, Vec<String>>, String> {
    let state = state.read();
    if let Some(analysis) = state.as_ref() {
        Ok(analysis::ClassAnalyzer::build_inheritance_hierarchy(&analysis.classes))
    } else {
        Err("No APK loaded".to_string())
    }
}

fn main() {
    tauri::Builder::default()
        .manage(Arc::new(RwLock::new(None::<analysis::AnalysisResult>)))
        .invoke_handler(tauri::generate_handler![
            load_apk,
            get_class_details,
            search_classes,
            get_call_graph,
            get_manifest,
            get_statistics,
            trace_call_path,
            get_inheritance_hierarchy,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

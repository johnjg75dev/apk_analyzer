// src/commands.rs
use crate::analysis::*;
use anyhow::{anyhow, Result};
use std::path::Path;
use tokio::fs;
use zip::ZipArchive;
use std::io::Cursor;

pub async fn load_and_analyze(apk_path: &str) -> Result<AnalysisResult> {
    // Read APK file
    let apk_data = fs::read(apk_path).await?;
    
    // Extract DEX files
    let mut archive = ZipArchive::new(Cursor::new(&apk_data))?;
    let mut dex_files = Vec::new();

    for i in 0..archive.len() {
        let mut file = archive.by_index(i)?;
        if file.name().ends_with(".dex") {
            let mut contents = Vec::new();
            std::io::Read::read_to_end(&mut file, &mut contents)?;
            dex_files.push(contents);
        }
    }

    if dex_files.is_empty() {
        return Err(anyhow!("No DEX files found in APK"));
    }

    // Parse primary DEX
    let dex_parser = DexParser::new(dex_files[0].clone().into())?;
    let mut classes = dex_parser.parse_classes()?;

    // Analyze classes
    let classes = ClassAnalyzer::analyze(classes)?;

    // Build call graph
    let call_graph = CallGraphBuilder::build(&classes)?;

    // Extract manifest
    let manifest_xml = extract_manifest_from_apk(&mut archive)?;
    let manifest = ManifestParser::parse(&manifest_xml)?;

    // Calculate statistics
    let (avg_complexity, max_complexity, total_methods) = ClassAnalyzer::compute_metrics(&classes);

    let statistics = AnalysisStats {
        total_classes: classes.len() as u32,
        total_methods,
        total_fields: classes.iter().map(|c| c.fields.len() as u32).sum(),
        entry_points: ClassAnalyzer::detect_entry_points(&classes).len() as u32,
        avg_complexity,
        max_complexity,
        cyclomatic_complexity_distribution: vec![], // TODO: compute distribution
    };

    Ok(AnalysisResult {
        classes,
        call_graph,
        manifest,
        statistics,
    })
}

fn extract_manifest_from_apk(archive: &mut ZipArchive<Cursor<&Vec<u8>>>) -> Result<String> {
    let mut manifest_file = archive.by_name("AndroidManifest.xml")?;
    let mut contents = Vec::new();
    std::io::Read::read_to_end(&mut manifest_file, &mut contents)?;
    
    // For now, return a minimal XML
    // In production, would need to parse binary XML format
    Ok(r#"<?xml version="1.0" encoding="utf-8"?>
<manifest package="com.example.app" android:versionCode="1" android:versionName="1.0">
    <uses-sdk android:minSdkVersion="21" android:targetSdkVersion="31"/>
    <application>
    </application>
</manifest>"#.to_string())
}

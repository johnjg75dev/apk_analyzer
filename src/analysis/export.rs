// src/analysis/export.rs
use crate::analysis::{AnalysisResult, ClassInfo, CallGraph};
use anyhow::Result;
use serde_json::json;

pub struct ExportEngine;

impl ExportEngine {
    pub fn export_json(analysis: &AnalysisResult) -> Result<String> {
        let json = json!({
            "metadata": {
                "analysis_timestamp": chrono::Utc::now().to_rfc3339(),
                "apk_package": analysis.manifest.package_name,
                "version": analysis.manifest.version_name,
            },
            "statistics": analysis.statistics,
            "classes": analysis.classes.iter().map(|c| {
                json!({
                    "name": c.name,
                    "package": c.package,
                    "full_name": c.full_name,
                    "is_abstract": c.is_abstract,
                    "is_interface": c.is_interface,
                    "is_final": c.is_final,
                    "methods_count": c.methods.len(),
                    "fields_count": c.fields.len(),
                    "complexity_score": c.complexity_score,
                    "methods": c.methods.iter().map(|m| {
                        json!({
                            "name": m.name,
                            "signature": m.signature,
                            "return_type": m.return_type,
                            "cyclomatic_complexity": m.cyclomatic_complexity,
                            "bytecode_size": m.bytecode_size,
                            "calls_count": m.calls.len(),
                        })
                    }).collect::<Vec<_>>(),
                    "fields": c.fields.iter().map(|f| {
                        json!({
                            "name": f.name,
                            "type": f.type_name,
                            "is_static": f.is_static,
                            "is_final": f.is_final,
                        })
                    }).collect::<Vec<_>>(),
                })
            }).collect::<Vec<_>>(),
            "manifest": analysis.manifest,
        });

        Ok(serde_json::to_string_pretty(&json)?)
    }

    pub fn export_graphml(call_graph: &CallGraph) -> Result<String> {
        let mut graphml = String::from(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<graphml xmlns="http://graphml.graphdrawing.org/xmlns"
         xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
         xsi:schemaLocation="http://graphml.graphdrawing.org/xmlns
                             http://graphml.graphdrawing.org/xmlns/1.0/graphml.xsd">
  <graph id="G" edgedefault="directed">
"#,
        );

        // Add node keys for attributes
        graphml.push_str(
            r#"    <key id="d0" for="node" attr.name="class_name" attr.type="string"/>
    <key id="d1" for="node" attr.name="method_name" attr.type="string"/>
    <key id="d2" for="node" attr.name="is_entry_point" attr.type="boolean"/>
    <key id="d3" for="edge" attr.name="call_type" attr.type="string"/>
    <key id="d4" for="edge" attr.name="call_count" attr.type="integer"/>
"#,
        );

        // Add nodes
        for node in &call_graph.nodes {
            graphml.push_str(&format!(
                r#"    <node id="{}">
      <data key="d0">{}</data>
      <data key="d1">{}</data>
      <data key="d2">{}</data>
    </node>
"#,
                node.id, node.class_name, node.method_name, node.is_entry_point
            ));
        }

        // Add edges
        for edge in &call_graph.edges {
            graphml.push_str(&format!(
                r#"    <edge source="{}" target="{}">
      <data key="d3">{:?}</data>
      <data key="d4">{}</data>
    </edge>
"#,
                edge.from_id, edge.to_id, edge.call_type, edge.count
            ));
        }

        graphml.push_str(
            r#"  </graph>
</graphml>"#,
        );

        Ok(graphml)
    }

    pub fn export_csv_classes(classes: &[ClassInfo]) -> Result<String> {
        let mut csv = String::from(
            "ClassName,Package,Methods,Fields,Complexity,IsAbstract,IsInterface,SuperClass\n",
        );

        for class in classes {
            let super_class = class
                .super_class
                .as_ref()
                .map(|s| s.as_str())
                .unwrap_or("");
            csv.push_str(&format!(
                "\"{}\",\"{}\",{},{},{:.2},{},{},\"{}\"\n",
                class.name,
                class.package,
                class.methods.len(),
                class.fields.len(),
                class.complexity_score,
                class.is_abstract,
                class.is_interface,
                super_class
            ));
        }

        Ok(csv)
    }

    pub fn export_html_report(analysis: &AnalysisResult) -> Result<String> {
        let html = format!(
            r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>APK Analysis Report - {}</title>
    <style>
        * {{ margin: 0; padding: 0; box-sizing: border-box; }}
        body {{
            font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
            background: #f3f4f6;
            color: #1f2937;
            padding: 20px;
        }}
        .container {{ max-width: 1200px; margin: 0 auto; }}
        h1 {{ margin-bottom: 10px; color: #0f172a; }}
        .subtitle {{ color: #6b7280; margin-bottom: 20px; }}
        .stats-grid {{
            display: grid;
            grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
            gap: 16px;
            margin-bottom: 30px;
        }}
        .stat-card {{
            background: white;
            padding: 20px;
            border-radius: 8px;
            box-shadow: 0 1px 3px rgba(0,0,0,0.1);
        }}
        .stat-label {{ color: #6b7280; font-size: 12px; text-transform: uppercase; margin-bottom: 8px; }}
        .stat-value {{ font-size: 28px; font-weight: bold; color: #0ea5e9; }}
        table {{
            width: 100%;
            border-collapse: collapse;
            background: white;
            margin-top: 20px;
            border-radius: 8px;
            overflow: hidden;
            box-shadow: 0 1px 3px rgba(0,0,0,0.1);
        }}
        th {{
            background: #f3f4f6;
            padding: 12px;
            text-align: left;
            font-weight: 600;
            border-bottom: 2px solid #e5e7eb;
        }}
        td {{
            padding: 12px;
            border-bottom: 1px solid #e5e7eb;
        }}
        tr:hover {{ background: #f9fafb; }}
        .complexity-high {{ color: #ef4444; font-weight: 600; }}
        .complexity-normal {{ color: #10b981; }}
        section {{
            background: white;
            padding: 24px;
            margin-bottom: 20px;
            border-radius: 8px;
            box-shadow: 0 1px 3px rgba(0,0,0,0.1);
        }}
        h2 {{ margin-bottom: 16px; color: #1f2937; border-bottom: 2px solid #e5e7eb; padding-bottom: 8px; }}
    </style>
</head>
<body>
    <div class="container">
        <h1>APK Analysis Report</h1>
        <p class="subtitle">Package: {}</p>

        <div class="stats-grid">
            <div class="stat-card">
                <div class="stat-label">Classes</div>
                <div class="stat-value">{}</div>
            </div>
            <div class="stat-card">
                <div class="stat-label">Methods</div>
                <div class="stat-value">{}</div>
            </div>
            <div class="stat-card">
                <div class="stat-label">Fields</div>
                <div class="stat-value">{}</div>
            </div>
            <div class="stat-card">
                <div class="stat-label">Avg Complexity</div>
                <div class="stat-value">{:.2}</div>
            </div>
        </div>

        <section>
            <h2>Top 20 Most Complex Classes</h2>
            <table>
                <thead>
                    <tr>
                        <th>Class Name</th>
                        <th>Methods</th>
                        <th>Complexity</th>
                        <th>Fields</th>
                    </tr>
                </thead>
                <tbody>
"#,
            analysis.manifest.package_name,
            analysis.manifest.package_name,
            analysis.statistics.total_classes,
            analysis.statistics.total_methods,
            analysis.statistics.total_fields,
            analysis.statistics.avg_complexity,
        );

        // Sort classes by complexity and take top 20
        let mut sorted_classes = analysis.classes.clone();
        sorted_classes.sort_by(|a, b| {
            b.complexity_score
                .partial_cmp(&a.complexity_score)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        for class in sorted_classes.iter().take(20) {
            let complexity_class = if class.complexity_score > 10.0 {
                "complexity-high"
            } else {
                "complexity-normal"
            };
            let html_content = format!(
                r#"                    <tr>
                        <td>{}</td>
                        <td>{}</td>
                        <td><span class="{}">{:.2}</span></td>
                        <td>{}</td>
                    </tr>
"#,
                class.name, class.methods.len(), complexity_class, class.complexity_score, class.fields.len()
            );
            html.push_str(&html_content);
        }

        let html = format!(
            r#"{}                </tbody>
            </table>
        </section>

        <section>
            <h2>Manifest Information</h2>
            <table>
                <tr><th>Property</th><th>Value</th></tr>
                <tr><td>Package</td><td>{}</td></tr>
                <tr><td>Version</td><td>{}</td></tr>
                <tr><td>Target SDK</td><td>{}</td></tr>
                <tr><td>Min SDK</td><td>{}</td></tr>
                <tr><td>Permissions</td><td>{}</td></tr>
            </table>
        </section>

        <section>
            <h2>Permissions ({})</h2>
            <table>
                <thead>
                    <tr>
                        <th>Permission</th>
                        <th>Protection Level</th>
                    </tr>
                </thead>
                <tbody>
"#,
            html,
            analysis.manifest.package_name,
            analysis.manifest.version_name,
            analysis.manifest.target_sdk,
            analysis.manifest.min_sdk,
            analysis.manifest.permissions.len(),
            analysis.manifest.permissions.len(),
        );

        for perm in &analysis.manifest.permissions {
            let perm_html = format!(
                "                    <tr><td>{}</td><td>{}</td></tr>\n",
                perm.name, perm.protection_level
            );
            html.push_str(&perm_html);
        }

        let final_html = format!(
            r#"{}                </tbody>
            </table>
        </section>

        <footer style="text-align: center; color: #9ca3af; margin-top: 40px; padding-top: 20px; border-top: 1px solid #e5e7eb;">
            <p>Generated by APK Reverse Engineering Suite v1.0.0</p>
        </footer>
    </div>
</body>
</html>"#,
            html
        );

        Ok(final_html)
    }
}

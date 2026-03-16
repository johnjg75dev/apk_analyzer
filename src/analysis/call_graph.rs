// src/analysis/call_graph.rs
use crate::analysis::{CallGraph, CallGraphNode, CallGraphEdge, CallType, ClassInfo};
use std::collections::HashMap;
use anyhow::Result;

pub struct CallGraphBuilder;

impl CallGraphBuilder {
    pub fn build(classes: &[ClassInfo]) -> Result<CallGraph> {
        let mut nodes = Vec::new();
        let mut edges = Vec::new();
        let mut call_counts: HashMap<(String, String), u32> = HashMap::new();

        // Build nodes
        for class in classes {
            for method in &class.methods {
                let id = format!("{}::{}", class.full_name, method.name);
                let is_entry = Self::is_entry_point(&class.full_name, &method.name);

                nodes.push(CallGraphNode {
                    id: id.clone(),
                    class_name: class.full_name.clone(),
                    method_name: method.name.clone(),
                    call_count: 0,
                    is_entry_point: is_entry,
                });

                // Build edges
                for call in &method.calls {
                    let target_id = format!("{}::{}", call.target_class, call.target_method);
                    let key = (id.clone(), target_id.clone());
                    *call_counts.entry(key).or_insert(0) += 1;
                }
            }
        }

        // Convert call counts to edges
        for ((from_id, to_id), count) in call_counts {
            edges.push(CallGraphEdge {
                from_id,
                to_id,
                call_type: CallType::InvokeVirtual, // Default, would be refined in real impl
                count,
            });
        }

        Ok(CallGraph { nodes, edges })
    }

    fn is_entry_point(class_name: &str, method_name: &str) -> bool {
        const ENTRY_POINTS: &[(&str, &str)] = &[
            ("onCreate", "Landroid/app/Activity;"),
            ("onStart", "Landroid/app/Activity;"),
            ("onResume", "Landroid/app/Activity;"),
            ("onBind", "Landroid/app/Service;"),
            ("onReceive", "Landroid/content/BroadcastReceiver;"),
        ];

        ENTRY_POINTS.iter().any(|(method, base_class)| {
            method_name.contains(method) && (class_name.contains("Activity") || 
                                            class_name.contains("Service") ||
                                            class_name.contains("BroadcastReceiver"))
        })
    }

    pub fn topological_sort(graph: &CallGraph) -> Vec<String> {
        let mut in_degree: HashMap<String, usize> = HashMap::new();
        let mut adjacency: HashMap<String, Vec<String>> = HashMap::new();

        // Initialize
        for node in &graph.nodes {
            in_degree.entry(node.id.clone()).or_insert(0);
        }

        // Build adjacency list
        for edge in &graph.edges {
            let in_deg = in_degree.get(&edge.to_id).cloned().unwrap_or(0);
            in_degree.insert(edge.to_id.clone(), in_deg + 1);
            adjacency
                .entry(edge.from_id.clone())
                .or_insert_with(Vec::new)
                .push(edge.to_id.clone());
        }

        // Kahn's algorithm
        let mut queue: Vec<String> = in_degree
            .iter()
            .filter(|(_, &deg)| deg == 0)
            .map(|(id, _)| id.clone())
            .collect();

        let mut sorted = Vec::new();

        while let Some(node) = queue.pop() {
            sorted.push(node.clone());

            if let Some(neighbors) = adjacency.get(&node) {
                for neighbor in neighbors {
                    let deg = in_degree.get(neighbor).cloned().unwrap_or(0);
                    if deg > 1 {
                        in_degree.insert(neighbor.clone(), deg - 1);
                    } else {
                        in_degree.remove(neighbor);
                        queue.push(neighbor.clone());
                    }
                }
            }
        }

        sorted
    }

    pub fn find_hotspots(graph: &CallGraph) -> Vec<(String, u32)> {
        let mut hotspots: Vec<_> = graph
            .edges
            .iter()
            .map(|e| (e.to_id.clone(), e.count))
            .collect();

        hotspots.sort_by(|a, b| b.1.cmp(&a.1));
        hotspots.into_iter().take(50).collect()
    }

    pub fn trace_path(graph: &CallGraph, from: &str, to: &str) -> Option<Vec<String>> {
        let mut visited = std::collections::HashSet::new();
        let mut path = Vec::new();

        Self::dfs_path(graph, from, to, &mut visited, &mut path).then_some(path)
    }

    fn dfs_path(
        graph: &CallGraph,
        current: &str,
        target: &str,
        visited: &mut std::collections::HashSet<String>,
        path: &mut Vec<String>,
    ) -> bool {
        if current == target {
            path.push(target.to_string());
            return true;
        }

        visited.insert(current.to_string());
        path.push(current.to_string());

        for edge in graph.edges.iter().filter(|e| e.from_id == current) {
            if !visited.contains(&edge.to_id) {
                if Self::dfs_path(graph, &edge.to_id, target, visited, path) {
                    return true;
                }
            }
        }

        path.pop();
        false
    }
}

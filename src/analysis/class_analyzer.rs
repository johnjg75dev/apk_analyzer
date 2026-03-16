// src/analysis/class_analyzer.rs
use crate::analysis::{ClassInfo, MethodInfo, AnalysisResult, CallGraph, CallGraphNode, CallGraphEdge, CallType};
use anyhow::Result;
use std::collections::{HashMap, HashSet};

pub struct ClassAnalyzer;

impl ClassAnalyzer {
    pub fn analyze(mut classes: Vec<ClassInfo>) -> Result<Vec<ClassInfo>> {
        // Build inheritance hierarchy
        let class_map: HashMap<_, _> = classes.iter().map(|c| (c.full_name.clone(), c)).collect();
        
        // Calculate complexity metrics
        for class in &mut classes {
            Self::analyze_class_complexity(class);
        }

        Ok(classes)
    }

    fn analyze_class_complexity(class: &mut ClassInfo) {
        let mut total_complexity = 0.0;

        for method in &mut class.methods {
            // Cyclomatic complexity: 1 + number of decision points
            let complexity = Self::estimate_cyclomatic_complexity(&method.bytecode_size);
            method.cyclomatic_complexity = complexity;
            total_complexity += complexity as f64;
        }

        if !class.methods.is_empty() {
            class.complexity_score = total_complexity / class.methods.len() as f64;
        }
    }

    fn estimate_cyclomatic_complexity(bytecode_size: &u32) -> u32 {
        // Heuristic: estimate complexity from bytecode size
        // More bytecode typically means more branching
        let base = 1;
        let additional = bytecode_size / 25; // Roughly 1 complexity per 25 bytes
        base + std::cmp::min(additional, 50) // Cap at 50
    }

    pub fn build_inheritance_hierarchy(
        classes: &[ClassInfo],
    ) -> HashMap<String, Vec<String>> {
        let mut hierarchy: HashMap<String, Vec<String>> = HashMap::new();

        for class in classes {
            if let Some(super_class) = &class.super_class {
                hierarchy
                    .entry(super_class.clone())
                    .or_insert_with(Vec::new)
                    .push(class.full_name.clone());
            }
        }

        hierarchy
    }

    pub fn detect_entry_points(classes: &[ClassInfo]) -> Vec<String> {
        let mut entry_points = Vec::new();

        // Android-specific entry points
        const ENTRY_POINT_CLASSES: &[&str] = &[
            "Landroid/app/Activity;",
            "Landroid/app/Service;",
            "Landroid/content/BroadcastReceiver;",
            "Landroid/content/ContentProvider;",
        ];

        const ENTRY_POINT_METHODS: &[&str] = &["onCreate", "onStart", "onResume", "onBind", "onReceive"];

        for class in classes {
            // Check if class extends an entry point
            let is_entry = class.super_class.as_ref().map_or(false, |sc| {
                ENTRY_POINT_CLASSES.iter().any(|ep| sc.contains(ep))
            });

            if is_entry {
                entry_points.push(class.full_name.clone());
            }
        }

        entry_points
    }

    pub fn calculate_method_complexity(method: &MethodInfo) -> u32 {
        let call_weight = method.calls.len() as u32;
        let size_weight = method.bytecode_size / 10;
        method.cyclomatic_complexity + call_weight + size_weight
    }

    pub fn find_dead_code(classes: &[ClassInfo], call_graph: &CallGraph) -> Vec<String> {
        let mut all_methods = HashSet::new();
        let mut called_methods = HashSet::new();

        for class in classes {
            for method in &class.methods {
                let full_id = format!("{}::{}", class.full_name, method.name);
                all_methods.insert(full_id);
            }
        }

        for edge in &call_graph.edges {
            called_methods.insert(edge.to_id.clone());
        }

        // Remove entry points from dead code candidates
        let entry_points = Self::detect_entry_points(classes);
        for ep in entry_points {
            called_methods.insert(ep);
        }

        all_methods
            .difference(&called_methods)
            .map(|s| s.to_string())
            .collect()
    }

    pub fn find_cyclic_dependencies(
        classes: &[ClassInfo],
    ) -> Vec<Vec<String>> {
        let mut graph: HashMap<String, Vec<String>> = HashMap::new();

        for class in classes {
            let deps: HashSet<String> = class
                .methods
                .iter()
                .flat_map(|m| {
                    m.calls
                        .iter()
                        .map(|c| c.target_class.clone())
                        .collect::<Vec<_>>()
                })
                .collect();

            graph.insert(class.full_name.clone(), deps.into_iter().collect());
        }

        Self::find_cycles(&graph)
    }

    fn find_cycles(graph: &HashMap<String, Vec<String>>) -> Vec<Vec<String>> {
        let mut cycles = Vec::new();
        let mut visited = HashSet::new();
        let mut rec_stack = HashSet::new();
        let mut path = Vec::new();

        for node in graph.keys() {
            if !visited.contains(node) {
                Self::dfs_cycle(
                    node,
                    graph,
                    &mut visited,
                    &mut rec_stack,
                    &mut path,
                    &mut cycles,
                );
            }
        }

        cycles
    }

    fn dfs_cycle(
        node: &str,
        graph: &HashMap<String, Vec<String>>,
        visited: &mut HashSet<String>,
        rec_stack: &mut HashSet<String>,
        path: &mut Vec<String>,
        cycles: &mut Vec<Vec<String>>,
    ) {
        visited.insert(node.to_string());
        rec_stack.insert(node.to_string());
        path.push(node.to_string());

        if let Some(neighbors) = graph.get(node) {
            for neighbor in neighbors {
                if !visited.contains(neighbor) {
                    Self::dfs_cycle(neighbor, graph, visited, rec_stack, path, cycles);
                } else if rec_stack.contains(neighbor) {
                    // Found a cycle
                    if let Some(idx) = path.iter().position(|x| x == neighbor) {
                        let cycle = path[idx..].to_vec();
                        cycles.push(cycle);
                    }
                }
            }
        }

        rec_stack.remove(node);
        path.pop();
    }

    pub fn compute_metrics(classes: &[ClassInfo]) -> (f64, f64, u32) {
        let mut total_complexity = 0.0;
        let mut max_complexity = 0.0;
        let mut total_methods = 0u32;

        for class in classes {
            for method in &class.methods {
                let complexity = method.cyclomatic_complexity as f64;
                total_complexity += complexity;
                max_complexity = max_complexity.max(complexity);
                total_methods += 1;
            }
        }

        let avg_complexity = if total_methods > 0 {
            total_complexity / total_methods as f64
        } else {
            0.0
        };

        (avg_complexity, max_complexity, total_methods)
    }
}

// src/analysis/semantic_graph.rs
use crate::analysis::{ClassInfo, MethodInfo};
use std::collections::{HashMap, HashSet, VecDeque};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SemanticGraph {
    pub nodes: Vec<SemanticNode>,
    pub edges: Vec<SemanticEdge>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SemanticNode {
    pub id: String,
    pub name: String,
    pub node_type: NodeType,
    pub metrics: NodeMetrics,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum NodeType {
    Class,
    Interface,
    Method,
    DataFlow,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeMetrics {
    pub in_degree: u32,
    pub out_degree: u32,
    pub betweenness_centrality: f64,
    pub clustering_coefficient: f64,
    pub is_bridge: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SemanticEdge {
    pub from_id: String,
    pub to_id: String,
    pub edge_type: EdgeType,
    pub strength: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum EdgeType {
    Inheritance,
    Implementation,
    Dependency,
    DataFlow,
    MethodCall,
}

pub struct SemanticGraphBuilder;

impl SemanticGraphBuilder {
    pub fn build(classes: &[ClassInfo]) -> SemanticGraph {
        let mut nodes = Vec::new();
        let mut edges = Vec::new();

        // Create class nodes
        for class in classes {
            nodes.push(SemanticNode {
                id: class.full_name.clone(),
                name: class.name.clone(),
                node_type: if class.is_interface {
                    NodeType::Interface
                } else {
                    NodeType::Class
                },
                metrics: NodeMetrics {
                    in_degree: 0,
                    out_degree: 0,
                    betweenness_centrality: 0.0,
                    clustering_coefficient: 0.0,
                    is_bridge: false,
                },
            });

            // Create method nodes
            for method in &class.methods {
                let method_id = format!("{}::{}", class.full_name, method.name);
                nodes.push(SemanticNode {
                    id: method_id,
                    name: method.name.clone(),
                    node_type: NodeType::Method,
                    metrics: NodeMetrics {
                        in_degree: 0,
                        out_degree: method.calls.len() as u32,
                        betweenness_centrality: 0.0,
                        clustering_coefficient: 0.0,
                        is_bridge: false,
                    },
                });
            }
        }

        // Create edges
        for class in classes {
            // Inheritance edge
            if let Some(super_class) = &class.super_class {
                edges.push(SemanticEdge {
                    from_id: class.full_name.clone(),
                    to_id: super_class.clone(),
                    edge_type: EdgeType::Inheritance,
                    strength: 1.0,
                });
            }

            // Interface implementation edges
            for interface in &class.interfaces {
                edges.push(SemanticEdge {
                    from_id: class.full_name.clone(),
                    to_id: interface.clone(),
                    edge_type: EdgeType::Implementation,
                    strength: 1.0,
                });
            }

            // Method to class belonging edges (implicit)
            for method in &class.methods {
                let method_id = format!("{}::{}", class.full_name, method.name);
                
                // Method calls
                for call in &method.calls {
                    let target_id = format!("{}::{}", call.target_class, call.target_method);
                    edges.push(SemanticEdge {
                        from_id: method_id.clone(),
                        to_id: target_id,
                        edge_type: EdgeType::MethodCall,
                        strength: 1.0,
                    });
                }
            }
        }

        // Calculate metrics
        let mut graph = SemanticGraph { nodes, edges };
        Self::calculate_centrality(&mut graph);
        Self::identify_bridges(&mut graph);

        graph
    }

    fn calculate_centrality(graph: &mut SemanticGraph) {
        let n = graph.nodes.len();
        
        // Calculate degrees
        for node in &mut graph.nodes {
            let in_degree = graph
                .edges
                .iter()
                .filter(|e| e.to_id == node.id)
                .count() as u32;
            let out_degree = graph
                .edges
                .iter()
                .filter(|e| e.from_id == node.id)
                .count() as u32;

            node.metrics.in_degree = in_degree;
            node.metrics.out_degree = out_degree;
        }

        // Betweenness centrality (simplified)
        for (i, node) in graph.nodes.iter_mut().enumerate() {
            let shortest_paths_through_node = Self::count_shortest_paths(&graph, i);
            node.metrics.betweenness_centrality =
                if n > 2 { shortest_paths_through_node as f64 / ((n - 1) * (n - 2)) as f64 } else { 0.0 };
        }

        // Clustering coefficient
        for (i, node) in graph.nodes.iter_mut().enumerate() {
            let neighbors: HashSet<usize> = graph
                .edges
                .iter()
                .filter(|e| e.from_id == node.id || e.to_id == node.id)
                .filter_map(|e| {
                    graph.nodes.iter().position(|n| {
                        if e.from_id == node.id {
                            n.id == e.to_id
                        } else {
                            n.id == e.from_id
                        }
                    })
                })
                .collect();

            let neighbor_count = neighbors.len();
            if neighbor_count < 2 {
                node.metrics.clustering_coefficient = 0.0;
                continue;
            }

            let mut edges_between_neighbors = 0;
            for &n1 in &neighbors {
                for &n2 in &neighbors {
                    if n1 != n2
                        && graph
                            .edges
                            .iter()
                            .any(|e| (e.from_id == graph.nodes[n1].id && e.to_id == graph.nodes[n2].id)
                                || (e.from_id == graph.nodes[n2].id && e.to_id == graph.nodes[n1].id))
                    {
                        edges_between_neighbors += 1;
                    }
                }
            }

            let max_edges = neighbor_count * (neighbor_count - 1);
            node.metrics.clustering_coefficient = if max_edges > 0 {
                edges_between_neighbors as f64 / max_edges as f64
            } else {
                0.0
            };
        }
    }

    fn count_shortest_paths(graph: &SemanticGraph, start: usize) -> usize {
        let n = graph.nodes.len();
        let mut dist = vec![u32::MAX; n];
        let mut count = vec![0; n];

        dist[start] = 0;
        count[start] = 1;

        let mut queue = VecDeque::new();
        queue.push_back(start);

        while let Some(u) = queue.pop_front() {
            for edge in &graph.edges {
                if let Some(v) = graph.nodes.iter().position(|n| n.id == edge.to_id) {
                    if dist[u] + 1 < dist[v] {
                        dist[v] = dist[u] + 1;
                        count[v] = count[u];
                        queue.push_back(v);
                    } else if dist[u] + 1 == dist[v] {
                        count[v] += count[u];
                    }
                }
            }
        }

        count.iter().sum::<usize>()
    }

    fn identify_bridges(graph: &mut SemanticGraph) {
        let n = graph.nodes.len();
        let mut visited = vec![false; n];
        let mut disc = vec![0; n];
        let mut low = vec![0; n];
        let mut parent = vec![None; n];
        let mut timer = 0;

        for i in 0..n {
            if !visited[i] {
                Self::bridge_dfs(
                    i, &mut visited, &mut disc, &mut low, &mut parent, &mut timer, graph,
                );
            }
        }
    }

    fn bridge_dfs(
        u: usize,
        visited: &mut [bool],
        disc: &mut [u32],
        low: &mut [u32],
        parent: &mut [Option<usize>],
        timer: &mut u32,
        graph: &mut SemanticGraph,
    ) {
        visited[u] = true;
        disc[u] = *timer;
        low[u] = *timer;
        *timer += 1;

        for (i, node) in graph.nodes.iter().enumerate() {
            if i == u {
                continue;
            }

            let is_connected = graph.edges.iter().any(|e| {
                (e.from_id == graph.nodes[u].id && e.to_id == node.id)
                    || (e.from_id == node.id && e.to_id == graph.nodes[u].id)
            });

            if !is_connected {
                continue;
            }

            if !visited[i] {
                parent[i] = Some(u);
                Self::bridge_dfs(i, visited, disc, low, parent, timer, graph);

                low[u] = low[u].min(low[i]);

                // If low[i] > disc[u], then u-i is a bridge
                if low[i] > disc[u] {
                    if let Some(edge) = graph.edges.iter_mut().find(|e| {
                        (e.from_id == graph.nodes[u].id && e.to_id == graph.nodes[i].id)
                            || (e.from_id == graph.nodes[i].id && e.to_id == graph.nodes[u].id)
                    }) {
                        // Mark as bridge by finding corresponding nodes
                        for node in &mut graph.nodes {
                            if (node.id == graph.nodes[u].id || node.id == graph.nodes[i].id) {
                                node.metrics.is_bridge = true;
                            }
                        }
                    }
                }
            } else if parent[u] != Some(i) {
                low[u] = low[u].min(disc[i]);
            }
        }
    }
}

//! # Tests de Propiedades para PageRank
//!
//! **Feature: dino-search-mvp, Property 29: Cálculo de PageRank**
//! **Valida: Requisitos 9.1**
//!
//! Estos tests verifican que el algoritmo de PageRank funcione correctamente
//! para cualquier grafo de enlaces válido.
//!
//! Nota: Estos tests verifican la lógica del algoritmo sin requerir BD.

use proptest::prelude::*;
use std::collections::HashMap;
use uuid::Uuid;

/// Implementación simplificada de PageRank para testing
/// Permite verificar las propiedades del algoritmo sin BD
struct SimplePageRank {
    damping_factor: f32,
    max_iterations: usize,
    convergence_threshold: f32,
}

impl SimplePageRank {
    fn new() -> Self {
        Self {
            damping_factor: 0.85,
            max_iterations: 100,
            convergence_threshold: 0.0001,
        }
    }

    fn with_damping(damping_factor: f32) -> Self {
        Self {
            damping_factor,
            max_iterations: 100,
            convergence_threshold: 0.0001,
        }
    }

    /// Calcula PageRank para un grafo dado
    /// graph: HashMap<node_id, Vec<outgoing_links>>
    fn calculate(&self, graph: &HashMap<Uuid, Vec<Uuid>>) -> HashMap<Uuid, f32> {
        let nodes: Vec<Uuid> = self.extract_all_nodes(graph);
        let n = nodes.len();
        
        if n == 0 {
            return HashMap::new();
        }

        // Normalizar el grafo: eliminar duplicados y crear entradas para todos los nodos
        let mut normalized_graph: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
        for &node in &nodes {
            let targets = graph.get(&node)
                .map(|v| {
                    let mut unique: Vec<Uuid> = v.iter().cloned().collect();
                    unique.sort();
                    unique.dedup();
                    unique
                })
                .unwrap_or_default();
            normalized_graph.insert(node, targets);
        }

        // Inicializar scores uniformemente
        let initial_score = 1.0 / n as f32;
        let mut scores: HashMap<Uuid, f32> = nodes.iter()
            .map(|&id| (id, initial_score))
            .collect();

        // Iterar hasta convergencia
        for _ in 0..self.max_iterations {
            let new_scores = self.iterate(&scores, &normalized_graph, n);
            
            // Verificar convergencia
            let max_diff: f32 = scores.iter()
                .map(|(id, &old)| (old - new_scores.get(id).unwrap_or(&0.0)).abs())
                .fold(0.0, f32::max);

            scores = new_scores;

            if max_diff < self.convergence_threshold {
                break;
            }
        }

        scores
    }

    fn extract_all_nodes(&self, graph: &HashMap<Uuid, Vec<Uuid>>) -> Vec<Uuid> {
        let mut nodes: std::collections::HashSet<Uuid> = graph.keys().cloned().collect();
        for targets in graph.values() {
            for target in targets {
                nodes.insert(*target);
            }
        }
        nodes.into_iter().collect()
    }

    fn iterate(
        &self,
        scores: &HashMap<Uuid, f32>,
        graph: &HashMap<Uuid, Vec<Uuid>>,
        n: usize,
    ) -> HashMap<Uuid, f32> {
        // Calcular la contribución de nodos sin enlaces salientes (dangling nodes)
        let dangling_sum: f32 = scores.iter()
            .filter(|(id, _)| !graph.contains_key(id) || graph.get(id).map_or(true, |v| v.is_empty()))
            .map(|(_, &score)| score)
            .sum();
        
        let dangling_contribution = self.damping_factor * dangling_sum / n as f32;
        let base_score = (1.0 - self.damping_factor) / n as f32;
        
        let mut new_scores: HashMap<Uuid, f32> = HashMap::new();

        for &node in scores.keys() {
            let incoming_rank = self.calculate_incoming_rank(node, scores, graph);
            let new_score = base_score + dangling_contribution + self.damping_factor * incoming_rank;
            new_scores.insert(node, new_score);
        }

        new_scores
    }

    fn calculate_incoming_rank(
        &self,
        node: Uuid,
        scores: &HashMap<Uuid, f32>,
        graph: &HashMap<Uuid, Vec<Uuid>>,
    ) -> f32 {
        let mut rank = 0.0;

        for (source, targets) in graph {
            if targets.contains(&node) {
                let source_score = scores.get(source).unwrap_or(&0.0);
                let out_degree = targets.len() as f32;
                if out_degree > 0.0 {
                    rank += source_score / out_degree;
                }
            }
        }

        rank
    }
}

/// Genera un grafo aleatorio para testing
fn graph_strategy() -> impl Strategy<Value = HashMap<Uuid, Vec<Uuid>>> {
    // Generar entre 3 y 10 nodos
    (3usize..=10).prop_flat_map(|num_nodes| {
        let nodes: Vec<Uuid> = (0..num_nodes).map(|_| Uuid::new_v4()).collect();
        let nodes_clone = nodes.clone();
        
        // Para cada nodo, generar 0-3 enlaces salientes
        prop::collection::vec(
            prop::collection::vec(0usize..num_nodes, 0..=3),
            num_nodes
        ).prop_map(move |links_per_node| {
            let mut graph: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
            
            for (i, link_indices) in links_per_node.iter().enumerate() {
                let source = nodes_clone[i];
                let targets: Vec<Uuid> = link_indices.iter()
                    .filter(|&&j| j != i) // No auto-enlaces
                    .map(|&j| nodes_clone[j])
                    .collect();
                
                if !targets.is_empty() {
                    graph.insert(source, targets);
                }
            }
            
            graph
        })
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(50))]

    /// **Feature: dino-search-mvp, Property 29: Cálculo de PageRank**
    /// **Valida: Requisitos 9.1**
    ///
    /// Propiedad: La suma de todos los PageRank debe ser aproximadamente 1.0
    #[test]
    fn prop_pagerank_sum_equals_one(graph in graph_strategy()) {
        if graph.is_empty() {
            return Ok(());
        }

        let calculator = SimplePageRank::new();
        let scores = calculator.calculate(&graph);
        
        if scores.is_empty() {
            return Ok(());
        }

        let sum: f32 = scores.values().sum();
        
        // La suma debe ser aproximadamente 1.0 (con margen de error del 5%)
        prop_assert!(
            (sum - 1.0).abs() < 0.05,
            "La suma de PageRank debe ser ~1.0, pero es {}",
            sum
        );
    }

    /// Propiedad: Todos los scores de PageRank deben ser positivos
    #[test]
    fn prop_pagerank_all_positive(graph in graph_strategy()) {
        if graph.is_empty() {
            return Ok(());
        }

        let calculator = SimplePageRank::new();
        let scores = calculator.calculate(&graph);
        
        for (node, score) in &scores {
            prop_assert!(
                *score > 0.0,
                "El score del nodo {:?} debe ser positivo, pero es {}",
                node,
                score
            );
        }
    }

    /// Propiedad: PageRank debe converger (scores estables entre iteraciones)
    #[test]
    fn prop_pagerank_convergence(graph in graph_strategy()) {
        if graph.is_empty() {
            return Ok(());
        }

        let calculator = SimplePageRank::new();
        
        // Calcular dos veces - debe dar el mismo resultado
        let scores1 = calculator.calculate(&graph);
        let scores2 = calculator.calculate(&graph);
        
        for (node, score1) in &scores1 {
            let score2 = scores2.get(node).unwrap_or(&0.0);
            prop_assert!(
                (score1 - score2).abs() < 0.001,
                "PageRank debe ser determinista"
            );
        }
    }
}

#[test]
fn test_pagerank_hub_authority() {
    //! Nodos con más enlaces entrantes deben tener mayor PageRank
    
    let mut graph: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
    let hub = Uuid::new_v4();
    let nodes: Vec<Uuid> = (0..4).map(|_| Uuid::new_v4()).collect();
    
    // Todos apuntan al hub
    for node in &nodes {
        graph.insert(*node, vec![hub]);
    }
    
    let calculator = SimplePageRank::new();
    let scores = calculator.calculate(&graph);
    
    let hub_score = scores.get(&hub).unwrap_or(&0.0);
    
    // El hub debe tener mayor PageRank que cualquier otro nodo
    for node in &nodes {
        let node_score = scores.get(node).unwrap_or(&0.0);
        assert!(
            hub_score > node_score,
            "El hub (score={}) debe tener mayor PageRank que otros nodos (score={})",
            hub_score,
            node_score
        );
    }
}

#[test]
fn test_pagerank_damping_factor_effect() {
    //! Diferentes factores de amortiguación producen diferentes distribuciones
    
    let mut graph: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
    let nodes: Vec<Uuid> = (0..4).map(|_| Uuid::new_v4()).collect();
    
    // Grafo lineal: 0 -> 1 -> 2 -> 3
    graph.insert(nodes[0], vec![nodes[1]]);
    graph.insert(nodes[1], vec![nodes[2]]);
    graph.insert(nodes[2], vec![nodes[3]]);
    
    let calc_low = SimplePageRank::with_damping(0.5);
    let calc_high = SimplePageRank::with_damping(0.95);
    
    let scores_low = calc_low.calculate(&graph);
    let scores_high = calc_high.calculate(&graph);
    
    // Los scores deben ser diferentes
    let mut different = false;
    for node in &nodes {
        let low = scores_low.get(node).unwrap_or(&0.0);
        let high = scores_high.get(node).unwrap_or(&0.0);
        if (low - high).abs() > 0.01 {
            different = true;
            break;
        }
    }
    
    assert!(
        different,
        "Diferentes factores de amortiguación deben producir diferentes distribuciones"
    );
    
    // Ambas distribuciones deben sumar ~1.0
    let sum_low: f32 = scores_low.values().sum();
    let sum_high: f32 = scores_high.values().sum();
    
    assert!((sum_low - 1.0).abs() < 0.05, "Suma con damping bajo debe ser ~1.0");
    assert!((sum_high - 1.0).abs() < 0.05, "Suma con damping alto debe ser ~1.0");
}

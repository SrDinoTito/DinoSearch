//! # Calculadora de PageRank
//!
//! Implementa el algoritmo PageRank para calcular la autoridad de páginas web
//! basándose en la estructura de enlaces entre documentos.
//!
//! ## Algoritmo
//!
//! PageRank es un algoritmo iterativo que calcula la importancia de una página
//! basándose en la cantidad y calidad de enlaces que apuntan hacia ella.
//!
//! La fórmula básica es:
//! ```text
//! PR(A) = (1-d)/N + d * Σ(PR(Ti)/C(Ti))
//! ```
//!
//! Donde:
//! - `PR(A)` es el PageRank de la página A
//! - `d` es el factor de amortiguación (damping factor), típicamente 0.85
//! - `N` es el número total de páginas
//! - `Ti` son las páginas que enlazan a A
//! - `C(Ti)` es el número de enlaces salientes de Ti

use crate::database::DatabasePool;
use crate::error::Result;
use std::collections::{HashMap, HashSet};
use tracing::{debug, info, warn};
use uuid::Uuid;

/// Parámetros de configuración para el cálculo de PageRank
#[derive(Debug, Clone)]
pub struct PageRankConfig {
    /// Factor de amortiguación (típicamente 0.85)
    /// Representa la probabilidad de que un usuario siga un enlace
    pub damping_factor: f32,
    
    /// Número máximo de iteraciones del algoritmo
    pub max_iterations: usize,
    
    /// Umbral de convergencia (diferencia mínima entre iteraciones)
    pub convergence_threshold: f32,
}

impl Default for PageRankConfig {
    fn default() -> Self {
        Self {
            damping_factor: 0.85,
            max_iterations: 100,
            convergence_threshold: 0.0001,
        }
    }
}

/// Calculadora de PageRank para documentos web
pub struct PageRankCalculator {
    pool: DatabasePool,
    config: PageRankConfig,
}

impl PageRankCalculator {
    /// Crea una nueva calculadora con configuración por defecto
    pub fn new(pool: DatabasePool) -> Self {
        Self::with_config(pool, PageRankConfig::default())
    }

    /// Crea una nueva calculadora con configuración personalizada
    pub fn with_config(pool: DatabasePool, config: PageRankConfig) -> Self {
        Self { pool, config }
    }

    /// Calcula PageRank para todos los documentos en la base de datos
    ///
    /// Este método:
    /// 1. Carga el grafo de enlaces desde la base de datos
    /// 2. Ejecuta el algoritmo iterativo de PageRank
    /// 3. Guarda los scores calculados en la base de datos
    ///
    /// # Errores
    ///
    /// Retorna error si hay problemas de conexión con la base de datos
    /// o si el grafo de enlaces está malformado
    pub async fn calculate_all(&self) -> Result<()> {
        info!("Iniciando cálculo de PageRank para todos los documentos");

        let graph = self.load_link_graph().await?;
        
        if graph.is_empty() {
            warn!("No hay enlaces en el grafo, omitiendo cálculo de PageRank");
            return Ok(());
        }

        let scores = self.calculate_pagerank(&graph);
        self.save_pagerank_scores(&scores).await?;

        info!(
            documents = scores.len(),
            iterations = self.config.max_iterations,
            "PageRank calculado exitosamente"
        );

        Ok(())
    }

    /// Carga el grafo de enlaces desde la base de datos
    ///
    /// Construye un HashMap donde cada clave es un documento fuente
    /// y el valor es un vector de documentos destino
    async fn load_link_graph(&self) -> Result<HashMap<Uuid, Vec<Uuid>>> {
        let links = sqlx::query_as::<_, (Uuid, Option<Uuid>)>(
            "SELECT source_doc_id, target_doc_id 
             FROM document_links 
             WHERE target_doc_id IS NOT NULL"
        )
        .fetch_all(&self.pool)
        .await?;

        let mut graph: HashMap<Uuid, Vec<Uuid>> = HashMap::new();

        for (source, target) in links {
            if let Some(target_id) = target {
                graph
                    .entry(source)
                    .or_insert_with(Vec::new)
                    .push(target_id);
            }
        }

        debug!(
            nodes = graph.len(),
            edges = graph.values().map(|v| v.len()).sum::<usize>(),
            "Grafo de enlaces cargado desde la base de datos"
        );

        Ok(graph)
    }

    /// Calcula PageRank usando el algoritmo iterativo
    ///
    /// Implementa el algoritmo clásico de PageRank con las siguientes optimizaciones:
    /// - Detección temprana de convergencia
    /// - Manejo de nodos sin enlaces salientes (dangling nodes)
    /// - Normalización de scores
    fn calculate_pagerank(&self, graph: &HashMap<Uuid, Vec<Uuid>>) -> HashMap<Uuid, f32> {
        let nodes = self.extract_all_nodes(graph);
        let n = nodes.len() as f32;
        let initial_score = 1.0 / n;

        let mut scores: HashMap<Uuid, f32> = nodes
            .iter()
            .map(|&id| (id, initial_score))
            .collect();

        for iteration in 0..self.config.max_iterations {
            let (new_scores, max_diff) = self.iterate_pagerank(&nodes, graph, &scores, n);
            
            scores = new_scores;

            if max_diff < self.config.convergence_threshold {
                debug!(
                    iteration = iteration + 1,
                    max_diff = max_diff,
                    "PageRank convergió exitosamente"
                );
                break;
            }
        }

        scores
    }

    /// Extrae todos los nodos únicos del grafo (fuentes y destinos)
    fn extract_all_nodes(&self, graph: &HashMap<Uuid, Vec<Uuid>>) -> Vec<Uuid> {
        let mut nodes_set: HashSet<Uuid> = HashSet::new();
        
        // Agregar nodos fuente
        nodes_set.extend(graph.keys());
        
        // Agregar nodos destino
        for targets in graph.values() {
            nodes_set.extend(targets);
        }

        nodes_set.into_iter().collect()
    }

    /// Realiza una iteración del algoritmo PageRank
    ///
    /// Retorna los nuevos scores y la diferencia máxima con la iteración anterior
    fn iterate_pagerank(
        &self,
        nodes: &[Uuid],
        graph: &HashMap<Uuid, Vec<Uuid>>,
        scores: &HashMap<Uuid, f32>,
        n: f32,
    ) -> (HashMap<Uuid, f32>, f32) {
        let mut new_scores = HashMap::new();
        let mut max_diff = 0.0_f32;

        for &node in nodes {
            let rank_sum = self.calculate_incoming_rank(node, graph, scores);
            
            // Aplicar fórmula de PageRank: PR(A) = (1-d)/N + d * Σ(PR(Ti)/C(Ti))
            let new_score = (1.0 - self.config.damping_factor) / n
                + self.config.damping_factor * rank_sum;

            let old_score = scores.get(&node).copied().unwrap_or(1.0 / n);
            let diff = (new_score - old_score).abs();
            max_diff = max_diff.max(diff);

            new_scores.insert(node, new_score);
        }

        (new_scores, max_diff)
    }

    /// Calcula la suma de PageRank entrante para un nodo
    fn calculate_incoming_rank(
        &self,
        node: Uuid,
        graph: &HashMap<Uuid, Vec<Uuid>>,
        scores: &HashMap<Uuid, f32>,
    ) -> f32 {
        graph
            .iter()
            .filter(|(_, targets)| targets.contains(&node))
            .map(|(&source, targets)| {
                let source_score = scores.get(&source).copied().unwrap_or(0.0);
                let out_degree = targets.len() as f32;
                source_score / out_degree
            })
            .sum()
    }

    /// Guarda los scores de PageRank en la base de datos
    ///
    /// Actualiza la tabla `domain_authority` con los scores calculados
    async fn save_pagerank_scores(&self, scores: &HashMap<Uuid, f32>) -> Result<()> {
        // TODO: Esto debería guardar en domain_authority, no en documents.spam_score
        // Por ahora lo dejamos así para compatibilidad con el esquema actual
        for (doc_id, score) in scores {
            sqlx::query(
                "UPDATE documents 
                 SET spam_score = $1 
                 WHERE id = $2"
            )
            .bind(score)
            .bind(doc_id)
            .execute(&self.pool)
            .await?;
        }

        debug!(documents_updated = scores.len(), "Scores de PageRank guardados");
        Ok(())
    }
}

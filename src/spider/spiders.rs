use std::collections::{HashSet, VecDeque};
use url::Url;
use crate::request::fetch_url;
use crate::parser::linker::Linker;
use crate::error::{DinoSearchError, Result};
use tracing::{info, debug, warn, error, instrument};

/// ================================ Spider (bot) ===================================
/// Este spider recorre páginas web a partir de una URL inicial, extrayendo
/// enlaces y navegando hasta una profundidad máxima especificada.
///
/// # Campos:
/// - `start_url`: URL inicial desde donde empieza el rastreo.
/// - `max_depth`: Profundidad máxima de navegación (0 = solo la página inicial).
/// - `visited`: Conjunto de URLs ya visitadas para evitar duplicados.
/// - `found_links`: Conjunto de todos los enlaces encontrados (visitados o no).
/// - `queue`: Cola de URLs pendientes por visitar, junto con su profundidad actual.
/// - `max_urls`: Límite opcional de cantidad de URLs a visitar (None = sin límite).
/// =================================================================================
pub struct Spiders {
    start_url: String,
    max_depth: usize,
    visited: HashSet<String>,
    found_links: HashSet<String>,
    queue: VecDeque<(String, usize)>,
    max_urls: Option<usize>,
}

impl Spiders {
    /// Crea una nueva instancia del spider.
    ///
    /// # Parámetros:
    /// - `start_url`: URL inicial.
    /// - `max_depth`: Profundidad máxima.
    /// - `max_urls`: Límite opcional de URLs a visitar.
    ///
    /// # Ejemplo:
    /// ```rust,ignore
    /// use dino_search::spider::Spiders;
    /// let spider = Spiders::new("https://example.com", 2, Some(10));
    /// ```
    pub fn new(start_url: &str, max_depth: usize, max_urls: Option<usize>) -> Self {
        let mut queue = VecDeque::new();
        queue.push_back((start_url.to_string(), 0));

        Self {
            start_url: start_url.to_string(),
            max_depth,
            visited: HashSet::new(),
            found_links: HashSet::new(),
            queue,
            max_urls,
        }
    }

    /// Inicia el rastreo web.
    ///
    /// Este método recorre las páginas en la cola (`queue`) hasta agotar
    /// el límite de profundidad o el número máximo de URLs (si se estableció).
    ///
    /// - Evita visitar la misma URL más de una vez.
    /// - Extrae todos los enlaces de cada página y los agrega a la cola.
    /// - Usa la función `fetch_url` para realizar las peticiones HTTP.
    #[instrument(skip(self))]
    pub async fn crawl(&mut self) -> Result<()> {
        info!("Starting web crawl");
        
        while let Some((url, depth)) = self.queue.pop_front() {
            // Si hay un límite de URLs y ya se alcanzó, detener
            if let Some(limit) = self.max_urls {
                if self.visited.len() >= limit {
                    info!(
                        limit = limit,
                        visited = self.visited.len(),
                        "URL limit reached, stopping crawler"
                    );
                    break;
                }
            }

            // Si se superó la profundidad máxima, saltar esta URL
            if depth > self.max_depth {
                debug!(url = %url, depth = depth, max_depth = self.max_depth, "Skipping URL due to depth limit");
                continue;
            }

            // Si ya visitamos esta URL, saltar
            if self.visited.contains(&url) {
                debug!(url = %url, "Skipping already visited URL");
                continue;
            }

            info!(url = %url, depth = depth, "Crawling URL");
            self.visited.insert(url.clone());

            // Descargar HTML usando la función fetch_url con manejo de errores apropiado
            let body = match fetch_url(&url).await {
                Ok(text) => {
                    debug!(
                        url = %url,
                        content_length = text.len(),
                        "Successfully fetched content"
                    );
                    text
                }
                Err(e) => {
                    error!(
                        url = %url,
                        error = %e,
                        "Failed to fetch URL"
                    );
                    continue; // Continue with next URL instead of failing silently
                }
            };

            // Usar Linker para extraer links
            let mut linker = Linker::new(50); // Límite de 50 enlaces por página
            
            match linker.extract_links(&body) {
                Ok(_) => {
                    let links = linker.get_links();
                    debug!(
                        url = %url,
                        links_found = links.len(),
                        "Successfully extracted links"
                    );

                    for link in links {
                        match self.normalize_url(&url, link) {
                            Ok(full_url) => {
                                self.found_links.insert(full_url.clone());
                                self.queue.push_back((full_url, depth + 1));
                            }
                            Err(e) => {
                                warn!(
                                    base_url = %url,
                                    link = %link,
                                    error = %e,
                                    "Failed to normalize URL"
                                );
                            }
                        }
                    }
                }
                Err(e) => {
                    error!(url = %url, error = %e, "Failed to extract links");
                    // Continue processing other URLs even if link extraction fails
                }
            }
        }
        
        info!(
            urls_visited = self.visited.len(),
            links_found = self.found_links.len(),
            "Crawling completed"
        );
        
        Ok(())
    }

    /// Convierte un enlace relativo en una URL completa.
    ///
    /// # Parámetros:
    /// - `base`: URL base desde la que se encontró el enlace.
    /// - `link`: enlace encontrado (puede ser relativo o absoluto).
    ///
    /// # Retorna:
    /// Una cadena con la URL normalizada (completa).
    /// 
    /// # Errores:
    /// Retorna `DinoSearchError::InvalidUrl` si la URL no se puede parsear o unir.
    fn normalize_url(&self, base: &str, link: &str) -> Result<String> {
        let base_url = Url::parse(base)
            .map_err(|_| DinoSearchError::InvalidUrl {
                url: base.to_string(),
                reason: "Invalid base URL format".to_string(),
            })?;
            
        let joined_url = base_url.join(link)
            .map_err(|_| DinoSearchError::InvalidUrl {
                url: link.to_string(),
                reason: format!("Cannot join with base URL: {}", base),
            })?;
            
        Ok(joined_url.to_string())
    }

    /// Muestra en consola todas las URLs visitadas y todos los enlaces encontrados.
    ///
    /// - `visited`: URLs efectivamente visitadas.
    /// - `found_links`: todos los enlaces descubiertos durante el rastreo.
    pub fn show_results(&self) {
        info!("=== Crawling Results ===");
        info!(
            visited_count = self.visited.len(),
            found_links_count = self.found_links.len(),
            "Crawling statistics"
        );
        
        println!("\n=== URLs visitadas ===");
        for url in &self.visited {
            println!("{}", url);
        }

        // Uncomment if you want to see all found links
        // println!("\n=== Todos los enlaces encontrados ===");
        // for link in &self.found_links {
        //     println!("{}", link);
        // }
    }
}

use std::collections::{HashSet, VecDeque};
use scraper::{Html, Selector};
use url::Url;
use crate::request::fetch_url;
use crate::parser::linker::Linker; // 🔹 Importamos tu parser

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
    /// ```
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
    pub async fn crawl(&mut self) {
        while let Some((url, depth)) = self.queue.pop_front() {
            // Si hay un límite de URLs y ya se alcanzó, detener
            if let Some(limit) = self.max_urls {
                if self.visited.len() >= limit {
                    println!("\n[Spider] Límite de {} URLs alcanzado, deteniendo.", limit);
                    break;
                }
            }

            // Si se superó la profundidad máxima, saltar esta URL
            if depth > self.max_depth {
                continue;
            }

            // Si ya visitamos esta URL, saltar
            if self.visited.contains(&url) {
                continue;
            }

            println!("[Spider (winsy)] Visitando: {}", url);
            self.visited.insert(url.clone());

            // Descargar HTML usando la función fetch_url
            let body = match fetch_url(&url).await {
                Ok(text) => text,
                Err(_) => continue, // Si falla la petición, seguir con la siguiente URL
            };

             //Usar Linker para extraer links
            let mut linker = Linker::new(50); // Límite de 50 enlaces por página
            linker.extract_links(&body);

            for link in linker.get_links() {
                let full_url = self.normalize_url(&url, link);
                self.found_links.insert(full_url.clone());
                self.queue.push_back((full_url, depth + 1));
            }
        }
    }

    /// Convierte un enlace relativo en una URL completa.
    ///
    /// # Parámetros:
    /// - `base`: URL base desde la que se encontró el enlace.
    /// - `link`: enlace encontrado (puede ser relativo o absoluto).
    ///
    /// # Retorna:
    /// Una cadena con la URL normalizada (completa).
    fn normalize_url(&self, base: &str, link: &str) -> String {
        if let Ok(base_url) = Url::parse(base) {
            if let Ok(joined) = base_url.join(link) {
                return joined.into();
            }
        }
        link.to_string()
    }

    /// Muestra en consola todas las URLs visitadas y todos los enlaces encontrados.
    ///
    /// - `visited`: URLs efectivamente visitadas.
    /// - `found_links`: todos los enlaces descubiertos durante el rastreo.
    pub fn show_results(&self) {
        println!("\n=== URLs visitadas ===");
        for url in &self.visited {
            println!("{}", url);
        }

        // println!("\n=== Todos los enlaces encontrados ===");
        // for link in &self.found_links {
        //     println!("{}", link);
        // }
    }
}

use scraper::{Html, Selector};
use crate::error::{DinoSearchError, Result};
use tracing::{debug, instrument};

/// Objeto para extraer y almacenar enlaces desde HTML.
pub struct Linker {
    pub limit: u8, // límite máximo de enlaces
    pub data_links: Vec<String>,
}

impl Linker {
    /// Crea un nuevo `Linker` con un límite de enlaces.
    pub fn new(limit: u8) -> Self {
        Self {
            limit,
            data_links: Vec::new(),
        }
    }

    /// Devuelve los enlaces almacenados.
    pub fn get_links(&self) -> &Vec<String> {
        &self.data_links
    }

    /// Extrae enlaces de un documento HTML y los guarda.
    /// Evita guardar más enlaces que el límite definido.
    /// 
    /// # Errores:
    /// Retorna `DinoSearchError::ParseError` si el HTML no se puede parsear.
    #[instrument(skip(self, html))]
    pub fn extract_links(&mut self, html: &str) -> Result<()> {
        debug!(html_length = html.len(), limit = self.limit, "Extracting links from HTML");
        
        let document = Html::parse_document(html);
        let selector = Selector::parse("a")
            .map_err(|e| DinoSearchError::ParseError {
                url: "unknown".to_string(),
                message: format!("Failed to parse CSS selector 'a': {:?}", e),
            })?;

        let mut extracted_count = 0;
        for element in document.select(&selector) {
            if let Some(href) = element.value().attr("href") {
                if (self.data_links.len() as u8) < self.limit {
                    // Evitar duplicados
                    if !self.data_links.contains(&href.to_string()) {
                        self.data_links.push(href.to_string());
                        extracted_count += 1;
                    }
                } else {
                    debug!(
                        limit = self.limit,
                        "Link extraction limit reached"
                    );
                    break;
                }
            }
        }
        
        debug!(
            extracted_count = extracted_count,
            total_links = self.data_links.len(),
            "Link extraction completed"
        );
        
        Ok(())
    }
}

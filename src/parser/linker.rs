use scraper::{Html, Selector};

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
    pub fn extract_links(&mut self, html: &str) {
        let document = Html::parse_document(html);
        let selector = Selector::parse("a").unwrap();

        for element in document.select(&selector) {
            if let Some(href) = element.value().attr("href") {
                if (self.data_links.len() as u8) < self.limit {
                    // Evitar duplicados
                    if !self.data_links.contains(&href.to_string()) {
                        self.data_links.push(href.to_string());
                    }
                } else {
                    break;
                }
            }
        }
    }
}

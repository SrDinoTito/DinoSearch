use scraper::{Html, Selector};

pub struct Linker {
    pub limit: u8, // límite de cantidad de links
    pub data_links: Vec<String>,
}

impl Linker {
    /// Constructor
    pub fn new(limit: u8) -> Self {
        Self {
            limit,
            data_links: Vec::new(),
        }
    }

    /// Devuelve los links almacenados
    pub fn get_links(&self) -> &Vec<String> {
        &self.data_links
    }

    /// Extrae links del HTML y los guarda en el propio Linker
    pub fn extract_links(&mut self, html: &str) {
        let document = Html::parse_document(html);
        let selector = Selector::parse("a").unwrap();

        for element in document.select(&selector) {
            if let Some(href) = element.value().attr("href") {
                if (self.data_links.len() as u8) < self.limit {
                    self.data_links.push(href.to_string());
                } else {
                    break; 
                }
            }
        }
    }
}
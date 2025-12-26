//! # Extractor de Contenido
//!
//! Extrae texto y metadatos de documentos HTML.

use scraper::{Html, Selector};
use crate::error::Result;

/// Contenido extraído de un documento HTML
#[derive(Debug, Clone)]
pub struct ExtractedContent {
    pub title: Option<String>,
    pub text: String,
    pub meta_description: Option<String>,
    pub meta_keywords: Vec<String>,
    pub word_count: usize,
    pub language: Option<String>,
}

/// Extractor de contenido HTML
pub struct ContentExtractor;

impl ContentExtractor {
    /// Crea una nueva instancia del extractor
    pub fn new() -> Self {
        Self
    }

    /// Extrae contenido de HTML
    pub fn extract(&self, html: &str) -> Result<ExtractedContent> {
        let document = Html::parse_document(html);

        let title = self.extract_title(&document);
        let text = self.extract_text(&document);
        let meta_description = self.extract_meta_description(&document);
        let meta_keywords = self.extract_meta_keywords(&document);
        let word_count = self.count_words(&text);
        let language = self.extract_language(&document);

        Ok(ExtractedContent {
            title,
            text,
            meta_description,
            meta_keywords,
            word_count,
            language,
        })
    }

    /// Extrae el título del documento
    fn extract_title(&self, document: &Html) -> Option<String> {
        let selector = Selector::parse("title").ok()?;
        document
            .select(&selector)
            .next()
            .map(|el| el.text().collect::<String>().trim().to_string())
    }

    /// Extrae el texto visible del documento
    fn extract_text(&self, document: &Html) -> String {
        // Selectores para elementos que contienen texto visible
        let selectors = vec!["p", "h1", "h2", "h3", "h4", "h5", "h6", "li", "td", "th"];
        
        let mut text_parts = Vec::new();
        
        for selector_str in selectors {
            if let Ok(selector) = Selector::parse(selector_str) {
                for element in document.select(&selector) {
                    let text: String = element.text().collect();
                    let trimmed = text.trim();
                    if !trimmed.is_empty() {
                        text_parts.push(trimmed.to_string());
                    }
                }
            }
        }

        text_parts.join(" ")
    }

    /// Extrae la meta descripción
    fn extract_meta_description(&self, document: &Html) -> Option<String> {
        let selector = Selector::parse("meta[name='description']").ok()?;
        document
            .select(&selector)
            .next()
            .and_then(|el| el.value().attr("content"))
            .map(|s| s.trim().to_string())
    }

    /// Extrae las meta keywords
    fn extract_meta_keywords(&self, document: &Html) -> Vec<String> {
        let selector = Selector::parse("meta[name='keywords']").ok();
        if let Some(sel) = selector {
            if let Some(element) = document.select(&sel).next() {
                if let Some(content) = element.value().attr("content") {
                    return content
                        .split(',')
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect();
                }
            }
        }
        Vec::new()
    }

    /// Cuenta las palabras en el texto
    fn count_words(&self, text: &str) -> usize {
        text.split_whitespace().count()
    }

    /// Extrae el idioma del documento
    fn extract_language(&self, document: &Html) -> Option<String> {
        let selector = Selector::parse("html").ok()?;
        document
            .select(&selector)
            .next()
            .and_then(|el| el.value().attr("lang"))
            .map(|s| s.to_string())
    }
}

impl Default for ContentExtractor {
    fn default() -> Self {
        Self::new()
    }
}

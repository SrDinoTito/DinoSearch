//! # Validador de robots.txt
//!
//! Implementa parsing y validación de directivas robots.txt

use std::collections::HashMap;
use std::sync::RwLock;
use crate::error::Result;
use tracing::{debug, warn};

/// Reglas de robots.txt para un dominio
#[derive(Debug, Clone)]
pub struct RobotRules {
    pub disallowed_paths: Vec<String>,
    pub allowed_paths: Vec<String>,
    pub crawl_delay: Option<u64>,
}

impl RobotRules {
    /// Crea reglas vacías (permite todo)
    pub fn allow_all() -> Self {
        Self {
            disallowed_paths: vec![],
            allowed_paths: vec![],
            crawl_delay: None,
        }
    }

    /// Verifica si una ruta está permitida
    pub fn is_allowed(&self, path: &str) -> bool {
        // Verificar si está explícitamente permitida
        for allowed in &self.allowed_paths {
            if path.starts_with(allowed) {
                return true;
            }
        }

        // Verificar si está explícitamente prohibida
        for disallowed in &self.disallowed_paths {
            if path.starts_with(disallowed) {
                return false;
            }
        }

        // Por defecto, permitir
        true
    }
}

/// Validador de robots.txt con cache
pub struct RobotsValidator {
    cache: RwLock<HashMap<String, RobotRules>>,
}

impl RobotsValidator {
    /// Crea un nuevo validador
    pub fn new() -> Self {
        Self {
            cache: RwLock::new(HashMap::new()),
        }
    }

    /// Verifica si una URL está permitida según robots.txt
    pub async fn is_allowed(&self, url: &str) -> bool {
        let domain = match self.extract_domain(url) {
            Some(d) => d,
            None => {
                warn!(url = %url, "No se pudo extraer dominio");
                return true; // Permitir si no se puede parsear
            }
        };

        // Verificar cache
        {
            let cache = self.cache.read().unwrap();
            if let Some(rules) = cache.get(&domain) {
                let path = self.extract_path(url);
                return rules.is_allowed(&path);
            }
        }

        // Obtener y cachear reglas
        let rules = self.fetch_robots_txt(&domain).await;
        {
            let mut cache = self.cache.write().unwrap();
            cache.insert(domain.clone(), rules.clone());
        }

        let path = self.extract_path(url);
        rules.is_allowed(&path)
    }

    /// Obtiene el crawl delay para un dominio
    pub async fn get_crawl_delay(&self, url: &str) -> Option<u64> {
        let domain = self.extract_domain(url)?;

        let cache = self.cache.read().unwrap();
        cache.get(&domain).and_then(|rules| rules.crawl_delay)
    }

    /// Extrae el dominio de una URL
    fn extract_domain(&self, url: &str) -> Option<String> {
        url::Url::parse(url)
            .ok()
            .and_then(|u| u.host_str().map(String::from))
    }

    /// Extrae el path de una URL
    fn extract_path(&self, url: &str) -> String {
        url::Url::parse(url)
            .ok()
            .map(|u| u.path().to_string())
            .unwrap_or_else(|| "/".to_string())
    }

    /// Obtiene y parsea robots.txt de un dominio
    async fn fetch_robots_txt(&self, domain: &str) -> RobotRules {
        let robots_url = format!("https://{}/robots.txt", domain);
        
        debug!(domain = %domain, "Obteniendo robots.txt");

        // Intentar obtener robots.txt
        let content = match crate::request::fetch_url(&robots_url).await {
            Ok(text) => text,
            Err(_) => {
                debug!(domain = %domain, "No se pudo obtener robots.txt, permitiendo todo");
                return RobotRules::allow_all();
            }
        };

        self.parse_robots_txt(&content)
    }

    /// Parsea el contenido de robots.txt
    /// 
    /// # Parámetros
    /// - `content`: Contenido del archivo robots.txt
    /// 
    /// # Retorna
    /// Reglas parseadas del archivo robots.txt
    pub fn parse_robots_txt(&self, content: &str) -> RobotRules {
        let mut disallowed = vec![];
        let mut allowed = vec![];
        let mut crawl_delay = None;
        let mut in_our_section = false;

        for line in content.lines() {
            let line = line.trim();
            
            // Ignorar comentarios y líneas vacías
            if line.is_empty() || line.starts_with('#') {
                continue;
            }

            let lower = line.to_lowercase();

            // Detectar si es nuestra sección (User-agent: *)
            if lower.starts_with("user-agent:") {
                in_our_section = lower.contains('*') || lower.contains("dinosearch");
                continue;
            }

            if !in_our_section {
                continue;
            }

            // Parsear directivas
            if lower.starts_with("disallow:") {
                if let Some(path) = line.split(':').nth(1) {
                    let path = path.trim();
                    if !path.is_empty() {
                        disallowed.push(path.to_string());
                    }
                }
            } else if lower.starts_with("allow:") {
                if let Some(path) = line.split(':').nth(1) {
                    let path = path.trim();
                    if !path.is_empty() {
                        allowed.push(path.to_string());
                    }
                }
            } else if lower.starts_with("crawl-delay:") {
                if let Some(delay_str) = line.split(':').nth(1) {
                    if let Ok(delay) = delay_str.trim().parse::<u64>() {
                        crawl_delay = Some(delay);
                    }
                }
            }
        }

        RobotRules {
            disallowed_paths: disallowed,
            allowed_paths: allowed,
            crawl_delay,
        }
    }
}

impl Default for RobotsValidator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_robots_txt() {
        let validator = RobotsValidator::new();
        let content = r#"
User-agent: *
Disallow: /admin/
Disallow: /private/
Allow: /public/
Crawl-delay: 1
        "#;

        let rules = validator.parse_robots_txt(content);
        
        assert_eq!(rules.disallowed_paths.len(), 2);
        assert_eq!(rules.allowed_paths.len(), 1);
        assert_eq!(rules.crawl_delay, Some(1));
    }

    #[test]
    fn test_is_allowed() {
        let rules = RobotRules {
            disallowed_paths: vec!["/admin/".to_string(), "/private/".to_string()],
            allowed_paths: vec!["/public/".to_string()],
            crawl_delay: None,
        };

        assert!(!rules.is_allowed("/admin/users"));
        assert!(!rules.is_allowed("/private/data"));
        assert!(rules.is_allowed("/public/page"));
        assert!(rules.is_allowed("/other/page"));
    }
}

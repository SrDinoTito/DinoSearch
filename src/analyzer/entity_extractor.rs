//! # Extractor de Entidades
//!
//! Extrae entidades nombradas de texto (NER básico).

/// Entidad nombrada extraída
#[derive(Debug, Clone)]
pub struct NamedEntity {
    pub text: String,
    pub entity_type: EntityType,
    pub confidence: f32,
    pub start_position: usize,
    pub end_position: usize,
}

/// Tipos de entidades
#[derive(Debug, Clone, PartialEq)]
pub enum EntityType {
    Person,
    Organization,
    Location,
    Date,
    Unknown,
}

impl EntityType {
    pub fn as_str(&self) -> &str {
        match self {
            EntityType::Person => "PERSON",
            EntityType::Organization => "ORGANIZATION",
            EntityType::Location => "LOCATION",
            EntityType::Date => "DATE",
            EntityType::Unknown => "UNKNOWN",
        }
    }
}

/// Extractor de entidades nombradas (implementación básica)
pub struct EntityExtractor;

impl EntityExtractor {
    /// Crea una nueva instancia del extractor
    pub fn new() -> Self {
        Self
    }

    /// Extrae entidades del texto
    pub fn extract(&self, text: &str) -> Vec<NamedEntity> {
        let mut entities = Vec::new();

        // Implementación básica: detectar palabras capitalizadas
        entities.extend(self.extract_capitalized_entities(text));
        
        // Detectar fechas simples
        entities.extend(self.extract_dates(text));

        entities
    }

    /// Extrae entidades basadas en capitalización
    fn extract_capitalized_entities(&self, text: &str) -> Vec<NamedEntity> {
        let mut entities = Vec::new();
        let words: Vec<&str> = text.split_whitespace().collect();
        
        let mut position = 0;
        for word in words {
            let trimmed = word.trim_matches(|c: char| !c.is_alphanumeric());
            
            if !trimmed.is_empty() && trimmed.chars().next().unwrap().is_uppercase() {
                // Determinar tipo de entidad (simplificado)
                let entity_type = self.guess_entity_type(trimmed);
                
                entities.push(NamedEntity {
                    text: trimmed.to_string(),
                    entity_type,
                    confidence: 0.6, // Confianza baja para método simple
                    start_position: position,
                    end_position: position + trimmed.len(),
                });
            }
            
            position += word.len() + 1;
        }

        entities
    }

    /// Extrae fechas del texto
    fn extract_dates(&self, text: &str) -> Vec<NamedEntity> {
        let mut entities = Vec::new();
        
        // Patrón simple para fechas: DD/MM/YYYY o YYYY-MM-DD
        let date_patterns = vec![
            r"\d{2}/\d{2}/\d{4}",
            r"\d{4}-\d{2}-\d{2}",
        ];

        for pattern in date_patterns {
            if let Ok(re) = regex::Regex::new(pattern) {
                for mat in re.find_iter(text) {
                    entities.push(NamedEntity {
                        text: mat.as_str().to_string(),
                        entity_type: EntityType::Date,
                        confidence: 0.9,
                        start_position: mat.start(),
                        end_position: mat.end(),
                    });
                }
            }
        }

        entities
    }

    /// Adivina el tipo de entidad (muy simplificado)
    fn guess_entity_type(&self, word: &str) -> EntityType {
        // Lista simple de palabras comunes para organizaciones
        let org_indicators = vec!["Inc", "Corp", "Ltd", "LLC", "SA", "SL"];
        
        for indicator in org_indicators {
            if word.contains(indicator) {
                return EntityType::Organization;
            }
        }

        // Por defecto, asumir que es una persona o lugar
        EntityType::Unknown
    }
}

impl Default for EntityExtractor {
    fn default() -> Self {
        Self::new()
    }
}

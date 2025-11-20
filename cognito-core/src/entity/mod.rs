//! Entity extraction and linking module
//!
//! This module provides entity extraction from text content
//! and linking to the knowledge graph.

use crate::{graph::NodeType, Error, Result};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// An extracted entity from text
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entity {
    pub id: Uuid,
    pub text: String,
    pub entity_type: EntityType,
    pub confidence: f32,
    pub position: EntityPosition,
}

/// Position of entity in source text
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityPosition {
    pub start: usize,
    pub end: usize,
}

/// Type of extracted entity
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum EntityType {
    Person,
    Organization,
    Location,
    Date,
    Concept,
    Technology,
    Project,
    Unknown,
}

impl From<EntityType> for NodeType {
    fn from(entity_type: EntityType) -> Self {
        match entity_type {
            EntityType::Person => NodeType::Person,
            EntityType::Location => NodeType::Place,
            EntityType::Date => NodeType::Date,
            EntityType::Project => NodeType::Project,
            EntityType::Concept | EntityType::Technology => NodeType::Concept,
            EntityType::Organization => NodeType::Custom("organization".to_string()),
            EntityType::Unknown => NodeType::Custom("unknown".to_string()),
        }
    }
}

/// Entity extractor for identifying concepts in text
pub struct EntityExtractor {
    // In a full implementation, this would contain NLP models
    // For Phase 1, we'll use simple pattern matching
}

impl EntityExtractor {
    /// Create a new entity extractor
    pub fn new() -> Result<Self> {
        Ok(Self {})
    }

    /// Extract entities from text
    pub fn extract(&self, text: &str) -> Result<Vec<Entity>> {
        let mut entities = Vec::new();

        // Simple pattern-based extraction for Phase 1
        // In Phase 2, this would use local LLM models

        // Extract potential project names (capitalized words)
        for (i, word) in text.split_whitespace().enumerate() {
            if self.is_capitalized(word) && word.len() > 3 {
                entities.push(Entity {
                    id: Uuid::new_v4(),
                    text: word.trim_matches(|c: char| !c.is_alphanumeric()).to_string(),
                    entity_type: EntityType::Concept,
                    confidence: 0.5,
                    position: EntityPosition {
                        start: i * 10, // Approximate
                        end: i * 10 + word.len(),
                    },
                });
            }
        }

        // Extract dates (simple YYYY-MM-DD pattern)
        let date_regex = regex::Regex::new(r"\d{4}-\d{2}-\d{2}").unwrap();
        for cap in date_regex.captures_iter(text) {
            let mat = cap.get(0).unwrap();
            entities.push(Entity {
                id: Uuid::new_v4(),
                text: mat.as_str().to_string(),
                entity_type: EntityType::Date,
                confidence: 0.9,
                position: EntityPosition {
                    start: mat.start(),
                    end: mat.end(),
                },
            });
        }

        // Extract URLs
        let url_regex = regex::Regex::new(r"https?://[^\s]+").unwrap();
        for cap in url_regex.captures_iter(text) {
            let mat = cap.get(0).unwrap();
            entities.push(Entity {
                id: Uuid::new_v4(),
                text: mat.as_str().to_string(),
                entity_type: EntityType::Concept,
                confidence: 0.8,
                position: EntityPosition {
                    start: mat.start(),
                    end: mat.end(),
                },
            });
        }

        Ok(entities)
    }

    /// Extract key concepts (simple TF-IDF approximation)
    pub fn extract_concepts(&self, text: &str) -> Result<Vec<String>> {
        let words: Vec<String> = text
            .split_whitespace()
            .map(|w| w.to_lowercase())
            .filter(|w| w.len() > 4) // Filter short words
            .filter(|w| !self.is_stop_word(w))
            .collect();

        // Count word frequencies
        let mut freq_map = std::collections::HashMap::new();
        for word in &words {
            *freq_map.entry(word.clone()).or_insert(0) += 1;
        }

        // Sort by frequency
        let mut sorted: Vec<_> = freq_map.into_iter().collect();
        sorted.sort_by(|a, b| b.1.cmp(&a.1));

        // Take top concepts
        Ok(sorted.into_iter().take(10).map(|(word, _)| word).collect())
    }

    fn is_capitalized(&self, word: &str) -> bool {
        word.chars().next().map(|c| c.is_uppercase()).unwrap_or(false)
    }

    fn is_stop_word(&self, word: &str) -> bool {
        // Simple English stop words list
        const STOP_WORDS: &[&str] = &[
            "the", "be", "to", "of", "and", "a", "in", "that", "have", "i",
            "it", "for", "not", "on", "with", "he", "as", "you", "do", "at",
            "this", "but", "his", "by", "from", "they", "we", "say", "her", "she",
            "or", "an", "will", "my", "one", "all", "would", "there", "their",
        ];

        STOP_WORDS.contains(&word)
    }
}

impl Default for EntityExtractor {
    fn default() -> Self {
        Self::new().unwrap()
    }
}

/// Entity linker for connecting entities to the knowledge graph
pub struct EntityLinker {
    similarity_threshold: f32,
}

impl EntityLinker {
    /// Create a new entity linker
    pub fn new(similarity_threshold: f32) -> Self {
        Self {
            similarity_threshold,
        }
    }

    /// Determine if an entity should be linked to an existing node
    pub fn should_link(&self, similarity: f32) -> bool {
        similarity >= self.similarity_threshold
    }
}

impl Default for EntityLinker {
    fn default() -> Self {
        Self::new(0.7) // 70% similarity threshold
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_entities() {
        let extractor = EntityExtractor::new().unwrap();
        let text = "I met with Alice on 2024-01-15 to discuss the Cognito project.";

        let entities = extractor.extract(text).unwrap();

        // Should extract at least the date
        let dates: Vec<_> = entities
            .iter()
            .filter(|e| e.entity_type == EntityType::Date)
            .collect();
        assert_eq!(dates.len(), 1);
        assert_eq!(dates[0].text, "2024-01-15");
    }

    #[test]
    fn test_extract_concepts() {
        let extractor = EntityExtractor::new().unwrap();
        let text = "Machine learning is transforming artificial intelligence. \
                    Deep learning models are becoming more sophisticated.";

        let concepts = extractor.extract_concepts(text).unwrap();

        // Should extract key terms
        assert!(concepts.contains(&"learning".to_string()));
        assert!(!concepts.contains(&"the".to_string())); // Stop word
    }

    #[test]
    fn test_entity_type_to_node_type() {
        assert!(matches!(
            NodeType::from(EntityType::Person),
            NodeType::Person
        ));
        assert!(matches!(
            NodeType::from(EntityType::Concept),
            NodeType::Concept
        ));
    }
}

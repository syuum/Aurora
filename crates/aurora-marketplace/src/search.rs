use crate::registry::{Registry, PluginEntry};
use aurora_core::error::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchQuery {
    pub keyword: Option<String>,
    pub category: Option<String>,
    pub tags: Vec<String>,
    pub min_rating: Option<f32>,
    pub sort_by: SortBy,
    pub limit: usize,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum SortBy {
    Relevance,
    Downloads,
    Rating,
    Latest,
    Alphabetical,
}

impl Default for SearchQuery {
    fn default() -> Self {
        Self {
            keyword: None,
            category: None,
            tags: Vec::new(),
            min_rating: None,
            sort_by: SortBy::Relevance,
            limit: 20,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub entry: PluginEntry,
    pub relevance_score: f32,
}

pub fn search(registry: &Registry, query: SearchQuery) -> Result<Vec<SearchResult>> {
    let mut results = Vec::new();

    for entry in registry.list() {
        // Apply filters
        if let Some(ref keyword) = query.keyword {
            if !matches_keyword(&entry, keyword) {
                continue;
            }
        }

        if let Some(ref category) = query.category {
            if !entry.tags.contains(category) {
                continue;
            }
        }

        if !query.tags.is_empty() {
            if !query.tags.iter().any(|tag| entry.tags.contains(tag)) {
                continue;
            }
        }

        if let Some(min_rating) = query.min_rating {
            if entry.rating < min_rating {
                continue;
            }
        }

        let relevance_score = calculate_relevance(&entry, &query);
        results.push(SearchResult {
            entry,
            relevance_score,
        });
    }

    // Sort results
    match query.sort_by {
        SortBy::Relevance => results.sort_by(|a, b| {
            b.relevance_score
                .partial_cmp(&a.relevance_score)
                .unwrap_or(std::cmp::Ordering::Equal)
        }),
        SortBy::Downloads => results.sort_by(|a, b| b.entry.downloads.cmp(&a.entry.downloads)),
        SortBy::Rating => results.sort_by(|a, b| {
            b.entry
                .rating
                .partial_cmp(&a.entry.rating)
                .unwrap_or(std::cmp::Ordering::Equal)
        }),
        SortBy::Latest => results.sort_by(|a, b| b.entry.updated_at.cmp(&a.entry.updated_at)),
        SortBy::Alphabetical => results.sort_by(|a, b| a.entry.name.cmp(&b.entry.name)),
    }

    results.truncate(query.limit);
    Ok(results)
}

fn matches_keyword(entry: &PluginEntry, keyword: &str) -> bool {
    let keyword_lower = keyword.to_lowercase();
    entry.name.to_lowercase().contains(&keyword_lower)
        || entry.description.to_lowercase().contains(&keyword_lower)
        || entry.author.to_lowercase().contains(&keyword_lower)
        || entry.tags.iter().any(|tag| tag.to_lowercase().contains(&keyword_lower))
}

fn calculate_relevance(entry: &PluginEntry, query: &SearchQuery) -> f32 {
    let mut score = 0.0;

    if let Some(ref keyword) = query.keyword {
        let keyword_lower = keyword.to_lowercase();
        
        // Exact name match: highest score
        if entry.name.to_lowercase() == keyword_lower {
            score += 100.0;
        } else if entry.name.to_lowercase().contains(&keyword_lower) {
            score += 50.0;
        }

        // Description match
        if entry.description.to_lowercase().contains(&keyword_lower) {
            score += 30.0;
        }

        // Tag match
        if entry
            .tags
            .iter()
            .any(|tag| tag.to_lowercase() == keyword_lower)
        {
            score += 20.0;
        }
    }

    // Add popularity factors
    score += (entry.downloads as f32).log10() * 10.0;
    score += entry.rating * 5.0;

    score
}

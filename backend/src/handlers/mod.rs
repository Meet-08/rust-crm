use serde::Deserialize;

pub mod activities;
pub mod auth;
pub mod customers;
pub mod dashboard;
pub mod deals;
pub mod health;
pub mod leads;
pub mod report;
pub mod users;

#[derive(Deserialize, Default)]
pub struct SearchQuery {
    pub q: Option<String>,
    pub stage: Option<String>,
}

impl SearchQuery {
    pub fn pattern(&self) -> String {
        match self.q.as_deref().map(str::trim) {
            Some(text) if !text.is_empty() => format!("%{}%", text),
            _ => "%".to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_search_query_pattern_with_query() {
        let query = SearchQuery {
            q: Some("  Test  ".to_string()),
            stage: None,
        };
        assert_eq!(query.pattern(), "%Test%");
    }

    #[test]
    fn test_search_query_pattern_without_query() {
        let query = SearchQuery {
            q: None,
            stage: None,
        };
        assert_eq!(query.pattern(), "%".to_string());
    }

    #[test]
    fn test_search_query_pattern_empty_query() {
        let query = SearchQuery {
            q: Some("               ".to_string()),
            stage: None,
        };
        assert_eq!(query.pattern(), "%".to_string());
    }
}

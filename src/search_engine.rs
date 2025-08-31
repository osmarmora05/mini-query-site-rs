#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SearchEngine {
    Google,
    DuckDuckGo,
    Bing,
}

impl SearchEngine {
    fn engines() -> &'static [(SearchEngine, &'static str, &'static str)] {
        &[
            (SearchEngine::Google, "Google", "https://www.google.com/"),
            (
                SearchEngine::DuckDuckGo,
                "DuckDuckGo",
                "https://duckduckgo.com/",
            ),
            (SearchEngine::Bing, "Bing", "https://www.bing.com/"),
        ]
    }

    pub fn names() -> Vec<&'static str> {
        let mut result = Vec::new();
        for (_, name, _) in Self::engines() {
            result.push(*name);
        }
        result
    }

    pub fn from_name(name: &str) -> Self {
        for (engine, n, _) in Self::engines() {
            if *n == name {
                return *engine;
            }
        }
        panic!("Invalid engine name");
    }

    pub fn as_url(engine: SearchEngine) -> &'static str {
        for (eng, _, url) in Self::engines() {
            if *eng == engine {
                return url;
            }
        }
        ""
    }

    pub fn generate_search_engine_url_with_site_and_key_word(
        engine: SearchEngine,
        domain: Option<String>,
        key_word: String,
    ) -> String {
        let base_url = Self::as_url(engine);

        let (path, query_prefix) = match engine {
            SearchEngine::Google | SearchEngine::Bing => ("/search", "?q="),
            SearchEngine::DuckDuckGo => ("", "?q="),
        };

        let query = match domain {
            Some(val) => format!("{}site:{}{}", query_prefix, val, key_word),
            None => format!("{}{}", query_prefix, key_word),
        };

        format!("{}{}{}", base_url, path, query)
    }
}

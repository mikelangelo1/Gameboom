use serde::{Deserialize, Serialize};

/// Represents the five major sports supported by the engine
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Sport {
    Basketball,
    Football,    // American Football
    Soccer,
    Baseball,
    Hockey,
}

impl Sport {
    pub fn all() -> Vec<Sport> {
        vec![
            Sport::Basketball,
            Sport::Football,
            Sport::Soccer,
            Sport::Baseball,
            Sport::Hockey,
        ]
    }

    pub fn as_str(&self) -> &str {
        match self {
            Sport::Basketball => "basketball",
            Sport::Football => "football",
            Sport::Soccer => "soccer",
            Sport::Baseball => "baseball",
            Sport::Hockey => "hockey",
        }
    }
}

impl std::fmt::Display for Sport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

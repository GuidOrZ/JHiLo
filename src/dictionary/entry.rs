use crate::dictionary::accent::{DictionaryAccent};

#[derive(Debug, Clone)]
pub struct DictionaryEntry {
    pub headword: Option<String>,
    pub reading: Option<String>,
    pub accent: Vec<DictionaryAccent>,
}

impl DictionaryEntry {
    pub fn new_parse_text(source: &str) -> Self{
        let parts : Vec<Option<&str>> = source.split('\t')
            .map(|part| (!part.is_empty()).then_some(part))
            .collect();

        let mut headword: Option<String> = None;
        let mut reading: Option<String> = None;
        let mut accent: Vec<DictionaryAccent> = Vec::new();

        for (i, part) in parts.iter().copied().enumerate() {
            match (i, part) {
                (0, p) => headword = p.map(str::to_owned),
                (1, p) => reading = p.map(str::to_owned),
                (2, Some(p)) => accent = DictionaryAccent::new_parse_text(p),
                _ => {}
            }
        };

        Self { headword, reading, accent}
    }
}

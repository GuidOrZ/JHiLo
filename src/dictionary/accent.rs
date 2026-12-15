#[derive(Debug, Clone)]
pub struct DictionaryAccent {
    #[allow(dead_code)]
    pub pos: Option<String>,
    pub number: usize,
}

impl DictionaryAccent {
    pub fn new_parse_text(source: &str) -> Vec<Self> {
        source.split(',')
            .filter_map(|part| {
                let part = part.trim();

                let (pos, value) = if let Some(start) = part.strip_prefix('(') {
                    let (label, rest) = start.split_once(')')?;
                    (Some(label.to_string()), rest)
                } else {
                    (None, part)
                };

                let number = value.trim().parse::<usize>().ok()?;

                Some(Self {pos, number})
            }).collect()
    }
}

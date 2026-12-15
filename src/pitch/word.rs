use crate::pitch::pitch_pattern::{PitchPattern};

#[derive(Debug)]
pub struct Word {
    pub headword: String,
    pub reading: String,
    pattern: PitchPattern
}

impl Word {
    pub fn new(headword: String, reading: String, accent: usize) -> Self {
        Self {
            pattern: PitchPattern::new(&reading, accent),
            headword,
            reading,
        }
    }

    pub fn to_graph(&self) -> [String; 3]{
        self.pattern.diagram()
    }

    pub fn to_pattern(&self) -> String {
        self.pattern.hl_notation()
    }
}

use crate::pitch::{
    diagram_symbols::{change::{LEFT_DOWN, LEFT_UP, RIGHT_DOWN, RIGHT_UP}, *}, mora::{
        Mora,
        Pitch::{
            self, High, Low
        },
        pitch_at,
        split_in_morae
    }
};

#[derive(Debug)]
pub enum PitchType {
    Heiban,
    Atamadaka,
    Nakadaka,
    Odaka
}

#[derive(Debug)]
pub struct PitchPattern {
    #[allow(dead_code)]
    pub kind : PitchType,
    #[allow(dead_code)]
    pub accent: usize,
    pub morae: Vec<Mora>
}

impl PitchPattern {
    pub fn new(furiganas: &str, accent: usize) -> Self {
        let kana = split_in_morae(furiganas);
        let len = kana.len();

        let kind = match accent {
            0 => PitchType::Heiban,
            1 => PitchType::Atamadaka,
            n if n == len => PitchType::Odaka,
            _ => PitchType::Nakadaka,
        };

        let morae = kana
            .into_iter()
            .enumerate()
            .map(|(i, k)| Mora::new(k, pitch_at(i, accent)))
            .collect();

        Self {kind, accent, morae}
    }

    pub fn hl_notation(&self) -> String {
        let mut notation = String::new();
        for mora in &self.morae {
            match mora.pitch {
                Low => {
                    notation.push('L');
                }
                High => {
                    notation.push('H');
                }
            }
        };

        notation.chars()
            .map(|c| c.to_string())
            .collect::<Vec<_>>()
            .join(" ")
    }

    pub fn diagram(&self) -> [String; 3] {
        let mut diagram: [String; 3] = [String::new(),String::new(),String::new()];

        let mut previus_pitch = None;

        for piece in &self.morae {
            let (flat, blank) = if piece.kana.chars().count() > 1 {(DOUBLE_FLAT, DOUBLE_BLANK)} else { (FLAT, BLANK)};

            match (previus_pitch, piece.pitch) {
                (Some(Pitch::Low), Pitch::High) => {
                    previus_pitch = Some(Pitch::High);

                    diagram[2].push_str(RIGHT_DOWN);
                    diagram[1].push_str(LEFT_UP);
                    diagram[0].push_str(LEAD_BLANK);

                    diagram[2].push_str(flat);
                    diagram[1].push_str(blank);
                    diagram[0].push_str(&piece.kana);
                }
                (Some(Pitch::High), Pitch::Low) => {
                    previus_pitch = Some(Pitch::Low);

                    diagram[2].push_str(LEFT_DOWN);
                    diagram[1].push_str(RIGHT_UP);
                    diagram[0].push_str(LEAD_BLANK);

                    diagram[2].push_str(blank);
                    diagram[1].push_str(flat);
                    diagram[0].push_str(&piece.kana);
                }
                (None, Pitch::Low) => {
                    previus_pitch = Some(Pitch::Low);

                    diagram[2].push_str(blank);
                    diagram[1].push_str(flat);
                    diagram[0].push_str(&piece.kana);
                }
                (None, Pitch::High) => {
                    previus_pitch = Some(Pitch::High);

                    diagram[2].push_str(flat);
                    diagram[1].push_str(blank);
                    diagram[0].push_str(&piece.kana);
                }
                (Some(Pitch::Low), Pitch::Low) => {
                    previus_pitch = Some(Pitch::Low);

                    diagram[2].push_str(LEAD_BLANK);
                    diagram[2].push_str(blank);

                    diagram[1].push_str(LEAD_LINE);
                    diagram[1].push_str(flat);

                    diagram[0].push_str(LEAD_BLANK);
                    diagram[0].push_str(&piece.kana);
                }
                (Some(Pitch::High), Pitch::High)=> {
                    previus_pitch = Some(Pitch::High);

                    diagram[2].push_str(LEAD_LINE);
                    diagram[2].push_str(flat);

                    diagram[1].push_str(LEAD_BLANK);
                    diagram[1].push_str(blank);

                    diagram[0].push_str(LEAD_BLANK);
                    diagram[0].push_str(&piece.kana);
                }
            }
        }

        diagram
    }
}

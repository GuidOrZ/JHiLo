#[derive(Debug, Clone, Copy)]
pub enum Pitch {
    Low,
    High,
}

#[derive(Debug)]
pub struct Mora {
    pub kana: String,
    pub pitch: Pitch
}

impl Mora {
    pub fn new(kana: String, pitch: Pitch) -> Self {
        Self { kana, pitch }
    }
}

fn is_combining(c: char) -> bool {
    matches!(
        c,
        'ゃ' | 'ゅ' | 'ょ' | 'ゎ' |
        'ャ' | 'ュ' | 'ョ' | 'ヮ' |
        'ぁ' | 'ぃ' | 'ぅ' | 'ぇ' |
        'ぉ' | 'ァ' | 'ィ' | 'ゥ' |
        'ェ' | 'ォ'
    )
}

pub fn split_in_morae(furiganas: &str) -> Vec<String> {
    let mut morae: Vec<String> = Vec::new();
    for c in furiganas.chars() {
        match morae.last_mut() {
            Some(last) if is_combining(c) => last.push(c),
            _ => morae.push(c.to_string()),
        }
    }
    morae
}

pub fn pitch_at(index: usize, accent: usize) -> Pitch {
    let high = match accent {
        0 => index >= 1,
        1 => index == 0,
        n => index >= 1 && index < n,
    };
    if high { Pitch::High } else { Pitch::Low }
}

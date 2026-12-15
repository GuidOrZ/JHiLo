mod dictionary;
mod accent;
mod entry;

use std::{io, path::Path};

use crate::dictionary::dictionary::Dictionary;
use crate::pitch::Word;

pub fn get_words_from_text_file(path: &Path, field: &str) -> io::Result<Vec<Word>>{
    let dictionary = Dictionary::load_from_file(path)?;
    let results = dictionary.find(field);

    let mut words : Vec<Word> = Vec::new();

    for result in results {
        let headword = result.headword.clone().unwrap_or_default();
        let reading = result.reading.clone().unwrap_or_else(|| headword.clone());

        for accent in &result.accent {
            words.push(Word::new(headword.clone(), reading.clone(), accent.number));
        }
    }

    Ok(words)
}

pub fn get_random_word_from_text_file(path: &Path) -> io::Result<Vec<Word>> {
    let dictionary = Dictionary::load_from_file(path)?;
    let result = dictionary.random_word();

    let mut words : Vec<Word> = Vec::new();

    let headword = result.headword.clone().unwrap_or_default();
    let reading = result.reading.clone().unwrap_or_else(|| headword.clone());

    for accent in &result.accent {
        words.push(Word::new(headword.clone(), reading.clone(), accent.number));
    }

    Ok(words)
}

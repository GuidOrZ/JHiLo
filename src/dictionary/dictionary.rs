use std::{collections::{HashMap}, fs, io::{self}, path::{Path}};
use crate::dictionary::entry::{DictionaryEntry};

#[derive(Default, Debug)]
pub struct Dictionary {
    entries: Vec<DictionaryEntry>,
    by_headword: HashMap<String, Vec<usize>>,
    by_reading: HashMap<String, Vec<usize>>
}

impl Dictionary {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn load_from_file(path: &Path) -> io::Result<Self> {
        let content = fs::read_to_string(path)?;
        let mut dictionary = Self::new();

        for line in content.lines() {
            let entry = DictionaryEntry::new_parse_text(line);
            let index = dictionary.entries.len();

            if let Some(headword) = &entry.headword {
                dictionary.by_headword.entry(headword.clone())
                    .or_default()
                    .push(index);
            }

            if let Some(reading) = &entry.reading {
                dictionary.by_reading.entry(reading.clone())
                    .or_default()
                    .push(index);
            }

            dictionary.entries.push(entry);
        }

        Ok(dictionary)
    }

    pub fn find_by_headword(&self, headword: &str) -> Vec<&DictionaryEntry> {
        self.by_headword
            .get(headword)
            .into_iter()
            .flatten()
            .map(|&index| &self.entries[index])
            .collect()
    }

    pub fn find_by_reading(&self, reading: &str) -> Vec<&DictionaryEntry> {
        self.by_reading
            .get(reading)
            .into_iter()
            .flatten()
            .map(|&index| &self.entries[index])
            .collect()
    }

    pub fn find(&self, query: &str) -> Vec<&DictionaryEntry> {
        let results = self.find_by_headword(query);

        if results.is_empty() {
            self.find_by_reading(query)
        } else {
            results
        }
    }

    pub fn random_word(&self) -> &DictionaryEntry{
        let index = rand::random_range(0..self.entries.len());
        &self.entries[index]
    }
}

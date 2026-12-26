use crate::common::AppResult;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::{borrow::Cow, ops::Range, sync::LazyLock};

#[derive(Default, Serialize, Deserialize)]
pub struct PoemDatabase {
    pub authors: Vec<Author>,
}

#[derive(Serialize, Deserialize)]
pub struct Author {
    pub name: String,
    pub poems: Vec<Poem>,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum Source {
    #[default]
    #[serde(rename = "i")]
    ILibrary = b'i',
}

impl TryFrom<u8> for Source {
    type Error = ();

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            b'i' => Ok(Self::ILibrary),
            _ => Err(()),
        }
    }
}

#[derive(Default, Serialize, Deserialize)]
pub struct Poem {
    pub source: Source,
    pub id: u16,
    pub title: String,
    pub lines: Vec<String>,
    pub stanzas: Vec<Stanza>,
    pub urls: Vec<String>,
}

#[derive(Serialize, Deserialize)]
pub struct Stanza {
    pub lines: Range<usize>,
    pub page: usize,
}

pub const DB: &str = "poem_db.json";

impl Poem {
    pub fn normalize(&mut self) {
        static RE: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"^[0-9\s]+|[\u{00A0}\u{202F}][0-9]+").unwrap());

        for line in &mut self.lines {
            if let Cow::Owned(cleaned) = RE.replace_all(line, "") {
                *line = cleaned;
            }
        }
    }
}

impl PoemDatabase {
    pub fn load(path: &str) -> AppResult<Self> {
        Ok(serde_json::from_slice(&std::fs::read(path)?)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removes_note_numbers_without_removing_lines() {
        let mut poem = Poem {
            lines: vec![
                "10Что ты, о дщерь Эгиоха\u{202f}21, сюда низошла от Олимпа?".into(),
                "11".into(),
                "Арн\u{a0}49, виноградом обильный, Мидею\u{202f}50".into(),
                "В\u{a0}горах".into(),
            ],
            ..Poem::default()
        };
        poem.normalize();
        assert_eq!(
            poem.lines,
            [
                "Что ты, о дщерь Эгиоха, сюда низошла от Олимпа?",
                "",
                "Арн, виноградом обильный, Мидею",
                "В\u{a0}горах",
            ]
        );
    }
}

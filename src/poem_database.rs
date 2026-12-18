use crate::common::AppResult;
use serde::{Deserialize, Serialize};
use std::ops::Range;

#[derive(Default, Serialize, Deserialize)]
pub struct PoemDatabase {
    pub authors: Vec<Author>,
}

#[derive(Serialize, Deserialize)]
pub struct Author {
    pub name: String,
    pub poems: Vec<Poem>,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Poem {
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

impl PoemDatabase {
    pub fn load(path: &str) -> AppResult<Self> {
        Ok(serde_json::from_slice(&std::fs::read(path)?)?)
    }
}

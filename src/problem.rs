use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use poemguessr::{common::AppResult, poem_database::*};
use rand::{RngExt, seq::IndexedRandom};
use serde::Deserialize;
use std::{
    collections::{HashMap, HashSet},
    ops::Range,
};

#[derive(Deserialize)]
pub struct Config {
    authors: HashMap<String, AuthorConfig>,
}

#[derive(Deserialize)]
struct AuthorConfig {
    id: u8,
    weight: u32,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Question {
    source: Source,
    poem_id: u16,
    authors: [u8; 4],
    start: u16,
    len: u8,
}

impl Question {
    pub fn encode(&self) -> String {
        let [p, q] = self.poem_id.to_be_bytes();
        let [a, b, c, d] = self.authors;
        let [s, t] = self.start.to_be_bytes();
        URL_SAFE_NO_PAD.encode([self.source as u8, p, q, a, b, c, d, s, t, self.len])
    }

    fn decode(code: &str) -> Option<Self> {
        if code.len() != 14 {
            return None;
        }
        let mut bytes = [0; 10];
        URL_SAFE_NO_PAD.decode_slice(code, &mut bytes).ok()?;
        let [source, p, q, a, b, c, d, s, t, len] = bytes;
        Some(Self {
            source: Source::try_from(source).ok()?,
            poem_id: u16::from_be_bytes([p, q]),
            authors: [a, b, c, d],
            start: u16::from_be_bytes([s, t]),
            len,
        })
    }
}

pub struct Game {
    db: PoemDatabase,
    authors: HashMap<u8, usize>,
    poems: HashMap<(Source, u16), (usize, usize)>,
    weights: Vec<(u8, u64)>,
}

impl Game {
    pub fn new(db: PoemDatabase, config: Config) -> AppResult<Self> {
        let mut ids = HashSet::new();
        for author in config.authors.values() {
            if !ids.insert(author.id) {
                return Err(format!("Duplicate author ID: {}", author.id).into());
            }
        }
        let mut authors = HashMap::new();
        let mut poems = HashMap::new();
        let mut weights = Vec::new();
        for (i, author) in db.authors.iter().enumerate() {
            for (j, poem) in author.poems.iter().enumerate() {
                let key = (poem.source, poem.id);
                if poems.insert(key, (i, j)).is_some() {
                    return Err(format!("Duplicate poem ID: {key:?}").into());
                }
                if poem.lines.len() > usize::from(u16::MAX) + 1 || poem.stanzas.is_empty() {
                    return Err(format!("Invalid poem length or missing stanzas: {key:?}").into());
                }
            }
            let Some(&AuthorConfig { id, weight }) = config.authors.get(&author.name) else {
                continue;
            };
            if authors.insert(id, i).is_some() {
                return Err(format!("Duplicate author: {}", author.name).into());
            }
            if weight > 0 && !author.poems.is_empty() {
                weights.push((id, u64::from(weight)));
            }
        }
        Ok(Self {
            db,
            authors,
            poems,
            weights,
        })
    }

    pub fn generate(&self) -> Option<Question> {
        let mut rng = rand::rng();
        let mut authors = [0; 4];
        for i in 0..authors.len() {
            let &(id, _) = self
                .weights
                .choose_weighted(&mut rng, |(id, weight)| {
                    if authors[..i].contains(id) {
                        0
                    } else {
                        *weight
                    }
                })
                .ok()?;
            authors[i] = id;
        }
        let author = &self.db.authors[self.authors[&authors[0]]];
        let poem = author.poems.choose(&mut rng)?;
        let lines = excerpt(poem, &mut rng);
        authors.sort_unstable();
        Some(Question {
            source: poem.source,
            poem_id: poem.id,
            authors,
            start: lines.start.try_into().ok()?,
            len: lines.len().try_into().ok()?,
        })
    }

    pub fn resolve(&self, code: &str) -> Option<Problem<'_>> {
        let q = Question::decode(code)?;
        let &(i, j) = self.poems.get(&(q.source, q.poem_id))?;
        let author = &self.db.authors[i];
        let poem = &author.poems[j];
        let start = usize::from(q.start);
        let end = start + usize::from(q.len);
        if !(1..=12).contains(&q.len)
            || end > poem.lines.len()
            || !q.authors.is_sorted_by(|a, b| a < b)
        {
            return None;
        }
        let mut choices = [""; 4];
        for (choice, id) in choices.iter_mut().zip(q.authors) {
            *choice = &self.db.authors[*self.authors.get(&id)?].name;
        }
        let answer = author.name.as_str();
        if !choices.contains(&answer) {
            return None;
        }
        choices.sort_unstable();
        Some(Problem {
            answer,
            choices,
            poem,
            excerpt: start..end,
        })
    }
}

fn excerpt(poem: &Poem, rng: &mut impl rand::Rng) -> Range<usize> {
    let stanzas = &poem.stanzas;
    let i = rng.random_range(0..stanzas.len());
    let mut lines = stanzas[i].lines.clone();
    for s in stanzas[i + 1..].iter().chain(stanzas[..i].iter().rev()) {
        if lines.len() >= 4 {
            break;
        }
        lines.start = lines.start.min(s.lines.start);
        lines.end = lines.end.max(s.lines.end);
    }
    if lines.len() <= 12 {
        return lines;
    }
    let start = rng.random_range(lines.start..=lines.end - 12);
    start..start + 12
}

pub struct Problem<'a> {
    pub answer: &'a str,
    pub choices: [&'a str; 4],
    pub poem: &'a Poem,
    pub excerpt: Range<usize>,
}
#[cfg(test)]
mod tests;

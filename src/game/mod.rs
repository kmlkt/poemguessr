mod excerpt;
mod question;

use poemguessr::{common::AppResult, poem_database::*};
use question::Question;
use rand::seq::IndexedRandom;
use serde::Deserialize;
use std::{
    collections::{HashMap, HashSet},
    ops::Range,
};

const CHOICE_COUNT: usize = 4;

#[derive(Deserialize)]
pub struct Config {
    authors: HashMap<String, AuthorConfig>,
}

#[derive(Deserialize)]
struct AuthorConfig {
    id: u8,
    weight: u32,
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

    fn author(&self, id: u8) -> Option<&Author> {
        let &index = self.authors.get(&id)?;
        Some(&self.db.authors[index])
    }

    fn poem(&self, source: Source, id: u16) -> Option<(&Author, &Poem)> {
        let &(i, j) = self.poems.get(&(source, id))?;
        let author = &self.db.authors[i];
        Some((author, &author.poems[j]))
    }

    fn choose_authors(&self, rng: &mut impl rand::Rng) -> Option<[u8; CHOICE_COUNT]> {
        let mut authors = [0; CHOICE_COUNT];
        for i in 0..authors.len() {
            let &(id, _) = self
                .weights
                .choose_weighted(rng, |(id, weight)| {
                    if authors[..i].contains(id) {
                        0
                    } else {
                        *weight
                    }
                })
                .ok()?;
            authors[i] = id;
        }
        Some(authors)
    }

    pub fn generate(&self) -> Option<Question> {
        let mut rng = rand::rng();
        let mut authors = self.choose_authors(&mut rng)?;
        let author = self.author(authors[0])?;
        let poem = author.poems.choose(&mut rng)?;
        let lines = excerpt::pick(poem, &mut rng);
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
        let (author, poem) = self.poem(q.source, q.poem_id)?;
        let start = usize::from(q.start);
        let len = usize::from(q.len);
        let end = start + len;
        if !(1..=excerpt::MAX_LINES).contains(&len)
            || end > poem.lines.len()
            || !q.authors.is_sorted_by(|a, b| a < b)
        {
            return None;
        }
        let mut choices = [""; CHOICE_COUNT];
        for (choice, id) in choices.iter_mut().zip(q.authors) {
            *choice = &self.author(id)?.name;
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

pub struct Problem<'a> {
    pub answer: &'a str,
    pub choices: [&'a str; CHOICE_COUNT],
    pub poem: &'a Poem,
    pub excerpt: Range<usize>,
}

#[cfg(test)]
mod tests;

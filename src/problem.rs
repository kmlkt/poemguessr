use poemguessr::poem_database::*;
use rand::{RngExt, SeedableRng, seq::IndexedRandom};
use serde::Deserialize;
use std::{collections::HashMap, ops::Range};

#[derive(Deserialize)]
pub struct Config {
    default_weight: u32,
    authors: HashMap<String, u32>,
}

pub struct Game(Vec<(Author, u64)>);

impl Game {
    pub fn new(db: PoemDatabase, config: Config) -> Self {
        let mut authors: Vec<(Author, u64)> = Vec::new();
        for a in db.authors {
            let weight = config
                .authors
                .get(&a.name)
                .copied()
                .unwrap_or(config.default_weight);
            if weight > 0 {
                eprintln!("{}", a.name);
                if a.name == "Гомер" {
                    for line in a.poems[0].lines.clone()[..100].iter() {
                        eprintln!("{}", line);
                    }
                }
                authors.push((a, weight.into()));
            }
        }
        Self(authors)
    }

    pub fn question(&self, seed: u64) -> Problem<'_> {
        let mut rng = rand_chacha::ChaCha8Rng::seed_from_u64(seed);
        let mut choices = [""; 4];
        let mut pick = |i: usize| {
            let (author, _) = self
                .0
                .choose_weighted(&mut rng, |(a, w)| {
                    if choices[..i].contains(&a.name.as_str()) {
                        0
                    } else {
                        *w
                    }
                })
                .unwrap();
            choices[i] = &author.name;
            author
        };
        let author = pick(0);
        for i in 1..4 {
            pick(i);
        }
        let answer = author.name.as_str();
        let poem = author.poems.choose(&mut rng).unwrap();
        choices.sort_unstable();
        Problem {
            answer,
            choices,
            poem,
            excerpt: excerpt(poem, &mut rng),
        }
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

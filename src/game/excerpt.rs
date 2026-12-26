use poemguessr::poem_database::Poem;
use rand::RngExt;
use std::ops::Range;

const MIN_LINES: usize = 4;
pub(super) const MAX_LINES: usize = 12;

pub(super) fn pick(poem: &Poem, rng: &mut impl rand::Rng) -> Range<usize> {
    let stanzas = &poem.stanzas;
    let i = rng.random_range(0..stanzas.len());
    let mut lines = stanzas[i].lines.clone();
    for s in stanzas[i + 1..].iter().chain(stanzas[..i].iter().rev()) {
        if lines.len() >= MIN_LINES {
            break;
        }
        lines.start = lines.start.min(s.lines.start);
        lines.end = lines.end.max(s.lines.end);
    }
    if lines.len() <= MAX_LINES {
        return lines;
    }
    let start = rng.random_range(lines.start..=lines.end - MAX_LINES);
    start..start + MAX_LINES
}

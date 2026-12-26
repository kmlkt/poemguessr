use super::CHOICE_COUNT;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use poemguessr::poem_database::Source;

const QUESTION_BYTES: usize = 10;
const QUESTION_CODE_LEN: usize = base64::encoded_len(QUESTION_BYTES, false).unwrap();

#[derive(Debug, PartialEq, Eq)]
pub struct Question {
    pub(super) source: Source,
    pub(super) poem_id: u16,
    pub(super) authors: [u8; CHOICE_COUNT],
    pub(super) start: u16,
    pub(super) len: u8,
}

impl Question {
    pub fn encode(&self) -> String {
        let [p, q] = self.poem_id.to_be_bytes();
        let [a, b, c, d] = self.authors;
        let [s, t] = self.start.to_be_bytes();
        let bytes: [u8; QUESTION_BYTES] = [self.source as u8, p, q, a, b, c, d, s, t, self.len];
        URL_SAFE_NO_PAD.encode(bytes)
    }

    pub(super) fn decode(code: &str) -> Option<Self> {
        if code.len() != QUESTION_CODE_LEN {
            return None;
        }
        let mut bytes = [0; QUESTION_BYTES];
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn question_wire_format() {
        let question = Question {
            source: Source::ILibrary,
            poem_id: 983,
            authors: [0, 1, 2, 3],
            start: 12,
            len: 4,
        };
        assert_eq!(question.encode(), "aQPXAAECAwAMBA");
        assert_eq!(Question::decode(&question.encode()), Some(question));
    }
}

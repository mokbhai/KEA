//! Splitting text into the pieces a non-streaming voice is asked for one at a
//! time, so the first can play while the rest are made.
//!
//! The same approach as RealtimeTTS and the chunking guidance hosted voice
//! APIs publish: cut at sentence boundaries, keep the first piece short so
//! audio starts quickly, and make later pieces longer so a cloud voice is not
//! called once per sentence and the intonation does not reset every few
//! words. Boundaries come from the Unicode sentence rules (UAX #29) rather
//! than from splitting on full stops.
//!
//! UAX #29 does split after an abbreviation such as "Mr.". The minimum
//! lengths below absorb nearly all of those, since a piece is only cut once
//! it is long enough, and a cut that does land there costs a short pause, not
//! a wrong word.

use unicode_segmentation::UnicodeSegmentation;

/// The first piece is cut as soon as it holds this many characters: about one
/// short sentence, which is what sets how long the user waits for any sound.
const FIRST_CHUNK_MIN_CHARS: usize = 40;

/// Later pieces are made while earlier ones play, so they can be longer.
/// About two or three sentences.
const CHUNK_MIN_CHARS: usize = 200;

/// `text` cut at sentence boundaries into pieces of at least the lengths
/// above (the last piece may be shorter). Whitespace-only text gives none.
pub fn speech_chunks(text: &str) -> Vec<String> {
    let mut chunks = Vec::new();
    let mut current = String::new();
    for sentence in text.split_sentence_bounds() {
        current.push_str(sentence);
        let min = if chunks.is_empty() {
            FIRST_CHUNK_MIN_CHARS
        } else {
            CHUNK_MIN_CHARS
        };
        if current.trim().chars().count() >= min {
            chunks.push(current.trim().to_string());
            current.clear();
        }
    }
    if !current.trim().is_empty() {
        chunks.push(current.trim().to_string());
    }
    chunks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_text_is_one_piece() {
        assert_eq!(speech_chunks("Hello there."), vec!["Hello there."]);
    }

    #[test]
    fn whitespace_gives_no_pieces() {
        assert!(speech_chunks("  \n ").is_empty());
    }

    #[test]
    fn the_first_piece_is_short_and_later_ones_longer() {
        let sentence = "This sentence is roughly fifty characters long ok. ";
        let text = sentence.repeat(12);
        let chunks = speech_chunks(&text);
        assert_eq!(
            chunks[0],
            sentence.trim(),
            "audio starts after one sentence"
        );
        assert!(chunks[1].len() >= CHUNK_MIN_CHARS);
        assert_eq!(chunks.concat().replace(' ', ""), text.replace(' ', ""));
    }

    #[test]
    fn pieces_end_on_sentence_boundaries() {
        let text = "Mr. Smith went to Washington on a Tuesday. He came back. Then he left again.";
        for chunk in speech_chunks(text) {
            assert!(chunk.ends_with('.'), "cut mid-sentence: {chunk:?}");
        }
        // The abbreviation sits inside the first piece, not at its edge.
        assert!(speech_chunks(text)[0].starts_with("Mr. Smith went"));
    }

    #[test]
    fn line_breaks_are_boundaries() {
        let text = format!("{}\nSecond line", "A heading that is long enough to cut");
        assert_eq!(
            speech_chunks(&text).len(),
            1,
            "first piece not yet 40 chars"
        );
        let text = format!(
            "{}\nSecond line",
            "A heading that is certainly long enough to cut here"
        );
        assert_eq!(speech_chunks(&text).len(), 2);
    }
}

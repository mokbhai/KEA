//! The words a voice should say for a piece of copied text.
//!
//! Text copied from a chat answer, a README or a note is usually Markdown, and
//! a synthesizer reads its markup literally: `**Where it goes:**` comes out as
//! "asterisk asterisk where it goes". Parsing is done by `pulldown-cmark`, the
//! CommonMark parser, rather than by patterns over the raw text, because
//! whether a `*` is emphasis or arithmetic is exactly the question a parser
//! answers and a regex gets wrong. What is ours is only the policy below: what
//! of each element is worth saying aloud.
//!
//! Plain text is valid Markdown, so it passes through unchanged apart from
//! the pauses described on [`speakable_text`].

use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};

/// Text with Markdown syntax removed, ready to be spoken.
///
/// - Emphasis, strong, strikethrough, headings, quotes and list bullets keep
///   their words and lose their markers.
/// - Links read as their visible text; the URL is not spoken.
/// - Images are skipped: their alt text is almost always a badge or a file
///   name, which is noise when heard.
/// - Code, inline or in blocks, is read as written. Someone who selected a
///   code block and asked for it to be read wants it read, and an indented
///   paragraph of ordinary prose also parses as a code block.
/// - HTML tags, task-list boxes and footnote markers are dropped.
/// - Table cells are read in order with a comma between them, a row at a time.
///
/// Every block (heading, paragraph, list item, table row) ends on its own
/// line, and one that ends in a letter or digit and is followed by another
/// gets a full stop. Without it a heading runs straight into the next sentence
/// ("Setup Install the app"), because a voice pauses on punctuation, not on
/// line breaks. The last block is left as written: there is nothing after it
/// to pause before.
pub fn speakable_text(input: &str) -> String {
    let options = Options::ENABLE_TABLES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_FOOTNOTES;

    let mut out = String::with_capacity(input.len());
    // Nested images are not a thing, but a counter costs nothing over a bool
    // and cannot be left set by an unbalanced stream.
    let mut in_image = 0usize;
    // Where the most recent block-closing full stop was added, so it can be
    // taken back if nothing follows it.
    let mut added_stop: Option<usize> = None;

    for event in Parser::new_ext(input, options) {
        match event {
            Event::Start(Tag::Image { .. }) => in_image += 1,
            Event::End(TagEnd::Image) => in_image = in_image.saturating_sub(1),
            _ if in_image > 0 => {}

            Event::Text(text) | Event::Code(text) => out.push_str(&text),
            Event::SoftBreak => out.push(' '),
            Event::HardBreak => out.push('\n'),

            Event::End(TagEnd::TableCell) => out.push_str(", "),
            Event::End(
                TagEnd::Paragraph
                | TagEnd::Heading(_)
                | TagEnd::Item
                | TagEnd::BlockQuote(_)
                | TagEnd::CodeBlock
                | TagEnd::TableHead
                | TagEnd::TableRow
                | TagEnd::FootnoteDefinition,
            )
            | Event::Rule => {
                if let Some(at) = end_block(&mut out) {
                    added_stop = Some(at);
                }
            }

            // Markup with no words in it.
            Event::Html(_)
            | Event::InlineHtml(_)
            | Event::TaskListMarker(_)
            | Event::FootnoteReference(_) => {}

            _ => {}
        }
    }

    if let Some(at) = added_stop {
        if out[at + 1..].trim().is_empty() {
            out.truncate(at);
        }
    }
    tidy(&out)
}

/// Close the block just written: drop a trailing cell separator, give it a
/// full stop if it ends in a word, and start a new line. Returns where the
/// full stop went, when one was added.
///
/// Idempotent, because blocks nest (a paragraph inside a list item inside a
/// quote) and each level ends separately.
fn end_block(out: &mut String) -> Option<usize> {
    // Whitespace includes the newline a code block's text ends with, and the
    // one an inner block already wrote; trimming it is what keeps a second
    // close from adding a second full stop.
    let trimmed = out
        .trim_end_matches(|c: char| c.is_whitespace() || c == ',')
        .len();
    out.truncate(trimmed);
    if out.is_empty() {
        return None;
    }
    let mut added = None;
    if out.chars().last().is_some_and(char::is_alphanumeric) {
        added = Some(out.len());
        out.push('.');
    }
    out.push('\n');
    added
}

/// Collapse runs of spaces, trim every line and drop the empty ones.
fn tidy(text: &str) -> String {
    text.lines()
        .map(|line| line.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::speakable_text;

    #[test]
    fn bold_markers_are_not_read() {
        assert_eq!(
            speakable_text("**Where it goes over your head:**"),
            "Where it goes over your head:"
        );
    }

    #[test]
    fn emphasis_and_strikethrough_keep_their_words() {
        assert_eq!(
            speakable_text("This is *really* _quite_ ~~not~~ fine."),
            "This is really quite not fine."
        );
    }

    #[test]
    fn headings_get_a_pause_before_the_next_sentence() {
        assert_eq!(
            speakable_text("## Setup\nInstall the app first."),
            "Setup.\nInstall the app first."
        );
    }

    #[test]
    fn list_items_are_read_one_per_line() {
        assert_eq!(
            speakable_text("- apples\n- pears\n1. one\n2. two"),
            "apples.\npears.\none.\ntwo"
        );
    }

    #[test]
    fn links_read_their_text_and_not_the_url() {
        assert_eq!(
            speakable_text("See [the docs](https://example.com/docs) for more."),
            "See the docs for more."
        );
    }

    #[test]
    fn images_are_skipped() {
        assert_eq!(
            speakable_text("![build passing](https://x/badge.svg) Ready."),
            "Ready."
        );
    }

    #[test]
    fn code_is_read_as_written_without_fences() {
        assert_eq!(
            speakable_text("Run `cargo test` now.\n\n```sh\nmake install\n```"),
            "Run cargo test now.\nmake install"
        );
    }

    #[test]
    fn quotes_and_rules_lose_their_markers() {
        assert_eq!(
            speakable_text("> Quoted line\n\n---\n\nAfter."),
            "Quoted line.\nAfter."
        );
    }

    #[test]
    fn tables_are_read_cell_by_cell_a_row_at_a_time() {
        assert_eq!(
            speakable_text("| Name | Age |\n|---|---|\n| Ann | 30 |"),
            "Name, Age.\nAnn, 30"
        );
    }

    #[test]
    fn html_and_task_boxes_are_dropped() {
        assert_eq!(
            speakable_text("- [x] done <br> item\n- [ ] todo"),
            "done item.\ntodo"
        );
    }

    #[test]
    fn plain_prose_is_left_alone() {
        let prose = "It costs 2 * 3 = 6 dollars, and snake_case_names stay. Done!";
        assert_eq!(speakable_text(prose), prose);
    }

    #[test]
    fn wrapped_lines_of_a_paragraph_join_into_one() {
        assert_eq!(
            speakable_text("A sentence that was\nwrapped by the editor."),
            "A sentence that was wrapped by the editor."
        );
    }

    #[test]
    fn a_single_line_is_not_given_a_full_stop() {
        assert_eq!(
            speakable_text("Error: the disk is full"),
            "Error: the disk is full"
        );
        assert_eq!(speakable_text("# Title"), "Title");
    }

    #[test]
    fn markup_with_no_words_is_empty() {
        assert_eq!(speakable_text("![](a.png)\n\n---"), "");
    }
}

//! Finding the work a template left undone, and saying which section it is in.

use crate::templates::{OUTCOME_SECTION, TODO_MARKER};

/// Finds the byte offset of the first marker left in a comment, or `None` when
/// every section is written.
///
/// Only the inside of an HTML comment is searched. The marker is a comment in
/// every template, and an item is allowed to write *about* it -- a bug report
/// on this check is one -- so a marker in a sentence is prose and not work left
/// undone. Searching the comments is what tells the two apart without asking
/// the writer to escape anything.
///
/// A comment that is never closed is searched to the end of the file, since the
/// rest of such a file is commented out as far as a reader is concerned, and a
/// marker in it is as unfinished as one in a closed comment.
pub fn find_marker(content: &str) -> Option<usize> {
    comments(content).find_map(|comment| {
        content[comment.body..comment.body_end]
            .find(TODO_MARKER)
            .map(|found| comment.body + found)
    })
}

/// What a reader of the file sees: the text with every HTML comment taken
/// out.
///
/// A section is written when it has text a reader of the file would read. The
/// comment under its heading says what to write there, and is deleted in the
/// same edit that writes the text, so a section with only its comment is one
/// nobody has written yet.
pub fn without_comments(content: &str) -> String {
    let mut text = String::with_capacity(content.len());
    let mut rest = 0;
    for comment in comments(content) {
        text.push_str(&content[rest..comment.start]);
        rest = comment.after;
    }
    text.push_str(&content[rest..]);
    text
}

/// One HTML comment: where it starts in the text, where its body ends, and
/// where the text after it resumes.
struct Comment {
    start: usize,
    body: usize,
    body_end: usize,
    after: usize,
}

/// The HTML comments, in the order they appear. One that is never closed runs
/// to the end of the file.
fn comments(content: &str) -> impl Iterator<Item = Comment> + '_ {
    let mut rest = 0;
    std::iter::from_fn(move || {
        let start = rest + content[rest..].find("<!--")?;
        let body = start + 4;
        let (body_end, after) = match content[body..].find("-->") {
            Some(close) => (body + close, body + close + 3),
            None => (content.len(), content.len()),
        };
        rest = after;
        Some(Comment {
            start,
            body,
            body_end,
            after,
        })
    })
}

/// The `## ` heading above `at`, or `None` when there is none above it.
pub fn section_of(content: &str, at: usize) -> Option<&str> {
    content[..at]
        .lines()
        .rev()
        .find(|line| line.starts_with("## "))
}

/// The message for a marker left at `todo`, on `line`: what is wrong, and what
/// `last` adds for the command that found it. The section the marker is in is
/// named when there is one, so the writer is told where to look rather than
/// only that something is left.
pub fn marker_message(file: &str, content: &str, todo: usize, line: usize, last: &str) -> String {
    let message = format!(
        r"`{file}` still has a `{TODO_MARKER}` comment (line {line}), so it is not
finished. Each comment says what its section needs; write that and delete the
comment.{last}"
    );
    match section_of(content, todo) {
        Some(heading) => format!(
            "{message}\n\nThe comment is in `{heading}`, so that section is not written yet."
        ),
        None => message,
    }
}

/// The hint `close` adds to a marker message, about the sections it reports.
pub fn close_hint() -> String {
    format!(
        " If a section has nothing to say, delete its comment along with\n\
         the heading -- every section but `{OUTCOME_SECTION}`, which has to stay\n\
         even when it is empty."
    )
}

/// The hint `check` adds to a marker message, about the section it leaves out.
pub fn check_hint() -> String {
    format!(
        " `{OUTCOME_SECTION}` is not reported here: its comment stays until the\n\
         item is closed, so it is still there while the work is going on. When\n\
         every other section is written, the item can be closed, and the close\n\
         is where that section is written."
    )
}

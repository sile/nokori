//! Finding the work a template left undone, and saying which section it is in.

use crate::templates::{DISCUSSION_SECTION, OUTCOME_SECTION, TODO_MARKER};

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

/// The byte offset of the first `-->` that no `<!--` opens, or `None` when
/// every comment in the file is closed.
///
/// A template comment that is cut in half leaves its closing `-->` behind
/// without the `<!--` that would make it a comment. The check is about the
/// form of the file, like [`find_marker`], so a `-->` inside a code fence or a
/// code span is prose and is not reported: the marker is read the same way.
///
/// A file whose text holds an unmatched `<!--` is not this check's question:
/// a comment that is never closed runs to the end of the file, as in
/// [`find_marker`], and a `-->` after it is part of that comment.
pub fn find_orphan_close(content: &str) -> Option<usize> {
    let mut fence: Option<(char, usize)> = None;
    let mut in_comment = false;
    let mut line_start = 0;

    for line in content.split('\n') {
        let length = line.len();
        if let Some((marker, length)) = fence {
            if closes_fence(line, marker, length) {
                fence = None;
            }
            line_start += length + 1;
            continue;
        }
        if let Some(opened) = opens_fence(line) {
            fence = Some(opened);
            line_start += length + 1;
            continue;
        }

        if let Some(at) = orphan_close_in_line(line, &mut in_comment) {
            return Some(line_start + at);
        }
        line_start += length + 1;
    }
    None
}

/// Finds a `-->` in `line` that no `<!--` opens, tracking comment state from
/// line to line. `in_comment` is the state left at the end of the line.
///
/// Code spans are skipped the way [`links`](crate::links::links) skips them: a
/// `-->` between a pair of backticks is prose. Only the parts of the line that
/// are not inside a comment are searched for an orphan close.
fn orphan_close_in_line(line: &str, in_comment: &mut bool) -> Option<usize> {
    let mut pos = 0;
    while pos < line.len() {
        if *in_comment {
            let end = line[pos..].find("-->")?;
            *in_comment = false;
            pos += end + 3;
            continue;
        }

        // Whichever comes first out of a code span, an opening comment, and a
        // closing one decides what the text from here is.
        let next_span = line[pos..].find('`').map(|at| pos + at);
        let next_open = line[pos..].find("<!--").map(|at| pos + at);
        let next_close = line[pos..].find("-->").map(|at| pos + at);
        let first = [next_span, next_open, next_close]
            .into_iter()
            .flatten()
            .min();
        match first {
            None => return None,
            Some(at) if Some(at) == next_span => {
                pos = code_span(line, at).expect("a backtick opens a code span");
            }
            Some(at) if Some(at) == next_close => return Some(at),
            Some(at) => {
                *in_comment = true;
                pos = at + 4;
            }
        }
    }
    None
}

/// If a code span starts at `pos` in `line`, the offset just past its closing
/// backticks. A run of backticks opens a span that closes at the next run of
/// the same length, and an unpaired run runs to the end of the line.
fn code_span(line: &str, pos: usize) -> Option<usize> {
    if !line[pos..].starts_with('`') {
        return None;
    }
    let run = line[pos..].chars().take_while(|c| *c == '`').count();
    let rest = &line[pos + run..];
    let mut at = 0;
    while at < rest.len() {
        if rest[at..].starts_with('`') {
            let length = rest[at..].chars().take_while(|c| *c == '`').count();
            if length == run {
                return Some(pos + run + at + length);
            }
            at += length;
            continue;
        }
        at += rest[at..].chars().next().map_or(1, char::len_utf8);
    }
    Some(line.len())
}

/// The character and length of the run that opens a code fence, if this line
/// starts one: three or more backticks or tildes, optionally indented.
fn opens_fence(line: &str) -> Option<(char, usize)> {
    let stripped = line.trim_start();
    let marker = stripped.chars().next().filter(|c| *c == '`' || *c == '~')?;
    let length = stripped.chars().take_while(|c| *c == marker).count();
    (length >= 3).then_some((marker, length))
}

/// Says whether this line closes a fence opened by a run of `length` `marker`s:
/// a line of the same character, at least as long, and nothing else.
fn closes_fence(line: &str, marker: char, length: usize) -> bool {
    let stripped = line.trim();
    let run = stripped.chars().take_while(|c| *c == marker).count();
    run >= length && stripped[run..].is_empty()
}

/// The `## ` heading above `at`, or `None` when there is none above it.
pub fn section_of(content: &str, at: usize) -> Option<&str> {
    content[..at]
        .lines()
        .rev()
        .find(|line| line.starts_with("## "))
}

/// The message for a `-->` left outside any comment, on `line`: a template
/// comment was cut in half, or deleted from its `<!--` but not to its end.
pub fn orphan_close_message(file: &str, line: usize) -> String {
    format!(
        r"`{file}` has a `-->` that no `<!--` opens (line {line}), so a template
comment was cut in half or deleted only to its end. A closed item is not edited
again, so delete the leftover before the item is closed."
    )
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

/// The message `check` prints for a marker left at `todo`, on `line`, which is
/// [`marker_message`] except in [`DISCUSSION_SECTION`].
///
/// `## Discussion` is empty on purpose until the first question arrives, and
/// the comment there is not a record of work left undone but the instructions
/// for a section that has nothing to hold yet. The marker is still reported --
/// the writer still has to open the file -- so what changes is why they are
/// told to open it. `close` keeps the usual message: by the close this section
/// has had the whole review to fill, and a comment still there is one that was
/// never deleted.
pub fn check_marker_message(
    file: &str,
    content: &str,
    todo: usize,
    line: usize,
    last: &str,
) -> String {
    if section_of(content, todo) != Some(DISCUSSION_SECTION) {
        return marker_message(file, content, todo, line, last);
    }
    format!(
        r"`{file}` has a `{TODO_MARKER}` comment (line {line}) in
`{DISCUSSION_SECTION}`, which is the review itself: it is empty until the first
question, so delete the comment when the file is opened and add a question when
there is one.{last}"
    )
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

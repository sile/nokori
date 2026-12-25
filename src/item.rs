//! What makes a path an item, and what a link to one is called.

use std::path::Path;

use crate::templates::{ARCHIVE_DIR, CLOSED_DIR, OPEN_DIR};

/// Says whether a path names an item: a file whose name is
/// `YYYYMMDD-<kind>-<slug>.md`, in `backlog/open/`, in `backlog/closed/`, or
/// in the `closed/` of a group of `backlog/archive/`.
pub fn is_item_path(path: &Path) -> bool {
    let parent = path.parent().unwrap_or_else(|| Path::new(""));
    let place =
        parent == Path::new(OPEN_DIR) || parent == Path::new(CLOSED_DIR) || is_group_closed(parent);
    if !place {
        return false;
    }
    let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
        return false;
    };
    let Some(stem) = name.strip_suffix(".md") else {
        return false;
    };
    let digits = stem.chars().take_while(char::is_ascii_digit).count();
    digits == 8 && stem[digits..].starts_with('-')
}

/// Says whether `parent` is the `closed/` of a group: the path ends in
/// `<group>/closed` below `backlog/archive/`, the shape every group has.
///
/// The group is any directory name, since the user names a group by the day
/// it was filed and nokori reads it from the path; what makes it a group is
/// that its `closed/` sits in `archive/`.
pub fn is_group_closed(parent: &Path) -> bool {
    let mut parts = parent.components().rev();
    let Some(closed) = parts.next() else {
        return false;
    };
    let Some(group) = parts.next() else {
        return false;
    };
    let mut rest = parts.rev();
    closed.as_os_str() == "closed"
        && !group.as_os_str().is_empty()
        && rest.by_ref().eq(Path::new(ARCHIVE_DIR).components())
}

/// The label a line prints for an item: its file name without `.md`, which is
/// the text a link to it carries.
pub fn item_label(name: &str) -> String {
    link_name(name)
}

/// What a line of `tree` starts with: the directory the item is in, as `open/`
/// or `closed/`, then the label.
///
/// The directory is the state, and the state is what a reader looks for -- an
/// item can be started when what it links is closed -- so every line says it,
/// including the root's. `backlog/` is dropped: it is the same on every line of
/// every run, and the two words that differ are the whole point of the prefix.
pub fn state_label(path: &Path) -> String {
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("");
    let state = if is_closed(path) { "closed" } else { "open" };
    format!("{state}/{}", item_label(name))
}

/// Says whether an item's path is closed: the item is in `backlog/closed/` or
/// in the `closed/` of a group. The directory is the item's state, the same
/// thing the line's `open/` or `closed/` prefix says; a group is not a third
/// state.
pub fn is_closed(path: &Path) -> bool {
    let Some(parent) = path.parent() else {
        return false;
    };
    parent == Path::new(CLOSED_DIR) || is_group_closed(parent)
}

/// The name a link's target is written as when the link has to go: its text
/// without the path. The text of a link is the item's file name without
/// `.md` (see `nokori explain references`), so the name reads the same as the
/// link did.
pub fn link_name(target: &str) -> String {
    let path = Path::new(target);
    let file = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(target);
    file.strip_suffix(".md").unwrap_or(file).to_owned()
}

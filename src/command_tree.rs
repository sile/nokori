//! What `tree` decides before the walk: that each path it was given is an
//! item, or the message saying which way it is not one.
//!
//! The walk itself is [`tree`](crate::tree)'s, shared with `forest`.

use std::path::PathBuf;

use crate::item::is_item_path;
use crate::links::normalize;
use crate::model::Item;
use crate::templates::{CLOSED_DIR, OPEN_DIR};
use crate::tree::{Direction, Tree, tree_of};

/// The walk `tree` prints for `files`, over `items`, following `direction`.
///
/// A path that is not an item is refused rather than skipped, and the two ways
/// it can fail read apart: a path outside `open/` and `closed/` is not an item
/// at all, and one inside them that no file has is a name that is not there.
/// `tree` walks the links between items, so either one leaves nothing to walk.
pub fn tree(files: &[PathBuf], items: &[Item], direction: Direction) -> Result<Tree, String> {
    let mut roots = Vec::with_capacity(files.len());
    for file in files {
        let path = normalize(file);
        if !is_item_path(&path) {
            return Err(format!(
                r"`{}` is not an item. `tree` walks the links between items, so it starts
from one in `{OPEN_DIR}/` or `{CLOSED_DIR}/`. Run `nokori explain overview` for what an item
is.",
                file.display()
            ));
        }
        let Some(item) = items.iter().find(|item| item.path == path) else {
            return Err(format!(
                r"`{}` is not an item. Nothing under `{OPEN_DIR}/` or `{CLOSED_DIR}/` has that
name. Pass the path of a file in one of them.",
                file.display()
            ));
        };
        roots.push(item);
    }
    Ok(tree_of(&roots, items, direction))
}

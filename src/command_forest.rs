//! The block `forest` prints for one backlog.
//!
//! The walk inside a block is [`tree`](crate::tree)'s, in the direction an
//! item holds its links. What `forest` adds is the heading naming the backlog
//! a walk belongs to, and what a block says when there is nothing to walk.

use std::path::Path;

use crate::model::Item;
use crate::tree::{Direction, Tree, tree_of};

/// The open items of one backlog, under a heading saying which backlog it
/// is, as `forest` prints them.
///
/// `dir` is the backlog's directory as the run was started, written with a
/// trailing `/` so that it reads as a directory. The items are that backlog's
/// own, already read: nothing here opens a directory or crosses into another
/// backlog, so a link that leaves one is dropped by the reader that built the
/// items rather than here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    heading: String,
    tree: Tree,
}

impl Block {
    /// Builds the block for `dir` over `roots`, which are the open items of
    /// that backlog, walked over `items`, the ones it holds.
    pub fn new(dir: &Path, roots: &[&Item], items: &[Item]) -> Self {
        Self::titled(&format!("{}/", dir.display()), roots, items)
    }

    /// The block for the backlog in the directory the run was started in.
    ///
    /// The heading is a directory like any other, so it ends in `/`: `./` is
    /// the place the run is standing in, and it reads as one.
    pub fn at_home(roots: &[&Item], items: &[Item]) -> Self {
        Self::titled("./", roots, items)
    }

    fn titled(dir: &str, roots: &[&Item], items: &[Item]) -> Self {
        let heading = format!("== {dir} ==");
        let tree = tree_of(roots, items, Direction::Holds);
        Self { heading, tree }
    }

    /// The block as the text `forest` prints for it.
    ///
    /// A backlog with nothing open keeps its heading and says so: a backlog
    /// missing from the output would read as a directory that has none.
    pub fn as_str(&self) -> String {
        let body = self.tree.as_str();
        if body.is_empty() {
            format!("{}\n{}\n", self.heading, NO_OPEN_ITEM)
        } else {
            format!("{}\n{body}", self.heading)
        }
    }
}

/// What a block says when its backlog has nothing open.
pub const NO_OPEN_ITEM: &str = "(no open item)";

/// Prints the blocks of several backlogs, in the order given, each separated
/// from the next by a blank line.
///
/// The order is the caller's: this walks each backlog on its own and says
/// nothing about which should come first.
pub fn forest_of(blocks: &[Block]) -> String {
    let mut text = String::new();
    for (index, block) in blocks.iter().enumerate() {
        if index > 0 {
            text.push('\n');
        }
        text.push_str(&block.as_str());
    }
    text
}

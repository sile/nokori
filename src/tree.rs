//! Walking the links between items.
//!
//! The walk is driven by calls from the edge: the items are read there, and
//! [`Tree::of`] is handed the set it read. Nothing here opens a directory.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use crate::item::{is_closed, state_label};
use crate::model::Item;

/// The walk from each root, as the text it prints.
///
/// Each item is printed under the line that reached it, drawn with `cargo
/// tree`'s branches: `├── ` for a line with more to follow at its depth, `└── `
/// for the last one, and `│   ` carrying the depth above where a line below is
/// still there.
///
/// A root is the first line of its walk and is drawn without a branch, as
/// `cargo tree` prints the package it was given. Nothing in the output says
/// which file holds the link that reached a line: the run said the direction
/// once, so every line under a root has it.
///
/// Every line starts with `open/` or `closed/`, which is the directory the
/// item is in. The root's line does too: a run whose first line says which
/// state it started from is one a reader can check against every line below.
///
/// An item is printed once below a given line however many links reach it, and
/// an item the run has already printed is printed with `(*)` and not walked
/// again. That is `cargo tree`'s rule, for `cargo tree`'s reason: the subtree
/// is under the first printing, and the mark says where to read it. The set of
/// items printed is what keeps the walk finite: a cycle is an item the walk has
/// just printed, so it is marked like any other and the walk ends there.
///
/// A closed item is printed and not walked: its links are counted on its line
/// (`(+2 not walked)`) rather than followed. That is true of a root too, and
/// of a link out of a closed item to an open one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tree {
    text: String,
}

impl Tree {
    /// Builds one walk per file in `files`, in the order given, each separated
    /// from the next by a blank line.
    ///
    /// `items` is every item the edge read, keyed by [`Item::path`], and
    /// `files` are the roots the run was asked for. No closed link is walked:
    /// a closed item is printed and its links are counted.
    pub fn of(files: &[&Path], items: &[Item]) -> Result<Self, String> {
        Self::with_closed_hops(files, items, 0)
    }

    /// Builds one walk per file in `files`, walking through `closed_hops`
    /// links out of a closed item before stopping. `0` is [`Tree::of`].
    pub fn with_closed_hops(
        files: &[&Path],
        items: &[Item],
        closed_hops: usize,
    ) -> Result<Self, String> {
        let mut roots = Vec::with_capacity(files.len());
        for file in files {
            let Some(item) = items.iter().find(|item| item.path == *file) else {
                return Err(format!(
                    r"`{}` is not an item. Nothing under `open/` or `closed/` has that name.
Pass the path of a file in one of them.",
                    file.display()
                ));
            };
            roots.push(item);
        }
        Ok(tree_of(&roots, items, closed_hops))
    }

    /// The walk as the text it prints.
    pub fn as_str(&self) -> &str {
        &self.text
    }
}

impl std::fmt::Display for Tree {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.text)
    }
}

/// Prints the walk from each of `roots`, over `items`, following the links
/// each item holds.
///
/// A root is printed without a branch and its tree follows under it. Each root
/// is a walk of its own: the printed set starts empty at every root, so an item
/// reached under the first is not `(*)` under the second. The roots are the
/// questions the run was asked, and a mark on one says it was shown under
/// another, which is a fact about that other root rather than about this one.
///
/// A closed item is not walked: its links are not followed, whether it was
/// reached by a link or given as a root. The number of links the walk would
/// have followed is printed on its line, so that a closed line says more than
/// that the item is there. `closed_hops` is how many hops of closed items the
/// walk goes through before it stops; 0 stops at the first closed item.
pub fn tree_of(roots: &[&Item], items: &[Item], closed_hops: usize) -> Tree {
    let mut text = String::new();
    for (index, root) in roots.iter().enumerate() {
        if index > 0 {
            text.push('\n');
        }
        let mut printed = HashSet::from([root.path.clone()]);
        let root_closed = is_closed(&root.path);
        let children: Vec<&Item> = neighbours(root, items)
            .into_iter()
            .filter(|n| !printed.contains(&n.path))
            .collect();
        let unwalked = if !root_closed {
            0
        } else if closed_hops > 0 {
            children.iter().filter(|n| !is_closed(&n.path)).count()
        } else {
            children.len()
        };
        let suffix = if unwalked > 0 {
            not_walked(unwalked)
        } else {
            String::new()
        };
        text.push_str(&format!("{}{suffix}\n", state_label(&root.path)));

        if root_closed {
            if closed_hops > 0 {
                walk_closed_children(
                    root,
                    items,
                    &mut String::new(),
                    &mut printed,
                    &mut text,
                    closed_hops - 1,
                );
            }
        } else {
            walk_children(
                root,
                items,
                &mut String::new(),
                &mut printed,
                &mut text,
                closed_hops,
            );
        }
    }
    Tree { text }
}

/// The text a closed line ends with when the walk left links under it: the
/// count of links not walked.
fn not_walked(count: usize) -> String {
    format!(" (+{count} not walked)")
}

/// Prints the items one hop from `item`, and then theirs.
///
/// `prefix` is the branch drawing owed to the ancestors of `item`: `│   ` for
/// each level whose siblings still follow. `printed` is every item the walk has
/// shown, which is what tells a line to mark rather than walk.
///
/// `closed_hops` is how many hops of closed items the walk has left to go
/// through. When it is 0 a closed item is printed and not walked, and its
/// links are counted on its own line. A closed item never walks to an open
/// one, and that link is counted the same way.
fn walk_children(
    item: &Item,
    items: &[Item],
    prefix: &mut String,
    printed: &mut HashSet<PathBuf>,
    out: &mut String,
    closed_hops: usize,
) {
    let found = neighbours(item, items);
    let count = found.len();
    for (index, next) in found.into_iter().enumerate() {
        let last = index + 1 == count;
        let branch = if last { "└── " } else { "├── " };
        let below = if last { "    " } else { "│   " };

        if !printed.insert(next.path.clone()) {
            // Shown already, under an earlier line. The entry is printed so
            // that the reader following this path finds where it goes, and its
            // subtree is not, since it is under the first printing. A cycle is
            // this same case -- the item is on the path because the walk has
            // just printed it -- so there is no second rule to ask.
            out.push_str(&format!(
                "{prefix}{branch}{} (*)\n",
                state_label(&next.path)
            ));
            continue;
        }

        let next_closed = is_closed(&next.path);
        // The links of a closed item the walk leaves: all of them when no
        // closed hop is left, and its links to open items always. They are
        // counted on the line of the closed item.
        let children: Vec<&Item> = neighbours(next, items)
            .into_iter()
            .filter(|n| !printed.contains(&n.path))
            .collect();
        let unwalked = if !next_closed {
            0
        } else if closed_hops > 0 {
            children.iter().filter(|n| !is_closed(&n.path)).count()
        } else {
            children.len()
        };

        let suffix = if unwalked > 0 {
            not_walked(unwalked)
        } else {
            String::new()
        };
        out.push_str(&format!(
            "{prefix}{branch}{}{suffix}\n",
            state_label(&next.path)
        ));

        let depth = prefix.len();
        prefix.push_str(below);
        if next_closed {
            if closed_hops > 0 {
                walk_closed_children(next, items, prefix, printed, out, closed_hops - 1);
            }
        } else {
            walk_children(next, items, prefix, printed, out, closed_hops);
        }
        prefix.truncate(depth);
    }
}

/// Prints the links a closed item holds to other closed items.
///
/// A closed item does not walk to an open one, so only the closed links are
/// printed; a link to an open item is counted on the closed line, not shown.
fn walk_closed_children(
    item: &Item,
    items: &[Item],
    prefix: &mut String,
    printed: &mut HashSet<PathBuf>,
    out: &mut String,
    closed_hops: usize,
) {
    let found = neighbours(item, items)
        .into_iter()
        .filter(|next| is_closed(&next.path))
        .collect::<Vec<_>>();
    let count = found.len();
    for (index, next) in found.into_iter().enumerate() {
        let last = index + 1 == count;
        let branch = if last { "└── " } else { "├── " };
        let below = if last { "    " } else { "│   " };

        if !printed.insert(next.path.clone()) {
            out.push_str(&format!(
                "{prefix}{branch}{} (*)\n",
                state_label(&next.path)
            ));
            continue;
        }

        let children: Vec<&Item> = neighbours(next, items)
            .into_iter()
            .filter(|n| !printed.contains(&n.path))
            .collect();
        let unwalked = if closed_hops > 0 {
            children.iter().filter(|n| !is_closed(&n.path)).count()
        } else {
            children.len()
        };

        let suffix = if unwalked > 0 {
            not_walked(unwalked)
        } else {
            String::new()
        };
        out.push_str(&format!(
            "{prefix}{branch}{}{suffix}\n",
            state_label(&next.path)
        ));

        let depth = prefix.len();
        prefix.push_str(below);
        if closed_hops > 0 {
            walk_closed_children(next, items, prefix, printed, out, closed_hops - 1);
        }
        prefix.truncate(depth);
    }
}

/// The items one hop from `item`, in the order the links are in its file,
/// since that is the order the writer wrote them in.
///
/// An item more than one link reaches is returned once, at the place of the
/// first link: a line under a name is that item as its neighbour, and it is
/// one neighbour however many times the file names it.
///
/// A link is followed only where it reaches an item the edge read: a link to a
/// source file, a URL, or a heading is prose around the walk rather than part
/// of it. A self-link reaches the item itself, which the walk has printed, so
/// it is printed and stopped at like any other cycle.
fn neighbours<'a>(item: &'a Item, items: &'a [Item]) -> Vec<&'a Item> {
    let mut found: Vec<&Item> = Vec::new();
    let mut seen: HashSet<&Path> = HashSet::new();
    for target in &item.links {
        if let Some(candidate) = items.iter().find(|candidate| &candidate.path == target)
            && seen.insert(candidate.path.as_path())
        {
            found.push(candidate);
        }
    }
    found
}

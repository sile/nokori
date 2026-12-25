# RFC: a closed backlog is filed under a directory of its own

## Summary

When `backlog/closed/` has grown too big to read, the user files it away as
a directory of its own, and the closed items of the next batch go into a
fresh one. A group is a directory that holds a `closed/` and nothing else,
and the groups are kept under one `backlog/archive/` directory:

```
backlog/
├── open/
├── closed/
└── archive/
    ├── 20261225/closed/
    └── 20270101/closed/
```

The group is named by the day it is filed, `YYYYMMDD`, as an item's name is.
What changes is that a closed item need not be in `backlog/closed/` to be an
item, and every command that reads a closed item looks in each group as
well.

Nothing already in place moves, `open/` and `closed/` stay where they are,
and `create`, `close` and the rest of the flow are what they are today. The
change is for a backlog that has outgrown one directory, and there is no
size at which it is made for the user: the tool does not count items, and
the command that files a group away is run by the user.

## Motivation

One directory grows without limit, and the rest of the flow is worth
keeping. `backlog/open/` holds the items being worked on, so it stays small;
`backlog/closed/` holds every item the project has ever settled and only
grows. At a thousand items and under, the listing is a listing and a file is
found by its name. Long enough, it is a directory nobody reads a line at a
time, and no command in the flow is broken by that -- `nokori check`,
`nokori close` and the tree are all read by name. It is the person who lists
the directory by hand who is reading a thousand lines to find one file.

What is wanted is a way to put the items that are done with somewhere, once,
and let the closed side start over, without learning a new flow. The items
are already sorted into the ones still being worked on and the ones settled,
and what is missing is the third: the ones settled so long ago that no link
reaches them any more and nobody looks for them by name.

A directory under `closed/` does not do that. An item is read from where it
is, not from inside `closed/`, and the rules that say where a link points
are written against `open/` and `closed/` as the two places an item can be.
Putting a directory inside `closed/` makes `closed/` two kinds of place at
once -- one level of item and, elsewhere in the same directory, a level of
directories -- and every rule that reads a path would have to say which of
the two it is looking at. A group that sits beside `closed/` leaves the two
states as they are and adds a place a state can be in.

The paths of the items already closed are the thing this has to leave alone.
A closed item is not edited, and a link from one closed item to another is a
bare file name, so a move breaks every link its neighbours hold, in files
nobody may repair. Whatever the change is, the old `closed/` stays where it is.

## Design

**A group is `backlog/archive/<YYYYMMDD>/closed/`.** A closed item is then at
one of two places: `backlog/closed/<name>.md`, as it is today, or
`backlog/archive/<group>/closed/<name>.md`. `archive/` is the one directory
beside `open/` and `closed/` that holds the groups. A group holds no `open/`
-- the open side does not grow, and an open item is found from the one
`backlog/open/`. A group holds no `README.md` of its own.

**`is_item_path` accepts both places.** In `src/item.rs`, a path is an item
when it is `backlog/open/<name>.md`, `backlog/closed/<name>.md`, or a path to
`<name>.md` inside a `closed/` that is inside a group of `archive/`. The name
rule is the one it is today: `YYYYMMDD-<kind>-<slug>.md`.

**A group is named for the day it is filed, and `nokori` reads it from the
path.** There is no setting and no list of groups: a directory with a
`closed/` in it under `archive/` is a group. The name is `YYYYMMDD`, the day
of the run that filed it, so the user does not pick a name and the groups
sort by day. Filing twice on one day is refused -- a group named for the day
already there is not merged into, since two archives on one day is more than
the purpose asks. Naming a group by hand is not in this change.

**`nokori archive` files the group away; nothing is moved for the user.**
The old `closed/` is moved into a group by `nokori archive`, not by hand: a
hand-written `mv` is easy to get wrong. It takes no argument: the group is
named from the day of the run, and `closed/` moves into
`backlog/archive/<YYYYMMDD>/closed/`, leaving `open/` where it is. The command
is run when the user decides the directory has grown; nothing calls it for
them.

**No link check is made by the move.** Moving `closed/` into a group breaks
the links that open items hold to the moved closed ones (`../closed/<name>.md`
from `backlog/open/`), but that is the same break the `close` move makes, and
`close` checks its move only because a closed item is not edited: a link
broken there could never be repaired. Here the broken side is the open item,
which is still edited -- the break has a later moment to be repaired, as
`nokori check` reports it. So the move is not a place for a link check: a
link between two closed items is a bare name and resolves the same in the
group; a link from a closed item to an open one does not exist, since `close`
refused that direction; and what is left is the open side's to repair.

**A closed item lives in one group and closes into it.** `create` and
`close` go to `backlog/open/` and `backlog/closed/` as they do today. An
item closed into `backlog/closed/` after the old ones were moved into a group
stays in `backlog/closed/`, which is then a group of the same kind as any
other -- the directory the next batch grows in. There is no `--group` flag
on `close`: closing is the same move, and where the file lands is where the
user put `closed/`.

**Links keep the shape they have.** A link is still a path from the directory
the item is in. A link between two items in the same group is a bare name, as
it was between two items in `backlog/closed/`. A link from an item in a
group to an item in `backlog/open/` is `../../../open/<name>.md`; a link from
an open item to an older item is written against the path the target has,
which is what the rules already say -- the path the writer wrote is resolved,
not looked up by name. The rules in `nokori explain references` do not
change: what they talk about is a relative path from the item that holds the
link.

**`check` reads every group.** A link whose target is an item in another
group is resolved through the path the writer wrote; a target that is in a
group and not on that path is not resolved, as any wrong path is not. The
refusals `close` makes are unchanged, and the check of an open item's link
to a moved closed one is the ordinary one, reported by `check`.

**What the commands read.** `read_items` reads every item under
`backlog/open/`, `backlog/closed/` and each `backlog/archive/<group>/closed/`,
and every command works from that list: `tree`, `forest` and `check` resolve
a link as a path against the items read, and `close` and `tree` given a file
find the item by its path in the same list. A name is in one place, so the
reads are the ones they are today, done in more directories.

**The link rules do not change.** A link is still resolved as a path from
the directory the item is in, and an item in a group resolves the same way;
once `read_items` has read the groups, the existing rule covers a target in a
group and nothing in `check` has to be told about groups. `nokori explain
references` takes the change lightly -- a short mention that an item can be
in a group, not a new section, since this is not something the ordinary flow
uses often.

**`tree` does not print the group.** A line says `closed/<name>` as it does
today; the group is the directory the item is filed in, not part of what the
line says. The line's `open/` or `closed/` is the item's state, and a group
is not a third state. The reader who wants the file finds it by the name in
the line, and the day in the name says roughly which group it is in anyway --
the group is named from the day of the run that filed it.

## Alternatives

**A directory per year under `closed/`** -- `backlog/closed/2026/<name>.md`.
This is the obvious first answer. It loses on the shape: `closed/` would be
two things at once, the directory of the open year's items and the parent of
the other years' directories, and every rule that reads a path would need to
know which it is looking at. A closed item moved into a year is also an item
whose path changed, which is the cost this change exists to avoid paying for
the items already closed.

**A group that holds `open/` as well as `closed/`.** A whole backlog copied
as it ages, so that each group is a complete record of its time. It loses
because `open/` is the one directory that does not grow: an item that is
still open is still being worked on, and a second `open/` is a second place
to look for the same work. A group is for what is finished with.

**Leave `closed/` flat and filter it in the listing.** A flag on a command
to show only last year's items, or a command that lists only the items
something links to. It loses because the directory is also one a person
lists by hand, and a command that filters it does not make that list shorter.

**A single archive directory and move one item into it at a time.** The
item is picked when it is settled, and a flag on `close` names the group.
It loses because it changes the flow -- every close becomes a choice -- and
because the old items are what makes the directory too long, not the new
ones. The group is a place a batch is put, not a flag on each close.

**Delete the items nobody reads.** The shortest listing. It loses because a
closed item is the record of what was decided and why, and the items that no
link reaches any more are the ones a reader opens years later asking why
something is the way it is.

## Outcome

Accepted as designed, and built as PR #20 (merged in `e6dbd26`):
`backlog/archive/<YYYYMMDD>/closed/` holds a group, `nokori archive` files
`backlog/closed/` into one, and every command reads the groups as well.

Two things were settled while it was built. `nokori archive` leaves a fresh
`backlog/closed/` behind, README and all, so that the backlog stays one the
layout check accepts after the move, and the archive directory gets a README
of its own the first time a group is filed -- not at `init`, since a
backlog that never archives would have a directory for nothing. A group
holds no README.

A note was left open by the change: the READMEs say "this repository" for
the backlog, while `overview` says a backlog may be one repository of its
own; the wording is weighed separately.


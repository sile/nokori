# RFC: a closed backlog is filed under a directory of its own

## Summary

When `backlog/closed/` has grown too big to read, the user files it away as
a directory of its own, and the closed items of the next batch go into a
fresh one. A group is a directory that holds a `closed/` and nothing else:

```
backlog/
├── open/
├── closed/
├── 2026/closed/
└── 2027/closed/
```

or, when the groups are kept under one directory,

```
backlog/
├── open/
├── closed/
└── archive/
    ├── 2026/closed/
    └── 2027/closed/
```

Both arrangements are the design; which one, and the names of the groups, are
the user's. What changes is that a closed item need not be in
`backlog/closed/` to be an item, and every command that reads a closed item
looks in each group as well.

Nothing already in place moves, no directory is added beside `open/` and
`closed/`, and `create`, `close` and the rest of the flow are what they are
today. The change is for a backlog that has outgrown one directory, and
there is no size at which it is made for the user: the tool does not count
items and does not pick a group.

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

**A group is a directory whose only child is `closed/`.** A closed item is
then at one of two depths: `backlog/closed/<name>.md`, as it is today, or
`backlog/<group>/closed/<name>.md` for a group directly under `backlog/`, or
`backlog/<dir>/<group>/closed/<name>.md` when the groups are kept under one
directory. A group holds no `open/` -- the open side does not grow, and an
open item is found from the one `backlog/open/`. A group holds no `README.md`
of its own, for the same reason the years in the earlier proposal had none.

**`is_item_path` accepts both depths.** In `src/item.rs`, a path is an item
when it is `backlog/open/<name>.md`, `backlog/closed/<name>.md`, or a path to
`<name>.md` inside a `closed/` that is inside a group of either shape. The
name rule is the one it is today: `YYYYMMDD-<kind>-<slug>.md`.

**A group is named by the user, and `nokori` reads it from the path.** There
is no setting, no list of groups and no year: a directory with a `closed/` in
it is a group, and what it is called says what the user wants it to say. A
year, a quarter or a word like `archive` is a name, not a rule.

**A command files the group away; nothing is moved for the user.** The old
`closed/` is moved into a group by a command of the tool, not by hand: a
hand-written `mv` is easy to get wrong. The command takes the name of the
group and moves `closed/` into it as its `closed/`, leaving `open/` where it
is. The command's name is open; `nokori archive` is the first form
considered. The command is run when the user decides the directory has grown;
nothing calls it for them, and a run that names a group that is already
there is refused rather than merged into.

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
group to an item in `backlog/open/` is `../../open/<name>.md`; a link from an
open item to an older item is written against the path the target has, which
is what the rules already say -- the path the writer wrote is resolved, not
looked up by name. The rules in `nokori explain references` do not change:
what they talk about is a relative path from the item that holds the link.

**`check` reads every group.** A link whose target is an item in another
group is resolved through the path the writer wrote; a target that is in a
group and not on that path is not resolved, as any wrong path is not. The
refusals `close` makes are unchanged, and the check of an open item's link
to a moved closed one is the ordinary one, reported by `check`.

**What the commands read.** `tree`, `forest`, `check` and `close` look for a
closed item by its name in `backlog/closed/` and in every group found as
above. A name is in one place, so the lookup is the one it is today, done in
more than one directory.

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

## Open questions

- **Where the groups go: beside `closed/` or in one directory under it?**
  `backlog/<group>/closed/` keeps the group at the same level as the two
  states, one directory down from `backlog/`; `backlog/archive/<group>/closed/`
  keeps `backlog/` to `open/`, `closed/` and one `archive/`, at the cost of a
  level and of the tool naming the idea of an archive. Either can be read,
  and the shape to prefer is the one a listing of `backlog/` can be read in.
- **Is a command needed to file a group away?** Yes: moving `closed/` into a
  group by hand is a `mv` that is easy to get wrong. The command exists; its
  name is the question -- `archive` is a first form, and the name is to say
  the move (the closed items are filed under a group) rather than a concept
  the tool does not otherwise have. The move makes no link check (see
  Design): a break it makes is in an open item, which `check` reports and
  the writer repairs later.
- **Do the references and the check have to change with it?** The commands
  that look for a closed item by name (`tree`, `forest`, `check`, `close`)
  read every group, and `nokori explain references` takes the change lightly
  -- a short mention that an item can be in a group, not a new section, since
  a link from an item in a group is a relative path written by the writer,
  the same as any link, and this is not a thing the ordinary flow uses often.
  Whether the existing rule -- a path from the directory of the item --
  already covers a target in a group once the lookup knows the groups is to
  be checked when the change is made.
- **Does `tree` print the group?** Today a line says `closed/<name>`. With a
  group it could say the group before `closed/`, or keep saying `closed/`
  and leave the group out, since the group is not part of what the line
  says. To be decided once a tree over items in more than one group has been
  read.

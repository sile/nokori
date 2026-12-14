# RFC: a forest of backlogs, under one command

## Summary

A new command, `nokori forest`, prints the open items of every backlog under
the current directory as one forest, a heading per backlog saying which one
its block is:

```shell
nokori forest
```

It is not `tree` with a different argument. `tree` keeps its one meaning --
the items reachable from the items it is given -- and the new name says what
the new run does. What the two share is the walk: the same branches, the same
`(*)`, and links followed across a backlog boundary rather than dropped.

## Motivation

`nokori tree` reads the backlog it is run in, and nothing else. A directory
that holds five projects, each with its own `backlog/`, is read with five runs
in five directories, and the reader puts the five outputs together in their
head. The question such a reader asks -- what is open across these projects,
and what does each one depend on -- is the question the tool already knows how
to answer for one project and has no way to ask for several.

It also costs a relation. An item in one project that waits on an item in
another is written as a link between them, but the numbers say the two
backlogs are separate: the reader who needs both, and the writer of the link,
are each reading one of them at a time. The link is followed by `close`, since
the check resolves it like any other, and yet no `tree` run prints it, because
no run has both files. A relation that is written but never shown is one the
reader cannot use.

A workspace makes the case plain. `cargo tree` answers for a workspace in one
run and for one package in one run, and a workspace of backlogs asks for the
same two shapes.

## Design

**The command.** `forest` takes nothing and reads beneath `.`, which is where
a directory holding several projects is read from. The walk it does is the
one `tree` does, so a directory argument is a thing to add when a run needs
it, rather than a thing to leave out once the first version is written.

**What counts as a backlog.** A directory that has `backlog/README.md`,
`backlog/open/`, and `backlog/closed/` -- the three things `nokori init`
writes, and the three `feedback` is to ask of its `--path` (it asks two
today, and this change gives it the third). All three, because a backlog is
the whole of the directory rather than the open half of it, and because the
test then matches the one `feedback` makes: a run that accepts a directory
and one that writes into it have to agree on what a backlog is. There is no partly-made backlog to allow for, since `closed/` is
there from the `init` onwards and nothing removes it.

A directory with no backlog of its own is looked in one level down, and no
further: the arrangement worth naming is a directory holding its projects,
and a full walk of a source tree would find the `backlog/` inside test
fixtures and inside vendored code. A directory that has a backlog is not
searched further, since its subdirectories belong to it.

A directory with no backlog under it is not an error: it prints nothing, as a
workspace with no members would.

**The output.** One block per backlog, in path order:

```
== crates/parser ==
open/20261101-bug-panic-on-empty-input
└── closed/20261101-rfc-recover-from-empty-input

== crates/checker ==
open/20261102-plan-land-the-recovery
└── open/20261103-bug-panic-on-empty-input (in crates/parser)
    └── closed/20261101-rfc-recover-from-empty-input (in crates/parser)

== crates/writer ==
(no open item)
```

The heading is the directory of the backlog, relative to where the run was
started, so the block can be found by the person who read it. A backlog with
nothing open keeps its heading and says so, because a project missing from a
list is read as a project that has no backlog.

The items of each block are the open items of that backlog, the same ones
`tree` with no argument walks, in the same order, and their trees follow as
they do today: `open/` or `closed/` first, the branches drawn by `tree_of`,
and `(*)` for an item the block has already printed.

The shape is the first one to be tried rather than the one the RFC is about.
It is a form to change once a run has been read: the heading, the `(in <dir>)`
after a crossed line, and `(no open item)` are each a choice, and none of them
is what makes `forest` a different command from `tree`.

**Crossing a backlog.** A line whose item is in another backlog of the same
run says so after the name: `(in <dir>)`. A line in the block's own backlog
says nothing extra, since that is the case the reader is in. A link is
followed when the file it reaches is an item of any backlog in the run; a link
into a backlog outside the run is prose, as a link to a source file already
is.

The walk itself does not change. The items are read first, the links are
resolved from the repository root of each file, and `tree_of` is handed the
whole set as it is handed one backlog's items today. One function is added to
`src/command_tree.rs` -- the block, and the `(in <dir>)` after a line whose
item belongs elsewhere -- and `tree_of` keeps its signature and its output.

**What is not shared.** `forest` has no `[ITEM]...`, since its roots are the
open items of every backlog it found and not ones named. It prints no line
about having chosen them, the way `tree` with no argument does: with a heading
over every block, the run has already said where the roots came from.

**No direction flag.** The roots are open items, so the walk follows the links
they hold -- the same half `tree` with no argument follows. The other half is
what points at an item, and the question it answers is *what came from this*,
which is a question about a settled item: an open item is cited by nothing
that is closed, so the roots would each be printed with nothing under them.

## The help text

```
Print the open items of every backlog under the current directory

Walks each `backlog/` found one level down, with the same branches and the
same mark as `tree`.
```

`nokori explain references` gains a short section after its `tree` part,
saying the same in prose and giving the example above. `explain flow` is not
touched: this is a way to read the records, not a step in making them.

## Alternatives

**A directory argument on `tree`.** `tree` already takes items, and a
directory could be a third thing it is given. It loses on the name, not on
the walk. `tree` is the items reachable from what it is handed, and a run
whose roots are a set the command chose from the file system is a different
answer to a different question. Put in one command, the two would also
collide on the direction flag: `tree --invert <item>` is the items that point
at one item, and there is no such half for a forest of open roots, so the flag
would mean one thing for an item and nothing for a directory. `forest` having
no flag at all keeps the one flag to the one command it makes sense in.

**An optional directory argument from the start.** `nokori forest <dir>`
reads beneath a directory other than `.`, which a workspace of workspaces would
want. It loses for now because no run needs it yet, and a walk that is the
same as `tree`'s costs nothing to hand a directory to later. What would be a
mistake is the other order: an argument written before a run has asked for it
is one to keep afterwards.

**`nokori forest` without the heading, one tree under the other.** It is the
smaller output. It loses because a block that does not say which backlog it
is cannot be pasted into a message or read after scrolling: the reader works
out where the boundary is from the paths, and two projects with the same file
name cannot be told apart.

**No `(in <dir>)`, and the full path of every item instead.** It would make a
crossed line unambiguous with no new notation. It loses because every line of
a block would carry its directory, including the ones that stay at home, and
the heading has already said where the block is. The exception is the
crossed line, which is the one that needs it.

**Walk every directory under the current one, to any depth.** It finds
backlogs the shallow search misses. It loses because what it finds in a source
tree is the `backlog/` inside test fixtures and inside vendored code: the run
would report items nobody is working on, and the fix would be an ignore list,
which is a second thing to configure and get wrong. One level is the depth of
the arrangement, and a deeper tree can be read by running the command in the
directory that holds it.

**A backlog is a directory with `backlog/README.md` and `backlog/open/`, as
`feedback` asked before this RFC.** It is the same test, one directory short.
It loses
because a directory without `backlog/closed/` is one `init` never finished, and
because the two commands that read and write a backlog should agree on what
one is -- a difference that would be invisible until a half-made backlog was
met. The change keeps the two in step: `feedback` gains the same third check
as this command, so the two tests are one rule written twice.

**A JSON output, for another tool to draw.** It would serve a reader who
wants to filter or combine the backlogs. It loses because nothing in the flow
reads a backlog with a tool: every command prints prose for a person, and the
one that prints a tree prints the shape of the relations rather than the data
behind them. Adding the format would be a promise about a stable schema, in a
tool whose rules are about prose.

## Open questions

**Does the order of the blocks need a rule?** The design sorts them by path,
which is the order the directories are found in. A reader who cares about one
project more than another would want it first. The expected answer is that
the order is not worth a flag -- `tree` prints items in the order they are
read, and a reader who wants one project runs `tree` in that project -- and
that the first run decides whether it is wrong.

**Should a run with a `backlog/` under the current directory but no member
backlogs print that one?** As designed it does, since `.` itself is allowed to
hold a backlog. The expected answer is that it is right: it makes `nokori
forest` in a single project the same as `nokori tree` with a heading, which is
the cheapest way for a reader to see what the two commands differ by.

**Is the shape of the output the one to keep?** The heading, the `(in <dir>)`,
and the line for a backlog with nothing open are all first attempts. The
expected answer is that the first run says which of them reads badly, and that
changing them is an edit to one function rather than to the command.

## Outcome

<!-- NOKORI_TODO: the one section written later, when `nokori close` moves
this file. It stays empty while the RFC is open, this comment and all, and
the comment is deleted in the same edit that writes the section -- which is
the close, since `close` refuses a file whose outcome is still empty.

The sections above are written before the item moves: by the time `nokori
close` moves this file, they are written and their comments are gone.

Those sections may be rewritten as long as the item is open, as often as the
understanding changes. What they may not become is a description of work
already done.

Say whether the RFC was accepted or rejected, and why. When it is accepted,
name the change that implements it, or the item that does, if the work happens
somewhere else.

To refer to another item, link it:
[20261114-bug-empty-input](../closed/20261114-bug-empty-input.md). Link only an item
that is already closed: never link one that is still open, not even as
background. The rule is about this section and not the file: a closed item
may not cite an open one, while an open item may cite either, so a section
above this one may link an open item. Run `nokori explain references` for the
paths and the rule.

An accepted RFC can still be overturned later. Say so in the later item and
cite this one; do not edit this file afterwards to follow it.

Once this section is written, treat the file as closed: do not
edit any part of it again, and append nothing later. If something turns up
later, leave the file as it is and open a new item that cites this one and
acts on it.

Delete this comment in the same edit that writes the section, and commit both
together with the move. -->

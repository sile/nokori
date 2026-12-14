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
the new run does. What the two share is the walk: the same branches and the
same `(*)`, over the items of one backlog. A link leaving its backlog is
prose in both, as a link to a source file is.

## Motivation

`nokori tree` reads the backlog it is run in, and nothing else. A directory
that holds five projects, each with its own `backlog/`, is read with five runs
in five directories, and the reader puts the five outputs together in their
head. The question such a reader asks -- what is open in each of these
projects -- is one the tool already answers for one project and has no way to
ask for several.

The relations it follows are the ones inside a backlog, as they are for
`tree`. Two backlogs in one directory are two separate records: in practice
they are two repositories, which is why `close` does not check a link from one
into the other -- the file it reaches is not an item of the backlog being
closed. What `forest` gives is one reading of each backlog, side by side, so
that the five are put together without five runs in five directories.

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
and one that writes into it have to agree on what a backlog is. There is no
partly-made backlog to allow for, since `closed/` is there from the `init`
onwards and nothing removes it.

`forest` takes no directory: `.` is either a backlog or the directory that
holds them. A `.` that has no backlog of its own is looked in one level down,
and no further: the arrangement worth naming is a directory holding its
projects, and a full walk of a source tree would find the `backlog/` inside
test fixtures and inside vendored code. A directory that has a backlog is not
searched further, since its subdirectories belong to it. A `.` that has none
of its own and finds none below it is not an error either: it prints nothing,
as a command that was given no work to do would.

**What is printed.** A block is printed for a backlog and for nothing else.
A directory without one is only a place the search went through -- it is not
a block of its own, and it is not listed as one. A directory of source files
that is not a backlog is therefore absent from the output, which is the
intent: the run reports the records it found, not the directories it looked
in.

**The output.** One block per backlog, in path order:

```
== foo/ ==
open/20261101-bug-panic-on-empty-input
└── closed/20261101-rfc-recover-from-empty-input

== bar/ ==
open/20261102-plan-land-the-recovery
└── open/20261103-bug-panic-on-empty-input

== baz/ ==
(no open item)
```

The heading is the directory of the backlog, relative to where the run was
started, and it ends in `/` so that it reads as a directory; the block is
then found by the person who read it. A backlog with nothing open keeps its
heading and says so, because a project missing from a list is read as a
project that has no backlog.

The items of each block are the open items of that backlog, the same ones
`tree` with no argument walks, in the same order, and their trees follow as
they do today: `open/` or `closed/` first, the branches drawn by `tree_of`,
and `(*)` for an item the block has already printed.

The shape is the first one to be tried rather than the one the RFC is about.
It is a form to change once a run has been read: the heading and `(no open
item)` are each a choice, and neither is what makes `forest` a different
command from `tree`.

**Inside a backlog only.** A block is drawn from one backlog's items, and the
links followed are the ones that stay inside it, which is what `tree` does
with one backlog's items today. A link that reaches a file outside that
backlog -- another backlog found by the same run, or anything else -- is
prose, as a link to a source file is. Nothing is resolved across the
boundary between two blocks, so a block never shows an item another block
also shows.

The walk itself does not change. For each backlog found, the items are read,
their links are resolved from the repository root, and `tree_of` is handed
them as it is handed one backlog's items today. One function is added to
`src/command_tree.rs` -- the block, and the heading over it -- and `tree_of`
keeps its signature and its output.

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
reads beneath a directory other than `.`, which a directory of directories
would want. It loses for now because no run needs it yet, and a walk that is the
same as `tree`'s costs nothing to hand a directory to later. What would be a
mistake is the other order: an argument written before a run has asked for it
is one to keep afterwards.

**`nokori forest` without the heading, one tree under the other.** It is the
smaller output. It loses because a block that does not say which backlog it
is cannot be pasted into a message or read after scrolling: the reader works
out where the boundary is from the paths, and two projects with the same file
name cannot be told apart.

**Follow links across backlogs, marking the line that crosses.** The run has
every backlog's items in hand, so it could resolve a link from one block into
another and say so on the line. It loses because two backlogs are two records:
in practice they are two repositories, and nokori does not read across one --
`close` does not check such a link either. A notation for the crossing would
be a rule to learn for a case the tool does not otherwise support, and the
reader who does keep two backlogs in one directory can still follow the link
by hand.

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

**Is the shape of the output the one to keep?** The heading (with or without the
trailing `/`) and the line for a backlog with nothing open are both first
attempts. The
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

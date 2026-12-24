# RFC: tree walks the links an item holds, and nothing else

## Summary

`nokori tree --invert` goes away. `tree` walks the links an item holds, which
is the one direction it is used for and the one that can be answered from the
file in hand. The other direction -- the links that point at an item --
needs every file in the backlog to be read before any answer is printed, so
its cost is the size of the backlog and it never stops growing; it was
written and has found no use, and a reader who does need it can get the same
answer by running `grep` for the name.

## Motivation

`tree --invert` is a flag that nobody has used. It was written when the walk
was made one-directional, as the other half of the same walk, and there is no
item in the backlog that turns on it, no report that it answered a question,
and no place in the flow that asks it -- the flow asks an open item what it
needs, which is what the default walk prints.

The reason it has no use is also the reason it cannot be made to have one.
The links an item holds are in one file, so a tree that follows them reads
what it prints and stops. The links that point at an item are in no file; the
run has to read every item in the backlog to find the ones that point here,
and the work it does on every run is the number of items. A backlog is the
one thing that only grows, and its closed side is where it grows, so the
`--invert` run gets slower every day for an answer that can be got another
way.

What the other way is: the answer is which files mention this name, and
`grep` already says that in the time it takes to read the files, on whichever
subset the reader names, with the lines around each mention and no format to
learn. A reader who wants the tree shape can pipe it. The tool does not need
to re-implement that, and keeping the flag costs every further change to the
walk a second direction to keep right.

## Design

**The flag goes.** `nokori tree` has no `--invert` and no `-i`. The run
without it is the whole command: it walks the links the item holds, as it
does today, and the help says that and nothing about a second direction.

**The walk keeps one direction.** `Direction` and `PointsAt` go from the
public API; `Tree::new` takes the roots and the items and builds the walk
that follows what each item links. `neighbours` reads the links of one file
and returns their targets, which is a parse of what the run already has in
hand.

**What `tree` reads is what it prints.** An item's links are read from its
owner file as the walk reaches it, or the run reads the items it starts from
and each item it prints. It no longer reads the backlog to build the reverse
index; the items the run touches are the ones it is asked about.

**The other direction is not replaced by a command.** No `nokori grep`, no
`--pointed-at` hidden behind another flag. A reader who needs it runs `grep`
themselves: every link's text is the target's file name without `.md`, so a
search for that name finds every link to it, and nothing else has to be
learned.

**`explain references` loses the `--invert` paragraph and keeps the rest.**
The paragraph that shows the other direction and the example that goes with
it are deleted; the rules it states -- the branch drawing, the mark, the
repeat, the direction being said once -- are about the one walk and stay.

## Alternatives

**Keep the flag.** It is written, it is documented and it is tested. It loses
on the cost: every change to the walk has a second direction to keep right,
the help and `explain references` carry a paragraph and an example each, and
the run is measured against a backlog that only grows. A flag with no use
and a cost that grows with the repository is a thing to drop, not a thing to
keep on the chance that someone asks.

**Keep it and build an index so the reverse walk is cheap.** A reverse index
written on every `close`, or a scan that stops when enough items are found.
It loses because the index is a second copy of the links that can go stale,
and a full scan cannot be made cheap by any means; the answer `grep` gives
with no index and no stale copy is the one this flag would give.

**Make the flag the default or a separate command.** `tree --pointed-at` as
a sibling, or a second command that walks the other way. It loses the same
way: the direction is unused, and a name of its own would not make it read
fewer files.

**Leave the command and let the flag say nothing.** Make `--invert` a
synonym of the default, so old scripts do not fail. It loses because the flag
is not something the flow ever put in anyone's hands, and a silent synonym is
a lie about what the flag does.

## Open questions

**Whether the `--invert` tests go with the flag.** Yes: the inverted walk's
tests go, and the tests that walk the one direction stay. A test of a
removed flag would be testing the absence, which the help text and the
command are already the record of.

**Whether `nokori` should say anywhere that `grep` is the way to the other
direction.** The item is where the reader would look, and an item is not
something a future reader reads. It is left out here; if the question keeps
coming back, it is a line in `explain references` that says how to find the
items pointing at one.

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

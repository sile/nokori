# RFC: the tree walks through a closed item to a stop

## Summary

`tree` and `forest` stop at a closed item unless the run asks for more.
Today the walk follows every link it finds, so a chain of closed items -- a
weekly report linking the one before it (for example), a plan linking the one
it split from -- is printed in full, one line deeper for every link in the
chain. The tree is a walk over what is still open, and what a closed item
links is history rather than something to work on; the whole chain is under
the line that reached it and is rarely read.

So the default follows a link only when the target is open. A closed item
that is not walked is still printed, and the links left unwalked are counted
on its line:

```
open/20261224-plan-weekly-report
└── closed/20261218-weekly-report (+2 not walked)
```

A closed item named as a root is walked the same way: it is printed and not
walked. There is no exception for the root, because a closed root walked in
full has the same problem -- a chain of closed items is the same chain
whichever way the run got to it. `tree` also takes a flag,
`--closed-hops <N>`, for how many hops of links out of a closed item to
follow. Nothing given means none, as above. `forest`
has no flag: it is a listing of what is open, and the flag is not one to add
there until a run needs it.

## Motivation

The default is a tree over open items, and that is right. `nokori tree` with
no argument walks every open item, and every run the command is written for
starts from one -- a reader asking what an open item needs. A line saying
`closed/` answers that: the thing is settled.

The walk does not stop there. A closed item links the closed item before it,
and that one links the one before that; the chain is the same whether the run
starts from an open item or names a closed one as its root. A year of items
linked that way is a year of lines under one line, and the depth grows with
the backlog rather than with what the reader asked.

What the reader of an open item wants to know about a closed one is that it
is there. The text of the link is printed for that; what the closed item
itself links is one more question, and one to ask by walking from the closed
item when the question comes up, as `nokori tree backlog/closed/<item>.md`
does today.

## Design

**A closed item is not walked, whether reached by a link or given as a
root.** The walk starts at the roots as it does now, and every item reached
is printed as it is now. What changes is what happens after a closed item is
printed: its links are not walked. A root is an item like any other here; a
run that names a closed item is asking about that item, which the root's line
answers, and what it links is the same chain the flag is for. The closed item
is still a line of the tree, still with its `open/` or `closed/` prefix and
still marked `(*)` when the run has already printed it.

**A closed item is not walked into an open item.** A closed item holds no
link to an open one when it is closed -- `close` refuses that direction -- but
the reverse can happen: an open item written later may link a closed one, so
a closed item can be reached from an open one, and what a closed item's own
links are is read forward from it. The walk from a closed item follows its
links to closed items; a link in a closed item that points at an open item
is not walked, and the count on the closed line counts it only as a link the
walk would have followed had the rule been the other one.

**The lines not walked are counted.** A closed line whose links were not
walked ends with, say, `(+2 not walked)`, where the number is the links that
point at an item that has not been printed yet in this run -- the ones the
walk would have followed now -- and not a link to a source file or a URL. A
link to an item already shown with `(*)` is not counted: it is a link the
walk does not take today either, so it is not something the run left on the
table. A closed item with no link to another item says nothing. The count is
on the line, not a separate reason, and a line with it can be printed and
stopped at the same time.

**What counts as an item is unchanged.** A link to a file that is not an item
is not followed and not counted, as today. The count is the number of item
links a closed line would have printed below it.

**`tree --closed-hops <N>`.** With no flag, `N` is 0 and nothing after a
closed item is walked, root or not. With `N`, a closed item reached
is walked through links to closed items for `N` hops, and a left-over link to
an open item is never walked. What is walked is closed items within `N` hops
of the closed item the walk reached, so every closed item in the chain is
printed for each hop up to `N`, and the line at the end carries its own
count as before. With `N` large enough the walk is the one there is today.

**`forest` takes no flag.** It prints the open items of each backlog and
walks the same way `tree` does with no flag. The question `forest` answers is
what is open, and the flag on `tree` is the escape for a reader who wants
more; a flag on `forest` is added when a run needs one.

**What is closed is the item's state, not the directory.** The stop and the
count read the same state the line's `open/` or `closed/` prefix reads, so
when a closed item is filed under a group directory
(`20261223-rfc-file-a-closed-backlog-under-a-group`) the stop and the count
follow it without a change here.

**Where it is implemented.** In `src/tree.rs`: `tree_of` and `walk_children`
take the number of closed hops as an argument, and `walk_children` stops
before the links of a closed item and appends the count. `Tree::of` keeps its
shape and starts at 0; `src/command_tree.rs` reads the flag and passes it
in; `src/command_forest.rs` passes 0. `templates/explain_references.md` is
written with the walk that follows every link -- it says there is no `--depth`
and shows a tree that goes through a closed item -- so it is updated with the
change: the stop at a closed item, the count, `--closed-hops`, and the
example tree re-read under the new default.

## Alternatives

**Leave the walk as it is and let the reader use a depth flag.** A `--depth`
on `tree` is the general answer, and it is the one this proposal replaces
with a narrower one. It loses because a depth counts from the root, so a
report a week back is at a depth that changes from run to run, and the reader
who wants one week of history has to work out the number; what they mean is
"stop at closed", not "stop at four".

**Do not print a closed item at all.** The shortest tree. It loses because
the line that a closed item is there is the answer to whether what an open
item needs is settled. Dropping the line would make an open item with
nothing open below it look like one with nothing below it.

**Print the count only, without the closed line.** Say `(+2)` on the line
that reached the closed item. It loses because the line has to say what the
links are: a count on the parent would not say the links are links of the
closed item it reaches.

**Follow closed links only up to the first one.** That is the default here.
It is the design; the alternative is the flag whose absence would make the
count on the line a lie.

## Open questions

- **The wording of the count.** `(+2 not walked)` is a first form. It is
  chosen to say what it is counting -- links -- rather than how deep, and to
  be short enough to sit on a line. A different wording is a change to one
  string.
- **Whether `forest` needs the flag too.** It does not in this design. If a
  run over several backlogs needs more than one closed hop, the flag is the
  one `tree` has, passed the same way; whether it belongs there is left until
  such a run is read.
- **Whether the count should include links to items already shown with
  `(*)`.** This design leaves them out, since the walk does not take them
  today either and a count of "not walked" should not grow because a
  neighbour was printed somewhere else.

## Outcome

Accepted and implemented in PR #19 (`c0dd3a7`). A closed item is printed and
not walked, whether it was reached by a link or given as a root, and its line
says how many links to items it left: `closed/20250102-bug-before (+1 not
walked)`. A link from a closed item to an open one is not walked and is
counted the same way. `tree --closed-hops <N>` follows closed links for `N`
hops, with `N` defaulting to 0; `forest` passes 0 and shows no flag. The stop
and the count read the item's state through `is_closed`, so a closed backlog
filed under a group directory follows without a change.

Open question 1: the wording is `(+N not walked)` as first proposed. Open
question 2: `forest` has no flag. Open question 3: links to items already
shown with `(*)` are not counted.

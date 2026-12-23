# RFC: the tree walks through a closed item to a stop

## Summary

`tree` and `forest` stop at a closed item unless the run asks for more.
Today the walk follows every link it finds, so a chain of closed items -- a
weekly report linking the one before it, a plan linking the one it split
from -- is printed in full, one line deeper for every week. The tree is a
walk over what is still open, and what a closed item links is history rather
than something to work on; the whole chain is under the line that reached it
and is rarely read.

So the default follows a link only when the target is open. A closed item
that is not walked is still printed, and the links left unwalked are counted
on its line:

```
open/20261224-plan-weekly-report
└── closed/20261218-weekly-report (+2 not walked)
```

`tree` also takes a flag, `--closed-links <N>`, for how many hops of links
out of a closed item to follow. Nothing given means none, as above. `forest`
has no flag: it is a listing of what is open, and the flag is not one to add
there until a run needs it.

## Motivation

The default is a tree over open items, and that is right. `nokori tree` with
no argument walks every open item, and every run the command is written for
starts from one -- a reader asking what an open item needs. A line saying
`closed/` answers that: the thing is settled.

The walk does not stop there. A weekly report held in `backlog/closed/`
links the report of the week before, which links the one before that, and a
plan links the item it came from; each of those links is to a closed item,
which links the next closed, and the tree prints the whole chain. A year of
reports is a year of lines under one open item, and the depth grows with the
backlog rather than with what the reader asked.

What the reader of an open item wants to know about a closed one is that it
is there. The text of the link is printed for that; what the closed item
itself links is one more question, and one to ask by walking from the closed
item when the question comes up, as `nokori tree backlog/closed/<item>.md`
does today.

## Design

**A link is followed by default only when its target is open.** The walk
starts at the roots as it does now, and every item reached is printed as it
is now. What changes is what happens after a closed item is printed: its
links are not walked. The closed item is still a line of the tree, still with
its `open/` or `closed/` prefix and still marked `(*)` when the run has
already printed it.

**The lines not walked are counted.** A closed line whose links were not
walked ends with, say, `(+2 not walked)`, where the number is the links that
point at an item -- the ones the walk would have followed, and not a link to
a source file or a URL. A closed item with no link to another item says
nothing. The count is on the line, not a separate reason, and a line with it
can be printed and stopped at the same time.

**What counts as an item is unchanged.** A link to a file that is not an item
is not followed and not counted, as today. The count is the number of item
links a closed line would have printed below it.

**`tree --closed-links <N>`.** With no flag, `N` is 0 and nothing after a
closed item is walked. With `N`, a closed item reached is walked through
links to closed items, and a link to an open item is not walked from a closed
item because a closed item never holds one -- the direction is refused by
`close`. What is walked is closed items within `N` hops of a closed item,
so a closed item in the chain is printed for each hop up to `N`, and the line
at the end carries its own count as before. With `N` large enough the walk is
the one there is today.

**`--invert` is the same rule.** Walking the links that point at an item, a
closed item reached is printed and not walked further unless `--closed-links`
says otherwise. Its count is the items that point at it which the run has not
walked.

**`forest` takes no flag.** It prints the open items of each backlog and
walks the same way `tree` does with no flag. The question `forest` answers is
what is open, and the flag on `tree` is the escape for a reader who wants
more; a flag on `forest` is added when a run needs one.

**Where it is implemented.** In `src/tree.rs`: `tree_of` and `walk_children`
take the number of closed hops as an argument, and `walk_children` stops
before the links of a closed item and appends the count. `src/command_tree.rs`
reads the flag and passes it in; `src/command_forest.rs` passes 0. The
`--invert` walk is the same function and is bounded the same way.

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
- **What `--closed-links` counts from.** A closed item reached from a root,
  or a closed item reached from another closed item? This design counts hops
  out of a closed item, so a root that is closed and `--closed-links 1` walks
  one hop from it. Whether a run starting at a closed item should be the
  special case it reads as is left open.

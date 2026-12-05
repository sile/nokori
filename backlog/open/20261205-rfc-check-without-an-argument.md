# RFC: `check` takes the same shape of argument as `tree`

## Summary

`nokori check` without a file checks every item in `backlog/open/`, the way
`nokori tree` without an item walks every open item. The argument stays one
file when one is given, so the run is the same command whether the writer
has the path in mind or not.

## Motivation

The run that people make is `nokori check` with nothing after it, and today
it is an error: the command wants the item as a path, and a writer who has
just edited a file in `backlog/open/` is the person least likely to have the
path at hand. The file is freshly created, or it is the one thing being
edited, and `backlog/open/` holds a date-prefixed name that nobody types from
memory.

`tree` already answers this shape of question. `nokori tree` with no item
says so and walks every open item, so a run that is asked about the whole
backlog is a run the tool already has a word for: no argument.

`check` is the one command where the whole-backlog run is also the one worth
making. An edit to one item often changes what another item has to say --
the link it holds, the decision it records -- and checking one file at a time
in that case means running the command once per file and reading the output
of each. With one run, the items are listed together with what each one
still wants.

## Design

```shell
nokori check                    # every item in backlog/open/
nokori check backlog/open/<file> # the item given
```

The argument becomes optional, in the same form `tree` uses:
`[<FILE>]`, with no `...` after it. `check` runs on one item at a time;
the many-item form is what the argument with no item already means.

A run with no item says which items it answered for, as `tree` does:

    No item was given, so every item in `backlog/open/` is checked.

    backlog/open/20261205-rfc-<slug>.md is written, so it can be closed once
    `## Outcome` says what happened:

      nokori close backlog/open/20261205-rfc-<slug>.md

    backlog/open/20261205-bug-<slug>.md has a `NOKORI_TODO:` comment left
    under `## Reproduction` (line 24). Replace the comment with the
    section it asks for, and delete the comment.

The question the command answers does not change: a `NOKORI_TODO:` comment
left outside `## Outcome`, and a link that does not resolve. What changes is
how many files it is asked about, and the answer is the same answer, said
once per file.

The run stops at the first item that is not written, with the same message
and the same exit status as the single-file run. An item that is written
is not a reason to stop, so a run over a backlog of written items prints one
`close` command per item and ends; a run that meets an unfinished item at
any point prints that item's message and ends with a failure.

Stopping is what keeps the exit status meaningful. Every item is either
written or not, and a run that reported the unwritten ones and still exited
zero would be a run whose status a script could not read -- which is the
status `check` is already worth running for.

What the whole-backlog run does not do is guess a file. A writer who ran it
while one item was the question reads the item's name in the output and runs
`close` on it, so the path is handed over rather than typed again: every
line that finds nothing to report names the `close` command, the way the
single-file run does.

A run with no item and nothing open is not an error, as the `tree` run is
not: it says which directory was empty and returns.

## Alternatives

**Make the file optional but keep checking one item.** Then
`nokori check` with nothing after it has to either refuse, which is today,
or quietly check the most recently edited file, which guesses. The first is
the problem this RFC is about; the second is worse than typing the path,
since a wrong item is reported in the voice of a right one.

**Take the paths as a variadic argument, `[<FILE>]...`.** Then one run can
check any number of named items, and the no-argument run is the whole
backlog. It loses because it buys a form nobody asked for with the shape
that just looped forever: `[<ITEM>]...` in `tree` is the run that hangs in
help mode, and the bug is in the loop, not in the command. One item or all
of them is the question a writer has; the subset in between is not.

**Report every item and exit non-zero when any of them is unfinished.**
That is the shape a linter has, and it is what a whole-backlog run is for.
It loses because the backlog is not a thing that is ever all written at
once: open items are work in progress, and a run that reported every one of
them would print the whole directory every time and exit non-zero even when
the one item being worked on is finished. The report would be the state of
the backlog, which is what `ls` is for, rather than the answer to a question.

**Check the items that `nokori tree` walks.** The graph already knows which
items one item needs. It loses because `check` is about whether the file is
written, which is a question about each file alone: an item that needs an
unwritten one is not itself unwritten, and the graph would leave out the
files it starts from.

## Open questions

**Does a run with no item stop at the first finding, or at the first item?**
The Design says the first item that is not written, and an item with one
finding is the same thing. An item is either reported or it is not, so the
question does not come up until the message is written to carry more than
one finding per file.

**Should the last line say how many items were checked?** It would be the
one line that says the run saw the whole backlog. It is left out of the
Design because the single-file run has no such line and the two runs should
read alike; if the whole-backlog run turns out to be used as a habit, it is
the line to add.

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

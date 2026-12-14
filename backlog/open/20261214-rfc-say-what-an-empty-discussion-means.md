# RFC: `check` says what an empty `## Discussion` means

## Summary

`nokori check` reports a `NOKORI_TODO:` left in `## Discussion` of a `review`
with the same sentence it uses for every other section -- "that section is not
written yet" -- and that sentence is wrong for this one section. A review is
opened to read a change, and no question exists until the reading finds
something, so an open `Discussion` with no questions is a state the writer is
meant to be in.

The change is to the message and nothing else. The marker is still reported,
the template keeps its comment, and `close` is untouched. What changes is that
the writer is told to delete the comment and start, rather than told that they
have left something undone.

## Motivation

The template and the program disagree about one section, and the disagreement
is met in the first minute of the first review. The comment in `## Discussion`
ends by saying the section may be empty while the review is being read, and to
delete the comment when the file is opened. `check` reads that same comment as
work left undone:

    Error: `backlog/open/20261214-review-foo.md` still has a `NOKORI_TODO:` comment (line 49), so it is not
    finished. ...
    The comment is in `## Discussion`, so that section is not written yet.

Two things are wrong with that. The exit status says the file is not ready
when it is. And the sentence names the wrong state: the section is not
unwritten, it is empty on purpose, which the template takes some paragraphs to
describe and the program then denies.

For every other section the two agree, and that is why the usual message is
the right one there. `## Summary` with only its comment really is unwritten:
the comment says what to write, and the writer has not written it. `##
Outcome` is left out of the check for its own reason, and the check says so in
the hint it prints. `## Discussion` is the one section where the comment is
not a record of work left undone but the instructions for a section that has
nothing to hold yet.

A writer who is told by the program that a section is unfinished, and by the
template that it is supposed to be empty, learns to read both with less care.
That is the cost this RFC is about, and it is paid at the first review rather
than at some rare corner.

## Design

**One section, one message.** `nokori check` looks at the `## ` heading above
the marker, which it already does to name the section, and when that heading
is `## Discussion` in a `review` it prints this instead of the usual
sentence:

    The comment is in `## Discussion`, which is the review itself: it is empty
    until the first question, so delete the comment when the file is opened
    and add a question when there is one.

Both sentences name the section, so a writer looking at the file knows where
to go either way. The difference is what they are told to do when they get
there.

**The marker is still reported.** The change is a sentence, not an exemption.
Leaving the comment in place still stops `check` with a non-zero exit, and the
writer still has to open the file. What they find there is a comment whose
last paragraph tells them to delete it, which is now the same instruction the
program gave.

**`check` only.** `close` reports markers too, and keeps the message it has.
By the time an item is closed, `Discussion` is no longer a section that may
be empty without saying anything: a review that found nothing says so in
`Outcome`, and one that found something has the questions in the file. A
marker still sitting there at the close is a comment that was never deleted,
and "that section is not written yet" is close enough to the truth for a step
that was missed.

**Nothing else moves.** The template keeps its comment, with the shape of a
question and the rules about names, exactly as it is. Nothing goes to `nokori
explain kinds`. The section keeps one state -- written or not -- and the
writer is not asked to put a line in the body and take it out again when the
first question arrives.

**The test.** `tests/check.rs` has one that opens an item with a marker left
in it and reads the message. A second one writes a `review` with the comment
left in `## Discussion` and asserts the sentence for that section, since the
point of this RFC is which words a writer reads.

## Alternatives

**Take the comment out of `## Discussion`, and have the section hold a line
saying there is no discussion yet.** This is what an earlier draft of this
RFC proposed. It makes the empty section a state the file can show, so no
comment is left asking to be deleted while the review is read. It loses
because it moves work onto the writer: the line has to be replaced when the
first question arrives, and a line that is left behind sits above `Q1` saying
there is no discussion yet -- a mistake nothing catches, and one that reads
worse than a comment that was not deleted, since by then the review has
evidence to the contrary. It also takes the only place in the template where
the shape of a question is shown by example and moves it to `nokori explain
kinds`, which sends a writer out of the file to learn a format they are about
to use.

**Leave `## Discussion` out of the check, the way `## Outcome` is left out.**
The smallest change to the checker: the comment may stay and nothing stops a
review that has only just started. It loses because it makes the checker know
a second section it may ignore, and the rule becomes a list rather than a
reason: `## Outcome` is left out because the close is what writes it, while
`## Discussion` would be left out for being empty, which is true of any
section nobody has written yet. The writer would also be told nothing, where
the message at least says what to do next.

**Make `## Discussion` optional, so there is no section to leave a comment
in.** It gives the empty case a place to be, and the file no longer has a
section that is supposed to have nothing in it. It loses because `Q1`, which a
commit message or a comment elsewhere may name, then has nothing to point at,
and because the writer has to decide at opening time, before reading the
change, whether there will be no questions.

**Say nothing, and leave both readings to the writer.** This is the state
today. It loses because the disagreement is not rare: it is every review, at
the moment it is opened, and it is a red `Error:` with a non-zero exit at the
one point where the writer has just done the right thing.

## Open questions

**Is `## Discussion` the only section whose comment may describe an empty
section?** Today, yes. This RFC gives the checker one sentence that knows
about one section, and a second such section would make it two. That is the
point at which the exemption list this RFC turns down would be worth looking
at again -- but the section would have to be one whose content arrives later
and whose comment stays in the file meanwhile, and no such section exists.

**Should `close` print it too?** It could, since it reads the same heading.
The expected answer is no: at the close the section has had the whole review
to fill, and a comment still there is one that was never deleted. The message
for a missed step is the message for a missed step, and it should not explain
a state that the item is no longer in.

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

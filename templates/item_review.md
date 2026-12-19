# Review: <!-- NOKORI_TODO: one line naming the change this review looks at -->

## Target

<!-- NOKORI_TODO: the change under review, linked, and how much of it this
review covers.

A review is about one change: a pull request, a commit, a file, or an open
`rfc` or `plan`. Name it with a link, so that a reader can go and look, and
say here how much of it you mean to cover -- the diff, its tests, the whole
module it lands in. What is out of scope is worth a sentence too, since a
review that quietly skips half a change reads as one that found nothing
wrong in it.

The item may point at the source code, but the source code never points back.
A backlog is the work's own record and stays out of what is published, so
neither the source code, a commit message, nor a pull request may mention
`backlog/`. `nokori explain overview` has the reason, and `nokori explain
flow` has where the commit goes.

Run `nokori explain references` for how a link is written and where its path
points from.

Delete this comment once the target is here. -->

## Goal

<!-- NOKORI_TODO: what this review is for, in a form that says when it is
done.

Not every review ends in a verdict, and the goal is what says which kind this
one is. "Decide whether this may land" is a review that ends in a yes or a no;
"understand how the parser rewrite is shaped" is a review that ends when the
reviewer can say what it is; a review asked to look for a class of problem --
anything that breaks the public API, say -- ends when that class is either
found or ruled out.

The goal is the one thing here that is not expected to change. The discussion
below grows, answers arrive, and the next question follows from the last;
through all of that the goal stays put, because nothing in a review tends to
make its author want a different one. Nothing enforces that -- rewrite it if
you must -- but a review whose goal has to change is a review that discovered
it was asking the wrong question, and the answer to that is a new review
citing this one, not a rewritten goal.

Delete this comment once the paragraph is here. -->

## Participants

<!-- NOKORI_TODO: (optional) who is in the review, so that the names on the
entries below have something to point at.

    - author: the person who wrote the change
    - reviewer: the person who asked what happens on `None`
    - reviewer (public API): the person looking only at what this does to the
      API

A name says what the person is doing here, and a person doing two things is
written twice rather than given a name that does both: `(by author)` in the
section below has to mean one role, or the entry says less than it looks like
it says.

This section does not have to be right the first time. People arrive in the
middle of a review, somebody takes only one angle, and a question comes from
somebody who was not there when the file was opened -- add a line then, and
the entries above it already name the person, since a name means the same at
the top of the file and at the bottom.

Leave the section out when there is nobody to name: a review with one person
in it has no entries that would be ambiguous without it.

Delete this comment once the list is here, or the whole section if there is
nobody to list. -->

## Background

<!-- NOKORI_TODO: why the change exists, and what a reader needs to follow
what is below -- the chat that asked for it, the issue, the log, the
measurement, the paragraph from the code around it. A fact about the change
itself goes in `Target`; anything gathered to understand it goes here.

Most reviews do not need this section: a change whose `Target` says enough on
its own leaves it out, the way a `plan` leaves out its `Notes`.

Delete this comment once the section is here, or the whole section if there is
nothing to say. -->

## Progress

<!-- NOKORI_TODO: (optional) what the reviewer has done so far, as boxes, and
how far the review has got. A review with nothing to track leaves the section
out.

    - [ ] Read the parser changes first; the call sites after.
    - [x] Checked the error paths; a missing argument is a type error at the call.
    - [ ] Reviewer's part done; waiting for the second reviewer.

The work is not only reading: a review runs the change, checks a path by
hand, follows a call to its caller. The order is the reviewer's -- a review
has no fixed order to do its work in, so the boxes are as many and as ordered
as the review's work is, and a review with one thing to do has one box.

A box is one line and is ticked or not. Anything that asks the author
something is not a box: it goes in `Discussion` as a question.

Delete this comment once the boxes are here, or the whole section if there is
nothing to track. -->

## Discussion

<!-- NOKORI_TODO: the review itself: numbered questions, with the answers
under each.

    ### Q1

    > what happens on `None` here?
    > (by reviewer)

    it errors; `None` is the caller's bug.
    (by author)

    > so should it be `Result`?
    > (by reviewer)

    yes, at the call sites that can fail.
    (by author)

A question is a `### Q<n>` heading with the question quoted under it, and the
name of whoever asked at the end of the quote. Names are the ones listed under
`Participants`; if a name is not there yet, add it there. The answers are plain prose
under it, each ending with the name of whoever wrote it. An answer that asks
something further goes into the same question as another quote, rather than
into a question of its own: the number says which question is being worked
out, and a question that pushes the same question further is the same
question.

The number is there to be used: this file, a commit message, or a comment
somewhere else can say `Q1` and be understood. That is also why the heading
says nothing but the number -- making the reviewer summarise the question
there would be work spent where it does not help.

Write who said it on every entry, even when it seems obvious. A review is a
conversation between people, and the other person's remark is the reason for
keeping it: a question you wrote to yourself is often the one somebody else
comes along and adds an answer to, and it is exactly then that leaving the
name off loses the one thing worth writing down.

For the same reason there is no note that stands on its own: a remark that
needs no answer is a question you asked yourself, written the same way as any
other and answered by you. An entry with no question has nobody to name, and
those are the entries most likely to gather a second voice. What the reviewer
brings of their own -- why the change exists, what has been done so far --
goes above, in `Background` or onto a box in `Progress`; this section holds the
exchange.

There is no date on an entry. The file's name has the day the review was
written, and the entries are in the order they were made.

Questions may stay unanswered. A question still waiting is the review still
doing its work, so it is not closed while one is open -- except for one that
nobody is going to answer, which you write down as an answer and then close
with it recorded in `Outcome`. `nokori close` cannot tell the two apart, so
this is a rule to keep rather than one it checks.

A relation to another item goes in the entry where it matters, as a link. Run
`nokori explain references` for the paths and the rule.

The section may be empty while the review is being read. A review is usually
opened when the review starts, before any question has formed, and the
questions arrive as the change is worked through -- so delete this comment
when the file is opened, with nothing here yet, and add the first question
when there is one. An open `Discussion` with no questions is a review that
has not found anything yet, not a review that ended. -->

## Outcome

<!-- NOKORI_TODO: the one section written later, when `nokori close` moves
this file. It stays empty while the item is open, this comment and all, and
the comment is deleted in the same edit that writes the section -- which is
the close, since `close` refuses a file whose outcome is still empty.

The sections above are written before the item moves: by the time `nokori
close` moves this file, they are written and their comments are gone.

Those sections may be rewritten as long as the item is open, as often as the
understanding changes. What they may not become is a description of work
already done.

Answer the goal: say what the review came to, in the terms the goal was
written in. "It landed", "it did not land, and this is why", "it is shaped
like this and I now know why" -- which one is right is what `Goal` decided.

A question left open is answered here too: who it was asked of, what they
said if they said anything, and that they did not. That is not a defect in the
review; a review that asked and was not answered has still done its work, and
this is where it says so.

What the review found that outlived it -- a follow-up nobody has filed, a
thing worth doing one day -- is said here as a fact, and a new item is opened
for anything that needs doing. This file does not become that item.

Say whether the review ended in a verdict only if the goal asked for one. A
review written to understand a change has no verdict to give, and an `Outcome`
that forces one reads as a review that did not do what it was for.

To refer to another item, link it:
[20261114-bug-empty-input](../closed/20261114-bug-empty-input.md). Link only an item
that is already closed: never link one that is still open, not even as
background. The rule is about this section and not the file: a closed item
may not cite an open one, while an open item may cite either, so a section
above this one may link an open item. Run `nokori explain references` for the
paths and the rule.

A review and the change it reviews have lives of their own. Either may settle
first, and whichever closes second links the one that went first; nothing
here forces the order. When the change is what settles first, cite it in the
`Target` above before closing this one, since a section above this one may
cite an open item but this one may not.

Once this section is written, treat the file as closed: do not
edit any part of it again, and append nothing later. If something turns up
later, leave the file as it is and open a new item that cites this one and
acts on it.

Delete this comment in the same edit that writes the section, and commit both
together with the move. -->

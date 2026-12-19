# RFC: take `Goal` out of the `review` template

## Summary

A `review` loses its `## Goal` section. What the review is for is already said
by the kind and by `Target`: a review of a change asks, through the exchange,
whether the change may land -- or whatever the exchange turns out to be about
-- and a `Goal` written on top of that says `Target` again in other words.

Without `Goal`, a review has `Target`, `Participants (optional)`,
`Background (optional)`, `Progress (optional)`, `Discussion`. `Outcome` answers the
review itself rather than a goal written at the top: what the exchange came
to, and where the review stands (landed, did not land, understood, waiting).
`check` and `close` do not change.

The `explain kinds` line for `review` loses `Goal`, and the `review`
template's `Goal` comment -- the paragraph about the goal that does not
change -- goes with it.

The `review` template's own description is the evidence: it says a review is
the exchange itself, and that a review's purpose is to deepen understanding of
the change through that exchange. Neither is a goal written once at the top;
the goal that stays put is the kind's, not the writer's.

## Motivation

A `review`'s `Goal` fills with the same thing: what `Target` already says. A
change that "does not `panic` on empty input" is reviewed by a review whose
`Goal` says "check that it does not `panic` on empty input"; a change that
rewrites the parser is reviewed by a review whose `Goal` says "understand how
the parser rewrite is shaped". The second is a fair sentence; the first is
`Target` with "check that" in front. Both are what `Target` says, which is
what being a review of that change means.

What the template claims does not survive the exchange. `Goal` is written as
the one thing in a review that does not change, and a review whose goal has to
change is called a new review. But a review is the exchange: the questions
change the reviewer's picture of the change, and what the review is for
changes with it. A review that starts by deciding whether a change may land
and ends up understanding how it is shaped is the same review, not a review
that discovered it was asking the wrong question. Writing that down as a goal
that must not move makes the ordinary case look like a mistake.

A `plan` has a `Goal`, and the name hides that it is a different thing. A
plan's `Goal` is the state that says the plan is finished -- something a
reader can check -- because the work is settled before it starts and the
goal is what the steps are steps to. A `review`'s `Goal` is what the review
is for, which is a sentence about intent rather than a state; nothing a
reader can check says the review is done, because what the questions come to
is not known until they are answered. So the two sections share a name and
not a job, and taking `Goal` out of `review` leaves `plan`'s where it is.

`Goal` is the section most likely to be copied from the change it reviews.
The change's own goal is in its `plan` or `rfc`, and a review that repeats it
has written the author's goal, not the reviewer's. A reader who sees a `Goal`
on a `review` cannot tell which of the two it is, and often it is neither.

The section has been a doubt since reviews were first written with the
template: what is for whose goal was not settled when the kind was added.
It is written down here as its own RFC, apart from
[20261218-rfc-review-notes-section.md](../closed/20261218-rfc-review-notes-section.md),
the one that adds `Background` and `Progress` to `review`, because it is
about the contract of `Goal` and not about where the reviewer's context goes.

## Design

**The section goes.** `templates/item_review.md` has no `## Goal`, and its
comment -- the paragraph about a goal that does not change, and about a review
whose goal has to change being a new review -- is deleted with it.

The sections a `review` has, then: `Target`, `Participants (optional)`,
`Background (optional)`, `Progress (optional)`, `Discussion`, and `Outcome` at
the close. `Target` stays first: a reader needs to know what is being
reviewed before anything said about it.

A review of a fix, opened with those sections, reads like this -- and nothing
in it is missing a `Goal`:

    ## Target

    PR #12: `parse` returns an error instead of panicking on empty input.
    I looked at the diff, its tests, and the call sites that pass user input
    to `parse`; the CLI's argument handling is out of scope.

    ## Progress

    - [x] Read the diff and the tests.
    - [x] Ran the binary with no arguments; it exits 1 with "empty input".
    - [ ] Read the call sites that pass user input to `parse`.

    ## Discussion

    ### Q1

    > what happens if `input` is only whitespace? the new guard only checks
    > `is_empty()`.
    > (by reviewer)

    it goes through the parser and panics on `split_first`; the guard should
    trim first.
    (by author)

What the review covers is the scope sentence of `Target` -- the diff, its
tests, the call sites, and what is out of scope -- and what it came to is in
`Outcome` at the close. That is what a `Goal` would say in the same file, in
other words.

**`Outcome` answers the review, not a goal.** It says what the exchange came
to, and where the review stands: the change landed or did not; the reviewer
can now say how the change is shaped; the review asked and was not answered.
The template's `Outcome` comment loses the two paragraphs that lean on a goal
-- "Answer the goal ... in the terms the goal was written in" and "a verdict
only if the goal asked for one" -- and says instead what the outcome is:
where the exchange came to, as a fact at the close, with a verdict in it only
when there is one to give. A review that found nothing wrong has still come to
something, and that something is what this section states.

**`explain kinds`** loses `Goal` from the `review` line: `Sections: Target,
Participants (optional), Background (optional), Progress (optional),
Discussion`. Its opening sentence, "numbered questions with the answers under
them, and a goal that says what the review was for", drops the goal and says
what the exchange came to instead: what a reviewer has to say about one
change before it lands, kept as the exchange it was.

**`check` and `close` do not change.** `Goal` is an ordinary section, not one
any command asks for. The tests change where they name it: the review
template test in `tests/create.rs` asserts the sections and their order, and
loses `## Goal` from both; a review fixture in `tests/check.rs` has a `Goal`
section that would be dropped as well, since the fixture is meant to be a
review of the shape the template gives.

**The question of where what a review is for is written** is not the same as
asking what the review is for at all. A review that was asked to do one thing
-- look only at the public API -- says so in `Target` or in `Participants`,
where the person's role is named, and the exchange goes on from there.

**The border with `plan` does not move.** A `review` is an exchange with
somebody else and a `plan` is work whose doer is the writer; that is what
`explain kinds` says, and removing `Goal` neither says anything about it nor
asks a review with one purpose to become a plan. A review opened for one
question is still written as a review -- the question is a `Q1` -- and its
`Outcome` says what the answer was. That case is left open below.

## Alternatives

**Keep `Goal`, and say it is the change's goal.** The simplest reading of the
template today: the `Goal` of a review is the goal of the change it reviews,
written down for a reader who does not open the change. It loses because
the change's goal is already in the `plan` or `rfc` that wrote it, and a copy
is the copy that goes stale -- the change moves and the review's `Goal` does
not. It also makes the review say the author's goal, not the reviewer's.

**Keep `Goal`, and make it the reviewer's goal.** A sentence in the reviewer's
voice: "I want to know whether this can land". This is the current template,
and it loses as above: the sentence is what being a review means, and it says
`Target` again. A review always wants the same thing -- to know whether the
change is what it says -- and the sentence adds nothing to `Target`.

**Keep `Goal` and relax it: it may change as the exchange goes on.** The
template would say the goal can be rewritten as the picture of the change
changes. It loses because it keeps a section that must be filled in every
review to say something the kind already says, and because a section allowed
to change is no longer the anchor the template wanted when it wrote the
section in.

**Keep `Goal` for the outcome to answer.** `Outcome` is written against a goal;
without one, what is the outcome written against? It loses because `Outcome`
answers the review, and a review's end is not a question that had to be
written at the top: it is where the exchange came to, which is written as a
fact at the close.

**Leave `Goal` where it is, in the template, and only stop writing it.** A
writer who does not need it leaves it out. It loses because the template's
comment is what a writer reads first, and a comment about a goal that does not
change is the thing that makes a goal seem necessary. A section in the
template is read as required even when `check` does not ask for it.

**Put what the review is for in `Target`, as a sentence.** `Target` says the
change and how much of it is covered; a sentence about what the reviewer is
looking for goes there. It loses because `Target` is what the change is,
not what the review is for, and a sentence that mixes them is the same
bump the review template says `Target` should not absorb. The design does let
`Target` carry the one thing a review is asked to do -- look only at the
public API -- because that is a line about the scope of the review, which is
what `Target` already says.

## Open questions

- *Does anything still need a goal in a review?* A review opened to ask one
  question ("does this change the public API?") is a review whose purpose is a
  single question. Whether that is a `review` with the question in `Target`
  and the answer in `Discussion`, or work for a `plan`, is to be settled by
  the first one written. Removing `Goal` does not decide it: the question is
  what `review` is an exchange for, not what a section is called.
- *Is `Target` enough to say what is being reviewed?* Without `Goal`, `Target`
  is the only place a reader learns the scope of the review: a sentence of
  scope there is the design, and the alternative above says why it is not
  asked to carry the purpose as well. Whether a sentence of scope is enough
  in practice is to be checked against the next few review items.
- *Do the other kinds want a `Goal`?* `plan` has one, and it is a different
  thing from the one `review` had: the state a plan is finished in, which a
  reader can check. `rfc` has a `Summary` instead. Nothing here changes
  `plan`'s, and whether the two should be named differently is not decided
  here.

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

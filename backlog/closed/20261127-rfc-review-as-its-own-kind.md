# RFC: a review is an item of its own kind

## Summary

A `review` becomes a kind of item. What a reviewer says about a change before
it lands -- the questions they ask of it, the answers they get, and what the
asking came to -- gets a file of its own, instead of being said in the pull
request, in the commit, or in a `feedback` item that happens to mention it.

The shape is the proposal: whether `review` is a kind at all, where the
sections fall, and how it relates to the change it reviews. The wording of
every section is the work that follows, so what is asked here is a template
that can be tried and reshaped, not one that has to be right first.

## Motivation

Review is a step in the flow, and it is the one step the tool says nothing
about. `create`, `check`, and `close` cover the item from the moment it is
written to the moment it settles; what happens between the work being done
and it landing is a pull request, which is reviewed in a place that is not
this one and does not keep what was said.

It reads like `feedback`, and that is why the question is worth asking. Both
are written by somebody other than whoever did the work, and both keep the
reason rather than the decision. What separates them is the object: feedback
is about the program, and it is answered by changing the program or declining
and saying why; a review is about one change, and it is answered by that
change being edited or merged, or by the review being the reason it was not. Feedback can sit in the backlog for a year; a
review is written against a change that is still open, and it is stale the
moment the change lands.

What separates a review from a `plan` is how it moves. A plan's steps are
ordered by whoever wrote them, and a step is done when that person says so. A
review asks questions of somebody else and gets answers when they come, and an
answer changes the next question. That is a shape `plan` can hold only by
stuffing the exchange into `Notes`, where it has no structure of its own and
is unreadable after the third round. Feedback is answered too, but in its
`Outcome` and once: its body is what one person saw, and it is written
last. A review is the exchange itself, and it has not finished growing until
the other person has finished answering.

## Design

`review` is added to `KINDS`, and `nokori create review <slug>` writes
`backlog/open/YYYYMMDD-review-<slug>.md` from a new template. No command
changes otherwise: `check`, `close`, and the link rules treat it like any
other item.

The sections the template starts with:

- `## Target` -- the change under review, linked, and how much of it the
  review covers;
- `## Goal` -- what the review is for, in the way a plan's goal is what the
  plan is for: deciding whether the change may land, understanding how it is
  shaped, or something else again. Not every review ends in a verdict, and the
  goal is what says which kind this one is;
- `## Discussion` -- the review itself, as numbered questions with the
  answers under them, rather than a report;
- `## Outcome` -- written at the close, saying what the review came to.

`Target` comes first because a reader needs to know what is being reviewed
before what for, and `Goal` follows it as the one thing about the review that
is not expected to change. A review is written against a change that is still
moving, and the discussion grows as answers arrive and questions change with
them; through all of that the goal stays put, because nothing in a review
tends to make its author want a different one. Nothing enforces that -- the
goal is an ordinary section, rewritten like any other -- but a review whose
goal has to change is a review that discovered it was asking the wrong
question, and the answer is a new review rather than a rewritten one.

The goal is also what gives the outcome something to answer. "Did the change
land?" is not an answer for a review whose goal was to understand how the
change is shaped, and a review that found nothing wrong has still come to
something. `Outcome` is written against the goal, so a goal that stays put
keeps the last section writable.

`Discussion` is where a review differs from every other kind. A plan's steps are
ordered by whoever wrote them and each box is ticked by that person; a review's
questions are answered by somebody else, and the answer comes when it comes. So
the section is a list of numbered questions, each with its answers under it:

    ### Q1

    > what happens on `None` here?
    > (by reviewer)

    it errors; `None` is the caller's bug.
    (by author)

    another answer, from somebody else.
    (by a third person)

    > so should it be `Result`?
    > (by reviewer)

    yes, at the call sites that can fail.
    (by author)

    ### Q2

    > is this function touched by the parser rewrite?
    > (by author)

    it is being rewritten in another pull request.
    (by author)

A question is a `### Q<n>` heading, with the question itself quoted and the
name of the person asking it at the end of the quote. The answers are ordinary
prose under it, each ending with the name of the person who wrote it. When an
answer raises another question, it goes into the same section as a further
quote rather than a new heading: the question number says which question is
being worked out, and a question that is the same question being pushed further
is the same question.

The number is there so that the rest of the file, or a commit message, or a
review comment elsewhere, can name the question it is about: `Q1` is a name the
reviewer did not have to invent. It is also why the question is not summarised
in its heading -- the heading's only job is the number, and asking the reviewer
to write a summary as well puts work where it does not help.

The author is written on every entry, whether or not it seems obvious, and
whether or not it is the author of the change. A review is a conversation
between people, and the other person's remark is the reason to write it down;
the date is not written, because the file's name has one and the entries are in
the order they were made.

There is no one-way entry: a remark that needs no answer is a question the
writer asked themselves, written the same way as any other and answered by the
writer. The reason to refuse a bare note is what most of these turn out to be:
a memo the reviewer wrote for themselves, that somebody else comes along and
adds a remark to. An entry that a passer-by can add to has to say who each
writer was, and an entry with no question has no owner to name -- so the shape
that most invites a second voice is the one that cannot record it.

An unanswered question keeps the review open, because a question still open is
the review still doing its work and closing it says the review has come to
something. What does not keep it open is a question nobody is going to answer:
the reviewer writes that down as an answer, and the review can then be closed
with that in its `Outcome`. `close` cannot tell these apart, so the rule is
told in the template's comments rather than enforced.

The change under review is linked from `Target`, not copied: the item cites
the pull request or the commit it was written against, and the code never
cites the item back. The same rule then holds for the review as for any other
item -- a closed review cites only closed items -- and what follows from it is
the same as for any other pair of items: a review and the change it reviews
have lives of their own, either may settle first, and whichever closes second
links the one that went first. A review that names a change still open stays
open while it does, or the change is closed and the review closes after it;
nothing here makes that a rule about reviews.

`nokori explain kinds` gains a `review` entry and a paragraph in "Choosing
between the kinds"; `explain` may also want a topic of its own for the review
side of the flow, if the sections turn out to need more than a template's
comments to explain. No new command: `nokori create review <slug>` is the
whole entry point, on the same reasoning as the other kinds.

## Alternatives

**Review in a pull request, where the change already is.** It is where the
diff is, it is where the author and the reviewer already meet, and it costs
no new kind. It loses less than it first looks: what the backlog is for is
the reasoning, and a review comment is reasoning. What it does not have is a
place in the flow -- a review that opened a question nobody answered leaves
the pull request and is gone, while an item is closed with an `## Outcome`
that says how it was answered.

**`feedback` carries it.** The two are close enough that a paragraph in
`explain kinds` could say when the subject is a change rather than the
program. It loses on the form: feedback's section is deliberately shapeless,
which is what lets a person write it in their own words, and a review is
written by somebody who was asked to look and is expected to bring back an
answer to a goal. A kind whose whole reason is a shape should not be a kind
whose rule is that there is no shape.

**A `plan` with the review in a step.** The step can be ticked when the
review is done, and the file is already the place for work that spans more
than a sitting. It loses because a plan says what will be done, and a review
says how the asking went: a step whose body is the answer is a kind with a
heading the wrong way round. More than that, a plan has no room for the
question that waits on somebody else and changes when the answer arrives,
which is the part of a review that matters most.

## Open questions

None. The sections are the shape this RFC argues for, and everything else
about a review is what any other item already does.

## Outcome

Accepted. `nokori create review <slug>` writes a `review` item from a template
of `Target`, `Goal`, `Participants`, and `Discussion`; `check`, `close`, and
the link rules were left as they were. The change landed as `767281e`,
`bfc1cff`, and `dd82ef7`, merged in `f93e2dd`.

The sections are as argued, with one addition: `Participants` was not in the
sections the RFC listed. `Discussion` puts a name on every entry, and the
names have nowhere to be explained without it. The section is optional, since
a review with one voice has nothing to explain, and a person who takes two
parts gets two lines rather than one line with two roles in it.

One thing the RFC did not foresee: a `review` is neither work nor a proposal,
so the definition of an item in `explain overview` had to be widened to "a
record of work or of what somebody said about it". `explain flow` also gained
the four places where a review differs from the kinds it already described,
the largest being that a review and its change have lives neither of which
contains the other.

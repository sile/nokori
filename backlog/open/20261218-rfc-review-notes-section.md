# RFC: a review keeps its progress as a list of boxes

## Summary

A `review` gains two sections: an optional `## Background` (why the change
exists, as the reviewer had it), and a `## Progress` list of checkboxes saying
what the reviewer has done so far and how far the review has got -- including
whether the reviewer is done while the item waits for others.

`Progress` is a list and not prose under headings because prose has to be
classified by the writer: a paragraph that is "a note" or "a status" is the
writer's call, made after it was written. A box says where it stands, and a box
is ticked when it is done, which is a fact rather than a wording. The order is
the reviewer's, not the template's: a review has no fixed order to do its work
in, so the boxes are as many and as ordered as the review's work is, and a
review with one thing to do has one box. The work is not only reading: a
review also runs the change, checks a path by hand, follows a call to its
caller.

With a place for that material, `## Discussion` goes back to holding only the
exchange -- numbered questions with the answers under them -- and `## Target`
stops absorbing what is not the target. `Background` is optional for the same
reason `Notes` on a `plan` is: most reviews do not need one. `Progress` is not
optional in the same sense -- it is what a review is in the middle of -- but it
may be a single box.

The change is to the template and to the line in `nokori explain kinds` that
lists a `review`'s sections. `check` and `close` do not change.

## Motivation

A reviewer writes down a good deal that is not part of the exchange and has
nowhere to put it. The report that prompted this RFC puts it as a list:

- background from a chat discussion that explains why the change exists,
  copied in so the reviewer can understand it;
- a reading order for the files, left as a memo because the reviewer stopped
  halfway and will pick it up later;
- what the reviewer has run and checked so far, done or still to do;
- an analysis the reviewer did to answer their own question and decided not
  to post;
- a record that the reviewer approved but is keeping the item open until
  other reviewers finish.

The last is not about the reading; it is the one thing here with an obvious
form -- a box ticked when the reviewer is done and the review is waiting on
someone else.

None of these is a question to anyone. What the `review` template offers for
material that is not asked of the author is one rule: there is no note that
stands on its own -- a remark that needs no answer is a question the reviewer
asked themselves, written the same way as any other and answered by the
reviewer. So a reviewer following the template labels the reading order
`### Q1` and answers it alone, and the file now has a question that asked the
author nothing. `Discussion` is what the reviewer opens to see where the
review stands, and a `Q1` that is not a question is what makes that reading
harder. `Target` has started to absorb the same material -- background,
measurements -- and has grown past "what is being reviewed".

The report itself is
[20261218-feedback-114112.md](../closed/20261218-feedback-114112.md).

`Notes` is not a new name, and the other kinds do not agree on it either. A
`bug` lists `Notes` among its sections without calling it optional, though
its template says to delete the section when there is nothing to add; a `plan`
lists `Notes (optional)`. Neither wording was ever argued, and the difference
says what each is for: a bug's `Notes` helps the fix and belongs in the report,
a plan's is an addition to the steps and is left out of most plans. A review
no more than a plan writes it every time. The `Sections:` lines are not made
to agree here; if they are ever made to, that is a question about the kinds.

## Design

**Two sections the template carries.** `templates/item_review.md` gains two:
`## Background`, optional, with a `NOKORI_TODO:` comment the writer deletes
once it says what it should, or deletes the whole section with; and `##
Progress`, a list of boxes that is there from the start, because a review with
no boxes reads as one that has not started. They sit between `Participants`
and `Discussion`, in that order. `check` does not ask for either.

**Where they sit.** Between `Participants` and `Discussion`. The file is read
as what is being reviewed (`Target`), what for (`Goal`), who is there
(`Participants`), what the reviewer brings to it (`Background`, `Progress`),
and then the exchange itself (`Discussion`). A plan puts `Notes` last because
the steps are read in order and the notes qualify them before the close; a
review's `Background` answers what the questions below depend on -- why the
change exists -- and is read better before them. `Progress` is short and is
where the reviewer is, so it is read before the exchange too.

**`Target` and `Background`, split by what and not why.** The line between
them is the one the template's `Target` comment already draws, made explicit:
`Target` says what the change is -- the link, the diff, what is out of scope
-- and a review that describes it in a sentence puts that sentence in
`Target`. `Background` says why the change exists and what a reader needs to
follow the questions: the chat that asked for it, the issue, the log, the
measurement, the paragraph from the code around it. A fact about the change
itself is `Target`; anything the reviewer had to gather to understand it is
`Background`.

This is a hypothesis, not a measured rule: the line is the one the `review`
template's `Target` comment draws today, and whether a writer can put a
sentence on one side without thinking is what the first reviews using it will
say. That is a feedback after the template has been used, not a reason to
drop the section now.

**`Progress` is a list, not a heading per case.** The review is the one kind
that knows its material before writing, so a heading per case was tried:
`Reading notes` for the reading order and what was checked, `Status` for the
reviewer being done while others are not. They were dropped because the order
the reviewer works in is not known until it is done, and a heading per case is
one more thing for the writer to decide before writing a line. A box says it
without a heading:

- [ ] Read the parser changes first; the call sites after.
- [x] Checked the error paths; a missing argument is a type error at the call.
- [x] Ran the binary; the second subcommand still exits 0 with no input.
- [ ] Reviewer's part done; waiting for the second reviewer.

A plan's `Steps` are the same list used differently. A plan's step is done when
the doer says so, and the doer is the plan's writer, and the order is the plan.
A review's work has no fixed order -- the reviewer reads what they need to, in
the order they need to, and runs what they need to -- so the order the boxes
appear in says nothing more than the order they were written. A box is still
worth it: it is ticked when that part of the work is done, and the last box is
the review's own progress, which is what `Status` was for. "Waiting for the
second reviewer" is a box, not a section.

**What belongs in `Progress`, and what does not.** A box says something about
the work: what was read, what was checked, what was run, how far the review
has got. What the reviewer decided, and what they will not say, is not the
work and is in `Discussion` -- see below. A box is one line and ticked or not;
prose under it is what the comments say to put in a note, and there is no
note.

A reviewer does not have to decide whether a paragraph is a note or a question:
it is `Background`, or a box in `Progress`, or it is not a note and is a remark
the author could answer, said to the author. The test is then "is this a box,
or a question", not "weigh the sentence".

**What does not.** Anything that asks the author something goes in
`Discussion` as a `Q<n>`. A question the reviewer asked themselves and answered
for the record goes there too if the author could answer it. A remark the
reviewer decided not to make goes there as well, with the decision as its
answer: whether to ask is a decision about that question, and the question and
the decision about it belong in one place. Saying nothing, with nothing said
about why, is not a note either. The report's own boundary stands: notes are
not addressed to anyone, a question is -- and a remark not made is a question
that was not asked.

**Nothing in the tool reads it.** Neither section is one `check` or `close`
treats specially: `Progress` is not `Steps` to any command, its boxes are not
counted, and `Background` has a marker like any other section. `explain kinds`
lists them: `Sections: Target, Goal, Participants (optional), Background
(optional), Progress, Discussion`.

**The warning stays in the template.** `## Discussion`'s comment keeps the
paragraph saying there is no note that stands on its own, with one sentence
added to say where the reviewer's own context then goes: into `Background` or
onto a box in `Progress`. The rule is about the exchange, and its reason -- a
remark someone else may answer belongs in the part of the file someone else
reads -- is the reason the section beside it exists.

**The cost, named.** A list of boxes can become a place where anything goes --
the report's own doubt, and one box can say anything. What the list does is
take away the default: material that is not about the work has no box to go
on, and the nearest place is `Discussion`, which is where it belongs if the
author could answer it. That is the gain the RFC asks for, not a guarantee.

**The shapes are the report's, not a new split.** The report's own cases are
the background, the reading order, the approval held open, and the analysis
not posted. The background is `Background`; the reading order and the approval
held open are boxes in `Progress`; the analysis is a question, and the decision
not to post it is its answer, in `Discussion`. The report asked for one
`Notes`; the RFC's addition is that the work is a list of boxes rather than
prose under headings.

**The cost, the other way.** A review that read one file writes a checkbox
where a line would do, so `Progress` on a small review reads as a form. That is
weighed against the review the report describes, where the work has several
parts and no order the template could know, and against the alternatives
below, where one `Notes` says what each paragraph is in the writer's own
words.

## Alternatives

**Keep the template as it is, and write notes as questions to oneself.** This
is the contract today, and the `review` template states it. It loses because
the people the template is written for have already stopped following it --
the report describes the reviewer's own files, where the exception is the
rule. A contract that a careful writer breaks to stay readable is one to
change.

**Let a `Discussion` entry stand alone, without a question.** Every remark,
including the reviewer's own, would be a `Discussion` entry. It loses because
`Discussion` is the part of the review the reviewer reads to see where it
stands, and an entry that is not a question there is read as one. The
numbering is also in the contract -- `Q1` is a name that can be used elsewhere
-- and counting notes among the questions makes the number unreliable.

**Drop the section, and let `Target` carry it.** This is what reviewers do
when the template offers no place. It loses because `Target` answers "what is
being reviewed, and how much of it", and its length is then the reviewer's
notes rather than the target's scope.

**One `Notes` section, with a heading per paragraph.** The report's `## Notes`,
with `**Background**`, `**Checked**`, `**Will not comment**` as paragraphs under
it. It loses because the headings become the writer's own wording, so "read the
heading" is no longer a test a reader can apply without opening something
else, and `explain kinds` cannot show what is in the section; a reader of
another person's review has to learn their labels again.

**One `Notes` section, with the paragraphs in order.** Plain prose the
reviewer orders as they like. It loses for the same reason plus one: nothing
in the template says a paragraph is missing, so the section that holds
anything tends to hold whatever came last.

**One `Notes` section, and the template tells the writer how to classify.**
The report's shape, with a comment that says which case goes where. It loses
because the classification is then the writer's to apply to prose already
written: a paragraph that fits two cases or none is read again and moved, and
the heading the reader sees is a choice rather than a fact. A heading says the
same thing the comment would have said, without the writer having to be told.

**A heading per case for the work: `Reading notes` and `Status`.** The
version this RFC first took. It loses because the order the reviewer works in
is not known until it is done, so the headings are a classification the writer
makes after writing rather than a form filled in before. A list of boxes asks
for the same thing without a heading to choose.

**Call the list `Reading` and keep it to reading.** The report's cases are
mostly reading, and "reading" says more than "progress". It loses because a
review also runs the change and checks a path by hand; a box saying that the
binary was run is not a reading, and a section named `Reading` with it in is a
name that lies.

**Make `Background` required.** A review with questions and no background is
the common case, and the plan template already treats its `Notes` as optional;
making `Background` required would have a writer write "none" to satisfy a
heading. `Progress` is not marked optional, but it can be one box: what makes it
not optional is that a review is what is left of it.

**Put them after `Discussion`, as in a `plan`.** It is symmetric with the one
other template that has notes, and a reader who knows a plan finds them where
they expect to. It loses because the plan's `Notes` follows the steps and
speaks to them, while a review's `Background` answers what the exchange is
about and is read better before it. `Progress` could go either side; it goes
with `Background`.

**A kind of its own for the notes.** The report's material could be made
first class -- a `review`-notes kind with its own name, so that `tree` and
`forest` show it. It loses because the material is part of one review and has
no life apart from it: a note is read in the review it was kept for, and a
kind is a shape that stands alone.

## Open questions

- *Do the two sections belong before `Discussion` or after it?* The design
  says before, and the alternative above says why not after. To be settled by
  a writer using the template for a review with both.
- *Is `Progress` a list at all, or one `Notes`?* The list is the RFC's answer
  to the doubt that a section holds anything. Whether a review's work has
  boxes the way a plan has steps is what the next few reviews say; a review
  with one box would say no.
- *Is `Progress` required when it may be one box?* A review that read one file
  has one box. Leaving it out is what the report did, and what it wants to
  stop doing.
- *What separates a note from a question the reviewer asked themselves?* The
  report's own doubt. The design draws the line at "addressed to someone": a
  question is addressed and goes in `Discussion`, a note is not and is
  `Background` or a box in `Progress`. To be checked against the next few
  review items written here.
- *Is there a goal a reviewer has, or only the change's goal?* The `review`
  template treats `Goal` as the one thing that does not change, and says a
  review whose goal has to change is a new review. But a review's purpose is to
  deepen understanding of the change through the exchange, and what the
  reviewer is looking at and what the review is for can change as the exchange
  goes on; a review with a fixed, specific goal -- "check it does not `panic` on
  empty input" -- is close to a `plan`, where the goal was settled before the
  work. Whether `Goal` on a `review` should be written by the reviewer at all,
  and whether it stays put, is a doubt to settle apart from this RFC: it is
  about the contract of `Goal`, not about where the reviewer's context goes.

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

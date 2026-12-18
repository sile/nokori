# RFC: a review keeps the reviewer's own context under headings of its own

## Summary

A `review` gains four optional sections, each a kind of material the reviewer
keeps for themselves rather than says to the author: `## Background` (why the
change exists), `## Reading notes` (a reading order, what was checked, where
the review stopped), `## Withheld` (a remark decided against, and why), and
`## Status` (the reviewer is done, the item stays open until others finish).

They are four rather than one `Notes` because a review knows its material in
advance: each heading names a case, so the writer's choice of heading is the
classification and no paragraph is a note by default.

With a place for that material, `## Discussion` goes back to holding only the
exchange -- numbered questions with the answers under them -- and `## Target`
stops absorbing what is not the target. Each section is optional for the same
reason `Notes` on a `plan` is: most reviews do not use all of them.

The change is to the template and to the line in `nokori explain kinds` that
lists a `review`'s sections. `check` and `close` do not change.

## Motivation

A reviewer writes down a good deal that is not part of the exchange and has
nowhere to put it. The report that prompted this RFC puts it as a list:

- background from a chat discussion that explains why the change exists,
  copied in so the reviewer can understand it;
- a reading order for the files, left as a memo because the reviewer stopped
  halfway and will pick it up later;
- an analysis the reviewer did to answer their own question and decided not
  to post;
- a record that the reviewer approved but is keeping the item open until
  other reviewers finish.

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

**Four sections the template carries.** `templates/item_review.md` gains the
four sections above, each marked optional the way the `plan` template marks
its `Notes`: a `NOKORI_TODO:` comment saying what belongs there, which the
writer deletes once it says what it should, or deletes the whole section
with, when there is nothing to add. They sit together between `Participants`
and `Discussion`, in the order the list above gives.

**Where they sit.** Between `Participants` and `Discussion`. The file is read
top to bottom as what is being reviewed (`Target`), what for (`Goal`), who is
there (`Participants`), what the reviewer brings to it (`Background`,
`Reading notes`, `Withheld`, `Status`), and then the exchange itself
(`Discussion`). A plan puts `Notes` last because the steps are read in order
and the notes qualify them before the close; a review's notes are the
reviewer's context for the questions, and they are read better before the
questions than after.

**A heading per case.** The review is the one kind that knows, before writing,
what its notes are for. A reviewer reads a change in this order: the change
came with a reason, then the reviewer reads it in some order and decides what
to say, and only then is the author told anything. So the notes are four
sections, one per stage:

- `## Background` -- why the change exists, as the reviewer had it (a chat
  discussion, a design note), copied in to read the change against. `Target`
  names the change; this says what it was made for.
- `## Reading notes` -- the reading order, what was checked and found fine,
  where the review stopped. Written while reading and picked up later.
- `## Withheld` -- a remark the reviewer decided not to make, and why: it is
  not a bug, it is out of scope, the author has enough on their hands.
- `## Status` -- a record that the reviewer is done and the item stays open
  until others finish; a record, not a question.

A reviewer does not have to decide whether a paragraph is a note or a question:
the paragraph either fits one of the four or it does not, and one that does not
is a remark the author could answer, said to the author. The test the template
asks for is then "read the heading", not "weigh the sentence".

**What does not.** Anything that asks the author something goes in
`Discussion` as a `Q<n>`. A question the reviewer asked themselves and answered
for the record goes there too if the author could answer it; if the author
could not, or the reviewer would not post it, its place is `Withheld` or a
reading note -- either way, not a question. The boundary is the report's own:
notes are not addressed to anyone, a question is.

**Nothing in the tool reads it.** The sections are not sections `check` or
`close` treats specially: no marker is exempt, nothing is counted, and any of
them may be left out. A review with none of them is a valid review, as a plan
without `Notes` is a valid plan. `explain kinds` lists them: `Sections:
Target, Goal, Participants (optional), Background (optional), Reading notes
(optional), Withheld (optional), Status (optional), Discussion`.

**The warning stays in the template.** `## Discussion`'s comment keeps the
paragraph saying there is no note that stands on its own, with one sentence
added to say where the reviewer's own context then goes. The rule is about
the exchange, and its reason -- a remark someone else may answer belongs in
the part of the file someone else reads -- is the reason the sections beside it
exist.

**The cost, named.** A section to put anything in can become a place where
anything goes -- the report's own doubt. Four headings do not forbid it, since
a writer who wants to write anything under a heading can. What they do is take
away the default: material that fits none of them has no obvious place, and
the nearest one is `Discussion`, which is where it belongs if the author could
answer it. That is the gain the RFC asks for, not a guarantee.

**The headings are the report's, not a new split.** The first two and the
fourth are the report's own cases. The report also has "an analysis I did to
answer my own question that I decided not to post", which is `Withheld` when
the reason was not to post it and `Reading notes` when it was simply worked
through. The report asked for one `Notes`; the four are the RFC's own
addition, on the grounds that headings take away the default the report
doubted.

**The cost, the other way.** Four optional sections are four headings to skip
in a review that uses one of them, and the template is longer. A review with
one note has to pick a heading for it before writing a line. That is weighed
against the review the report describes, where the items use more than one
case, and against the alternatives below, where one `Notes` says what each
paragraph is in the writer's own words.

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
The report's shape, with a comment that says which of the four cases goes
where. It loses because the classification is then the writer's to apply to
prose already written: a paragraph that fits two cases or none is read again
and moved, and the heading the reader sees is a choice rather than a fact. A
heading says the same thing the comment would have said, without the writer
having to be told.

**Make any of them required.** A review with questions and none of the four is
the common case, and the plan template already treats its `Notes` as optional;
making any of them required would have a writer write "none" to satisfy a
heading.

**Put them after `Discussion`, as in a `plan`.** It is symmetric with the one
other template that has notes, and a reader who knows a plan finds them where
they expect to. It loses because the plan's `Notes` follows the steps and
speaks to them, while a review's notes precede the exchange they were for.

**A kind of its own for the notes.** The report's material could be made
first class -- a `review`-notes kind with its own name, so that `tree` and
`forest` show it. It loses because the material is part of one review and has
no life apart from it: a note is read in the review it was kept for, and a
kind is a shape that stands alone.

## Open questions

- *Do the notes belong before `Discussion` or after it?* The design says
  before, and the alternative above says why not after. To be settled by a
  writer using the template for a review with both.
- *Do four headings hold, or do they fold back?* The doubt the report raises
  is answered by headings rather than by a rule; whether they keep answering
  it is what the next few reviews say. A heading that is never used is a
  heading that is not there, and one `Notes` is where the rest go if that
  happens.
- *Is `Status` a section at all?* The item already says, by being in
  `backlog/open/`, that it is open; `Status` says why it is open when the
  reviewer has nothing left to ask. Read alone it says nothing, and a reader
  who is not the reviewer may read it as the review being paused.
- *What separates a note from a question the reviewer asked themselves?* The
  report's own doubt. The design draws the line at "addressed to someone": a
  question is addressed and goes in `Discussion`, a note is not and goes under
  one of the four headings. To be checked against the next few review items
  written here.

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

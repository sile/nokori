# RFC: a review has an optional Notes section for the reviewer's own context

## Summary

A `review` gains an optional `## Notes` section, for what the reviewer keeps
for themselves rather than says to the author: background the change came
from, a reading order, what was checked and found fine, a decision not to
comment, a plan for resuming.

With a place for that material, `## Discussion` goes back to holding only the
exchange -- numbered questions with the answers under them -- and `## Target`
stops absorbing what is not the target. The section is optional for the same
reason `Notes` on a `plan` is: most reviews do not need one.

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

## Design

**A section the template carries.** `templates/item_review.md` gains a
`## Notes` section, marked optional the way the `plan` template marks its
`Notes`: a `NOKORI_TODO:` comment saying what belongs there, which the writer
deletes once it says what it should, or deletes the whole section with, when
there is nothing to add. `explain kinds` lists it: `Sections: Target, Goal,
Participants (optional), Notes (optional), Discussion`.

**Where it sits.** Between `Participants` and `Discussion`. The file is read
top to bottom as what is being reviewed (`Target`), what for (`Goal`), who is
there (`Participants`), what the reviewer brings to it (`Notes`), and then the
exchange itself (`Discussion`). A plan puts `Notes` last because the steps are
read in order and the notes qualify them before the close; a review's `Notes`
are the reviewer's context for the questions, and they are read better before
the questions than after.

**What belongs there.** Context for the reviewer's own reading: background, a
reading order, what was checked, a decision not to comment, where the review
stopped. It is the reviewer's own text, not addressed to anyone, so no entry
has a name attached the way an entry in `Discussion` does.

**What does not.** Anything that asks the author something, and anything the
reviewer asks themselves and answers for the record, goes in `Discussion` as a
`Q<n>`: a question surfaced in the exchange is one the author can answer, and
the template's advice to write it that way has not changed. The boundary is
the one the report draws: notes are not addressed to anyone, a question is.

**Nothing in the tool reads it.** `Notes` is not a section `check` or `close`
treats specially: no marker is exempt, nothing is counted, and the section may
be left out. An item without it is a valid review, as a plan without `Notes`
is a valid plan.

**The warning stays in the template.** `## Discussion`'s comment keeps the
paragraph saying there is no note that stands on its own, with one sentence
added to say where the reviewer's own context then goes. The rule is about
the exchange, and its reason -- a remark someone else may answer belongs in
the part of the file someone else reads -- is the reason the section beside it
exists.

**Wording of the section.** What the template's comment asks for is the test:
a reviewer who reads it should know, without opening a closed item, whether a
given paragraph goes in `Notes` or in `Discussion`. The `Notes` comment names
the four cases above and says that a question is not one of them.

**The cost, named.** A section to put anything in can become a place where
anything goes. That is the doubt the report raises about its own request, and
the template answers it in the same place: `Notes` is for context the reviewer
keeps, and material that asks for an answer goes in `Discussion`. The RFC
proposes nothing the tool enforces about it, because no command reads section
contents and the section is the writer's.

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

**Make `Notes` required.** A review with questions and no notes is the common
case, and the plan template already treats its `Notes` as optional; making the
review's required would have a writer write "none" to satisfy a heading.

**Put `Notes` after `Discussion`, as in a `plan`.** It is symmetric with the
one other template that has `Notes`, and a reader who knows a plan finds it
where they expect it. It loses because the plan's `Notes` follows the steps
and speaks to them, while the review's notes precede the exchange they were
for.

**A kind of its own for the notes.** The report's material could be made
first class -- a `review`-notes kind with its own name, so that `tree` and
`forest` show it. It loses because the material is part of one review and has
no life apart from it: a note is read in the review it was kept for, and a
kind is a shape that stands alone.

## Open questions

- *Does `Notes` belong before `Discussion` or after it?* The design says
  before, and the alternative above says why not after. To be settled by a
  writer using the template for a review with both.
- *What separates a note from a question the reviewer asked themselves?* The
  report's own doubt. The design draws the line at "addressed to someone": a
  question is addressed and goes in `Discussion`, a note is not and stays in
  `Notes`. To be checked against the next few review items written here.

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

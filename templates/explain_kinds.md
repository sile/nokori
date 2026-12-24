rfc
===

A proposal for a different contract: something should be decided, and the
RFC says what, why, and what was considered instead.

Write one when the answer is not yet a matter of course -- when a reader could
reasonably want something else. If the Summary still has to explain the
problem rather than the change, that is a `bug` with a note about the fix.

Sections: Summary, Motivation, Design, Alternatives, Open questions.

An RFC that is turned down is closed with the reason in `## Outcome`. One that
is accepted stays open until the change it names has landed, even though the
decision is settled: the proposal is still read against the code while the
work is done, and a closed file is never edited. Its `## Outcome` names the
change that implemented it.


bug
===

A report that today's behavior breaks its own documented contract. Not a
proposal: what should happen is already written down somewhere, and the item
points at the contradiction.

Write one when something is wrong in a way that people will hit again. A
mistake made once and fixed on the spot is a commit, not an item.

Sections: Summary, Reproduction, Observed behavior, Expected behavior, Notes.

A `bug` is closed when it is settled, which is not the same as when it is
fixed: one that turns out not to be a bug is closed with the reason in
`## Outcome`. One that cannot be fixed for now stays open, with the reason in
the body.


plan
====

A plan for work whose worth is already settled: what to do, in what order, and
how far it has got. The order and the progress are the point; the question of
whether to do it should have been answered before the file was created.

Write one when the work spans several items, when one piece has to wait for
another, when it will be picked up and put down more than once, or when it is
large enough that losing track of the steps is a real risk.

It is also where implementation detail too small for an RFC goes, so that the
RFC can stay a proposal about shape.

Work done to answer a question by trying something is a plan as well: the
first step is the experiment, and the Outcome records what was learned,
whether the steps ran or the answer was no.

Sections: Goal, Steps, Notes (optional).

A plan is closed when its steps are done, or when it is decided that they will
not be -- a plan whose steps were decided against is closed with the reason in
`## Outcome`. Stopping part way and resuming later is not a close: the
unchecked steps say where the work stopped, so the plan stays in
`backlog/open/`. A plan is carried out over more than one branch, so no branch
carries the file and none ticks it; the box is ticked in a commit of its own.


feedback
========

What someone using the program thinks, kept from where they met it: something
that got in the way, something that worked well, a doubt, a question. The
file holds the reason as the person has it, because the reason is the part a
reader in the repository cannot reconstruct.

Write one when the thought should stay in the words of the person who has it.
A request that a maintainer would have filed as a `bug` or an `rfc` in their
own voice is still feedback when the reason for it is the part worth keeping
-- what got in the way, from the side it got in the way of. It is not a rule
about who opens the file: a maintainer may open one on behalf of a user, and a
user may open a `bug` or an `rfc`.

The difference from `bug` is not that nothing is wrong -- `bug` is for one
kind of thought, and feedback is open to the rest. A `bug` says the program
did something other than what it says it does, and the report is checked by
reproducing it. Feedback says what the program does, and what the person
thought of it. Nothing is reproduced, so the response is to change what the
program does, or to decline and say why.

An idea not yet worth doing is an ordinary item that happens to be idle, and
it closes like any other. A `feedback` closes on the decision made about it
rather than on work done, and either way the decision is written in
`## Outcome`.

A `feedback` is usually written with `nokori feedback`, which takes the words
from the person who said them and writes the item into the repository they
belong to. `nokori create feedback` is the other way in, and it keeps the
title line the template has: it is run by somebody who already knows what the
item is about, while `nokori feedback` has only the words and starts the file
with them. The reporter's side of that command -- where the words come from,
what the run writes -- is `nokori explain feedback`.

Sections: Feedback.


review
======

What a reviewer has to say about one change before it lands, kept as the
exchange it was: numbered questions with the answers under them.

Write one when the review is worth more than a comment on the change: when a
question has to be asked and answered, when the answer changes what the next
question is, or when a review that found nothing is itself worth recording. A
review that says "looks fine" and ends there is a comment on the pull request.

The difference from `feedback` is how it moves. Both are written by somebody
other than whoever did the work, and both keep the reason rather than the
decision. Feedback is what one person saw, written once and answered once in
its Outcome. A review is the exchange itself: it grows as answers arrive, and
it has not finished until the other person has.

The difference from `plan` is the same thing from the other side. A plan's
steps are ordered by whoever wrote them and ticked by that person; a review's
questions are answered by somebody else, and the answer comes when it comes.

Sections: Target, Participants (optional), Background (optional), Progress (optional), Discussion.

`Participants` names the people whose names appear on the entries, and it is
where a name is added when somebody new joins: a review is often written by
more than one voice, and a name on an entry is only worth writing if the file
says who that is.

A review and the change it reviews have lives of their own: either may settle
first, and the rule about citing a closed item is the same here as anywhere
else. Run `nokori explain references` for that rule.

A review is closed when its questions have been answered, or when the answer
turned out to be that nobody was going to answer them. That is usually before
the change it reviews lands, and a review that closed while the change was
still open is an ordinary case, not a broken one.


Choosing between the kinds
==========================

`rfc` and `bug` are the decisions: one says what the contract should become,
the other says the contract is already broken. `plan` and `review` are the
work: one is done by the person who wrote it, the other by somebody asked to
look at it. `feedback` is the reason, kept until a decision is made about it,
and it is closed by that decision rather than by work.

Choosing between `rfc` and `bug` is a question about the answer: is what
should happen already written down (a `bug`), or is it the thing being decided
(an `rfc`)?

Choosing `plan` is a different question, about the shape of the work rather
than its subject: a change small enough to finish in one sitting is an `rfc`
or a `bug` whose fix is a commit. When the work outgrows that, the plan is
written, and it may cite the `rfc` it carries out or stand on its own.

`feedback` is chosen by where the complaint is written from, not by what
should happen: it is the file for the reason, kept from the side that met it.
When the same request is filed as an `rfc`, the reason is summarized in the
Motivation by whoever argues for the change; when it is filed as feedback,
the reason is the file, and the proposal, if there is one, comes later and
cites it.

`review` is chosen by what is being said and to whom: it is about one change,
and it is said to the person making that change, as a question that expects an
answer. A remark about the program, said to nobody in particular, is feedback;
a piece of work whose steps are the writer's own is a plan.

Every kind is closed the same way, and the kind does not change while the item
is open. If the kind was wrong, the file is deleted and created again.

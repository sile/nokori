`nokori` is a way to keep a backlog in markdown files. This topic says what
that is and what it does not do, so that the rules in `kinds`, `flow`, and
`references` arrive as consequences rather than as a list to memorize.


What the backlog is
===================

The backlog is ordinary directories and ordinary markdown files: `backlog/`,
`backlog/open/`, `backlog/closed/`, and a file per item. There is no index, no
hidden file, and nothing that can only be read through this tool. Anything in
`backlog/` can be edited, moved, or deleted by hand, and doing so works around
nothing -- those are the same files this tool reads and writes.

`nokori init` writes the three READMEs and nothing else. `create` writes a
template, `check` reads one back and says what is still unwritten outside the
section the close writes, and `close` moves a file. Every other way of using a backlog -- a manager's list, a review
queue, a filter over the open items -- is reading the files yourself, which is
what the tool is doing too.


What the tool is for
====================

It is not there to enforce the flow, and it cannot: there is hardly any check
that could fail. What it offers is one way to keep a backlog, written down as
a flow of commands, and the rules are recommendations that the user follows on
their own responsibility -- the same deal as git-flow, where the flow is a
convention and the tool only makes it convenient.

It exists as a program rather than as a page of prose so that the flow can be
walked without knowing it in advance. Every command says what to do next, so
`nokori --help`, then `nokori init`, then `nokori create` each lead on to the
following step, and the shape is learned by running them in order.


What an item is
===============

An item is a record of work or of what somebody said about it -- a review of
a change, a report of a bug, a complaint about the program -- and never a
specification. The authoritative specification is the code and `README.md`
of the crate; those must make sense without the backlog. The rule is one-way:
an item may cite `src/` and `README.md`, but neither of them may point back
at an item.

The reason is what a backlog is. It says what is being considered, what was
turned down and why, and who said what -- the work's own record, written for
the people doing the work and not for a reader outside it. A backlog that sits
next to the code sits there because that is convenient while the work goes on,
not because it belongs with the code: the two may be split later, and the code
may be published while the backlog is not. Where the two are apart the reason
is plain, and it is no weaker where they are together.

So the code has to answer the questions about itself. A `TODO` that would have
pointed at an item says the same thing as a sentence and leaves the reasoning
in the item, and a commit message and a pull request do the same, since both
are read by somebody who has the code and not the backlog.

Nothing here depends on the two sitting under one root. Where the backlog is a
repository of its own, the code still may not point at it, and for the same
reason: the person reading the code may not be able to open the file. A
backlog kept next to the code is put there for the work's sake, not because
the code may reach into it.


When an item closes
===================

An item is closed when it is settled, not when the work is finished. A `bug`
that turns out not to be a bug, an `rfc` that is turned down, and a `plan`
whose steps were decided against are all closed, with the reason in
`## Outcome`. So is a `review` whose questions have been answered, or whose
answer turned out to be that nobody was going to answer them.

An `rfc` that is accepted is the case those examples do not cover, and it
stays open until the change it names has landed. The decision is settled when
the RFC is accepted, so it could be argued that the file is ready to close
then. It is not, because an accepted RFC is still being read against the code
while the work is carried out: a detail of the design often turns out wrong,
and sometimes the whole change is dropped. Each of those is an edit to the
proposal, and a closed file is never edited. So the RFC closes when the
implementation lands, and its `## Outcome` names the change that implemented
it.

An item and the work are two things, and they are committed apart. The item
is what the work came from, which the person doing the work needs and the
reviewer does not, and the two are read differently and at different times.
Put in the same diff, the item is noise in the review and the code is noise
in the record. So an RFC is not carried in the pull request that brings in
its change: the RFC is in `backlog/open/` while the work is done, and in the
branch the work is on, but not in the diff the request brings in. A `review`
is written about a change rather than being one, so it is not in that diff
either: the review goes in on its own, as any item does, and the pull request
it is about does not carry the file.

Committing the two together is a concession to the arrangement, not the rule.
A project that works on the default branch alone, without branches or pull
requests, has nowhere else for an item to go, and there the two share a
commit. Even then the line is worth keeping in mind: what a reviewer is
reading is the change, and the item is there because the two cannot be
separated, not because it belongs in the change.

A `plan` is the harder case, because it is carried out over more branches
than one. A branch takes a step, or a few steps, or a part of one, and the
plan is bigger than any branch that serves it: the branch knows what it
changed, not whether the step is finished. So no branch carries the plan, and
no branch ticks it. The file goes in on its own as any item does, and the box
is ticked where the plan is, in a commit that is not the change. When that
commit is made is the project's arrangement to make, not something this flow
can know.

Closing after the merge is the same idea from the other side. An accepted
RFC is closed once the request carrying its change has merged, so that the
`## Outcome` names a commit that exists to be named. Which branch the item is
kept on is the project's own choice, here as everywhere else.

Nothing here is a rule `close` enforces. It reads the file, not whether the
change it names has landed, so an accepted RFC closed ahead of its
implementation is refused only if the file itself is unfinished -- an empty
`## Outcome`, or a link that the move would break. What keeps such an RFC open
is the habit this section describes, and the reason for it: a design that is
edited after it closed leaves a record that says something no longer true.

A `review` is the other way round. An RFC is written before its change and
stays open until the change lands; a review is written while the change is in
front of the reviewer, and what it has to say is finished when the answers
are -- which is usually before the change does. Neither lifespan contains the
other, so either may close first, and the rule for a pair of items holds as it
does anywhere else: whichever closes second links the one that went first. A
review that closed while the change it reviewed was still open is an ordinary
case, not a broken one.


What that asks of the reader
============================

Because nothing is enforced, a rule here is worth following only if its reason
holds for this backlog. The other topics give those reasons, and each is about
a decision that has a cost as well as a benefit:

- `kinds` -- two states rather than four, so that the state is the directory
  and never a field that can disagree with it;
- `flow` -- a closed item rather than an edited one, so that a record means
  what it said when it was settled;
- `references` -- a link rather than a name, so that a citation can be
  followed and breaks visibly when it is wrong.

A rule that is followed without its reason is the one that gets broken the
first time it looks inconvenient, so a reader who finds one of them arbitrary
should read the topic that argues it before deciding to do something else.

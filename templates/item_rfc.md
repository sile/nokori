# RFC: <!-- NOKORI_TODO: one line naming the decision to be made -->

## Summary

<!-- NOKORI_TODO: one paragraph naming the decision, and what it changes if
it is made.

An RFC is a proposal for a different contract, not a report that the current
one is broken: a bug says today's behavior contradicts what is documented,
and an RFC says what the contract should be instead.

By the time the Summary is written it has to say what will be done. If it
still has to explain the problem, that is a bug with a note about the
possible fix, not an RFC.

The item may point at the source code, but the source code never points back.
A backlog is the work's own record and stays out of what is published, so
neither the source code, a commit message, nor a pull request may mention
`backlog/`. The item and the work are two things and are committed apart;
`nokori explain overview` has the reason, and `nokori explain flow` has where
the commit goes, the one case the two share it, and why an accepted RFC
closes after the request carrying its change has merged.

Say what this RFC answers, when it answers something, as a link to that item
(`nokori explain references`). Write it in this item or in the other one -- one
link holds the relation -- and write it before either is closed, since a
closed item may not link an open one. Nothing to answer is a normal item.

Delete this comment once the paragraph is here. -->

## Motivation

<!-- NOKORI_TODO: why the change is worth making, in the present tense.

Say what is wrong today or what cannot be done today -- a concrete case, a
use that the current design rules out, or a cost that keeps being paid.
Prefer an example over an argument: a reader can judge an example and can
only agree or disagree with an argument.

This is the section the proposal is turned down for being weak in, so it is
the one to write carefully. Nothing further down matters if this one does not
say why anybody should care.

When the change answers an item, link that item:
[20261114-feedback-faster-listing](../closed/20261114-feedback-faster-listing.md). Run
`nokori explain references` for the paths and the rule.

Delete this comment once the section is here. -->

## Design

<!-- NOKORI_TODO: what the change is, said precisely enough to build.

Give the shape of the API, the data, or the flow: names, signatures, the
steps in order. What belongs is what a reader could object to; what does not
is the story of arriving at it.

Keep alternatives out of this section. Each one has its own heading below,
where it is argued against rather than listed.

Leave out what is left undecided -- the Open questions section is for that,
and mixing the two makes the reader guess which parts of the design still
move.

Delete this comment once the section is here. -->

## Alternatives

<!-- NOKORI_TODO: the approaches that were considered, and why the design
above is preferred to each.

Write one short paragraph per alternative, naming the alternative first. A
rejected approach that is argued on its own terms is what convinces a reader
that the design was chosen rather than settled on.

Include the one that looks obviously right to somebody who has not thought
about it, since that is the one the reader will think of.

Delete this comment once the section is here, or the whole section if there
really was nothing to weigh. -->

## Open questions

<!-- NOKORI_TODO: what is still undecided, and what would settle each one.

Write it as questions, one per item, with the answer that is expected or the
experiment that would tell. A proposal with no open questions is finished
thinking, not suspicious: say "None" if that is the truth, but say it rather
than deleting the section, so that the reader does not take a missing section
for an unfinished one.

The answers found while the RFC is open are written here, below the
questions, rather than in the Outcome section: they are still part of the proposal,
and the Outcome says whether it was accepted.

Delete this comment once the section is here. -->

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

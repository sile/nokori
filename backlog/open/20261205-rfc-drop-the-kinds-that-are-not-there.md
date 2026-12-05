# RFC: `explain kinds` says the kinds there are and not the ones there are not

## Summary

The section "Kinds that are not there" comes out of `nokori explain kinds`,
and the two explanations in it move into the entry of the kind that would
have had the question. The page then teaches the kinds a writer can choose,
which is the question it is opened with, and stops answering questions no
reader has asked.

## Motivation

The section explains why there is no `spike` kind and no `memo` kind. A
reader who has just installed the tool has never seen either name, so the
section is two paragraphs about concepts the page itself introduces in
order to say they are not there. The page is the answer to "which kind do I
write", and a third of the way into it the reader is told about two kinds
they cannot write.

Neither name is a fact about the tool as it stands. `spike` was a kind and
was taken out; `memo` was never one, and it is on the page because the
section is written as the reasons for the kinds that are absent, and `memo`
is the name that comes up when a note is mentioned. Neither helps choose
between `rfc`, `bug`, `plan`, `feedback`, and `review`.

A reader who arrives with a spike in hand asks a question the page does not
answer today: whether an experiment is a plan. That question belongs where
it is asked, which is the entry for `plan` -- not in a closing section about
names the reader has no reason to try.

## Design

The section comes out of `templates/explain_kinds.md`, and two sentences go
into the entries it mentions:

- `plan` gains a sentence saying that an experiment is a plan whose first
step is the experiment, and that its Outcome records what was learned
whether the steps ran or the answer was no. This is the sentence the page
already has for `spike`, moved to where a writer who is wondering about it
is reading.
- `feedback` gains a sentence saying that an idea not yet worth doing is an
ordinary item that happens to be idle, and that it closes like any other.
This is the half of the `memo` paragraph that answers something; the rest of
it says a note that never closes is still an item, which is the rule about
what an item is rather than about choosing a kind.

Nothing else on the page changes. The entries, the "Choosing between the
kinds" section, and the closing paragraph about a kind not changing while
the item is open all stay as they are.

No command changes, and `KINDS` is untouched: the page was the only place
that named a kind the tool does not have.

## Alternatives

**Keep the section, as the place a name is ruled out.** Its appeal is that
the question "why is there no spike" is answered somewhere rather than
nowhere. It loses because it answers a question the reader has only after
reading the page: the name has to be introduced for the answer to mean
anything, and a reader who does not know the name pays for the introduction.
The rule that keeps a page to what its reader asked for is worth more than
the place to put an answer nobody looked for.

**Keep the section and shorten it to a list of names.** One line -- "there is no
spike and no memo; use a plan or an idle item" -- costs less than
the two paragraphs. It loses on the same point and gains nothing: the reader
still meets two names they have no use for, and the line is short enough to
look like a rule rather than an answer.

**Give `spike` back as a kind.** A spike is a real shape of work, and a name
for it is a name the writer does not have to think up. It loses because the
line between a spike and a plan is drawn afresh every time, before the work
that would tell you which one it was: the kind would be chosen by guessing,
and the guess would have to be revisited after the experiment answered. A
plan whose first step is the experiment says the same thing and does not
have to be classified in advance.

## Open questions

**Is the `feedback` sentence a better fit than the `plan` one?** An idea not
yet worth doing sits in `backlog/open/` without being worked on, which is
what the last paragraph of `flow` already says about an open item. If it
turns out to read as a rule about the backlog rather than about the kind, it
is the sentence to drop, and losing it costs the page less than the section
it replaces.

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

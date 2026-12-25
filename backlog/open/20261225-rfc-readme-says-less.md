# RFC: the READMEs say less and point at the topic that says the rest

## Summary

The four READMEs `nokori` writes -- three by `init`, one by `archive` -- are
cut to what the directory is, and the word that names the thing the backlog
belongs to is changed from "this repository" to "this backlog". A README is
written once and goes on being read in a repository that has since moved on:
the policy it carries cannot follow a change of policy. What it can hold is
the name of the directory and a pointer at the topic that has the rest.

So `open/README.md` and `closed/README.md` stop saying when an item moves and
what closing means -- that is `explain flow` -- and `backlog/README.md` stops
saying that the directory a file is in is its state -- that is `explain flow`
too. Each README keeps one sentence of what the directory holds and one
`nokori explain` pointer, which is what they were meant to be.

Nothing about the flow or the commands changes, and the files written are the
same four.

## Motivation

**The READMEs say policy that `explain` already says, and cannot correct.**
`backlog/open/README.md` says "When it is settled, `nokori close` moves it to
`../closed/`"; `backlog/README.md` says "the directory an item is in is its
state, and the file itself has no status field"; `backlog/closed/README.md`
says what closing means. Each is a statement of how nokori works, and each is
repeated in `explain flow`, which is shipped inside the binary and so is
always the current text. A README is written once by `init`; a repository that
ran it in 0.1.0 still has that text after the policy changes. The text that
cannot be corrected is the one that should say the least.

The repository already has the rule, in the test that guards the READMEs:
"a file `init` writes once cannot follow a change of policy, so the policy
cannot be in it." What is in the READMEs today is the policy that rule was
meant to keep out.

**"This repository" names the wrong thing.** The READMEs say "the work items
of this repository", but the directory is a backlog, and a backlog is not
the same thing as the repository it is kept in: `overview` says the backlog
may be a repository of its own, and the code and the backlog may be split,
or the backlog may be put in a project or a workspace that is not a git
repository at all. nokori reads none of that -- a backlog is a directory with
`backlog/README.md` -- so the word in the README is the one word the tool
does not use. A reader who opens `backlog/README.md` has met the word before
the tool's own vocabulary, and may take "repository" for the work the items
are about.

"Repository" is the right word elsewhere, and stays: `feedback` takes the
path of a repository to write into (`nokori feedback <path>`, "the
repository that owns it"), and `explain feedback` talks about a person outside
the repository. There the word is the place a backlog is kept, which is what
it means there. In the READMEs it is used for the thing the directory is.

## Design

**Each README says what the directory holds, and where the rest is.** One or
two sentences, plus one `nokori explain <topic>` line. No step, no rule about
when an item moves, no statement of what a state means.

**`backlog/README.md`** -- the directory and the tool, and the pointer:

```
# backlog

This directory holds the items of this backlog, managed with
[`nokori`](https://github.com/sile/nokori).

Run `nokori explain overview` to read what a backlog is.
```

**`backlog/open/README.md`** -- the state, and the pointer:

```
# open

The open items.

Run `nokori explain flow` to read how an item is opened and closed.
```

**`backlog/closed/README.md`** -- the state, and the pointer:

```
# closed

The closed items.

Run `nokori explain flow` to read what closing an item means.
```

**`backlog/archive/README.md`** -- the groups, and the pointer:

```
# archive

The closed backlogs that were filed away.

A group is named by the day it was filed, `YYYYMMDD`. `nokori archive` makes
one.

Run `nokori explain references` to read where a link to an item in a group
points.
```

The archive README keeps its sentence naming the group, since a group is a
directory a reader meets by listing `backlog/archive/` and there is no topic
that names it. It drops the sentence about holding what was in `../closed/`
then, which is `explain references`.

**The word is "this backlog".** `backlog/README.md` names the backlog it
holds and drops the word repository. The two state READMEs say "The open
items" and "The closed items" with no holder, so the question does not arise
there, and the archive README drops "of this repository" with the rest of
its longer sentence.

## Alternatives

**Keep "this repository" and only cut the policy sentences.** The smallest
change, and it leaves the word that does not match the tool's vocabulary.
It loses because the word is the first thing a reader sees and the policy is
the second; fixing one while the other stands leaves the README half
describing the directory and half describing the work.

**Keep the policy and only fix the word.** It loses for the reason the rule
about policy exists: a README written once cannot be corrected when the
policy changes, and the text is repeated in `explain flow`, where it can.

**Say "project" or "workspace" instead of "backlog".** Both read fine.
They lose because they add a word the tool does not use anywhere else, to
answer a question the tool does not have -- where the backlog sits is not
something nokori reads.

**Write the READMEs from `explain`.** Generate them from the same text as
the topics, so the two cannot drift. It loses because `explain` is written
for a reader who has a topic printed; a README is the first thing the reader
sees and has to stand on its own, and the policy it would print is the
policy that cannot be corrected.

## Open questions

- **How short is short enough.** The state READMEs above are one sentence
  and a pointer. A reader who opens `backlog/open/README.md` before following
  the pointer knows the directory's name and its state, which is what it
  takes to use it; anything more is the topic's job.
- **Whether `backlog/archive/README.md` should name the group by day.** It is
  the one README that keeps a second sentence, because a reader listing
  `backlog/archive/` sees the group directories with names nothing else
  explains. If `explain references` is judged to cover it, the sentence goes
  and the README is one line.
- **Whether the existing READMEs in a repository are left alone.** They are:
  `init` writes once and refuses to overwrite, and this change is to the
templates. A repository that wants the new text rewrites its READMEs by
  hand, or runs `nokori init` after removing them.

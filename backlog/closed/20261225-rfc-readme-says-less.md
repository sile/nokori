# RFC: the READMEs say less and point at a command's help

## Summary

The three READMEs under the backlog -- `open/`, `closed/`, and `archive/` --
are cut to what the directory is, and the word that names the thing the
backlog belongs to is changed from "this repository" to "this backlog". A
README is written once and goes on being read in a repository that has since
moved on: the policy it carries cannot follow a change of policy. What it can
hold is the name of the directory, how the things in it got there, and the
command that does the work there.

So `open/README.md` and `closed/README.md` stop saying when an item moves and
what closing means, and `archive/README.md` stops saying what a link in a
filed group points at. Each README says what the directory holds and the
command that puts things there, and points at the command's help -- `nokori
create --help`, `nokori close --help`, `nokori archive --help` -- rather than
an `explain` topic. The help lives in the binary, so it is corrected with the
text it describes.

`backlog/README.md` is not part of this change: what it should say is harder
to settle, and it is left as it is for a decision of its own.

Nothing about the flow or the commands changes, and the files written are the
same four.

## Motivation

**The READMEs say policy that `explain` already says, and cannot correct.**
`backlog/open/README.md` says "When it is settled, `nokori close` moves it to
`../closed/`"; `backlog/closed/README.md` says what closing means;
`backlog/archive/README.md` says where a link to an item in a group points.
Each is a statement of how nokori works, and each is repeated in an `explain`
topic (`flow` and `references`), which is shipped inside the binary and so is
always the current text. A README is written once by `init`; a repository that
ran it in 0.1.0 still has that text after the policy changes. The text that
cannot be corrected is the one that should say the least.

The repository already has the rule, in the test that guards the READMEs:
"a file `init` writes once cannot follow a change of policy, so the policy
cannot be in it." What is in the READMEs today is the policy that rule was
meant to keep out.

**An `explain` topic named in a README goes stale with the topics.** The
READMEs point at `nokori explain flow` and `nokori explain references`. A
topic is a name, and the set of topics is not fixed: `overview` was added in
0.1.x, and a topic that is carrying too much is split into two. When that
happens the binary is corrected and a README that names the old topic is not.
The help of a command is corrected with the binary, in the same release, and
so it can be kept true. A README that names a command's `--help` instead of a
topic does not have to change when the topics do.

**A directory's README says how its things got there.** A reader who opens
`backlog/open/README.md` sees files in it and wants to know where they came
from. The directory is not filled by hand: an item is made by `nokori create`
and written by `nokori feedback` when a user reports something. Saying only
what the directory holds leaves that out, and a reader who has a file in
front of them has no way to tell what made it.

**"This repository" names the wrong thing.** The READMEs say "the items of
this repository", but the directory is a backlog, and a backlog is not the
same thing as the repository it is kept in: `overview` says the backlog may
be a repository of its own, and the code and the backlog may be split, or the
backlog may be put in a project or a workspace that is not a git repository
at all. nokori reads none of that -- a backlog is a directory with
`backlog/README.md` -- so the word in the README is the one word the tool
does not use. A reader who opens a README under `backlog/` has met the word
before the tool's own vocabulary, and may take "repository" for the work the
items are about.

"Repository" is the right word elsewhere, and stays: `feedback` takes the
path of a repository to write into (`nokori feedback <path>`, "the
repository that owns it"), and `explain feedback` talks about a person outside
the repository. There the word is the place a backlog is kept, which is what
it means there. In the READMEs it is used for the thing the directory is.

## Design

**Each README says what the directory holds, how the things in it got there,
and where to find out how to do it.** One or two sentences of what the
directory holds and the command that puts things in it, then a
`<command> --help` line for the reader who is about to do that. No step, no
rule about when an item moves, no statement of what a state means, and no
`explain` topic named.

**`backlog/open/README.md`** -- the state, the commands that put items there,
and the help:

```
# open

The open items. An item is made here by `nokori create`.

To make a new item, run `nokori create --help`.

An item is also written here by `nokori feedback`, when a user reports
something.
```

The first paragraph is where the items in the directory came from, and the
second is for the reader who is about to make one. A command that does not
create in this directory is not part of the second paragraph, because that
is an instruction for the reader; `feedback` is a fact about the directory,
so it goes in a paragraph of its own after the two. The reader does not run
`feedback` to make an item here, so its help is not pointed at.

**`backlog/closed/README.md`** -- the state, the command that moves things
here, and the help:

```
# closed

The closed items. An open item is moved here by `nokori close`.

To close an item, run `nokori close --help`.
```

The directory a closed item came from is named, so that the two state READMEs
read as one pair.

**`backlog/archive/README.md`** -- the state, the command that moves things
here, and the help:

```
# archive

The closed items that were filed away. A closed item is moved here by
`nokori archive`.

To file closed items away, run `nokori archive --help`.
```

The items are called items, not backlogs: a reader who meets "backlogs"
here could take it for more than one `backlog/` directory, of which there is
one. What was filed is the closed items, and the directory they sit in is
the backlog. The wording follows `archive --help` in the command, which says
"the closed backlog"; the README's word is the item, and the help is brought
into line with it.

**`backlog/README.md` is left alone for now.** Its reader is at the top of
the backlog rather than in one of its directories, so what it should say --
the items are not a specification, the code is -- is harder to settle than
the three directory READMEs. It is a question of its own.

**The word is "this backlog".** The three READMEs say "The open items",
"The closed items" and "The closed items that were filed away" with no
holder, so the question of where the backlog sits does not arise in them.
`backlog/README.md` still says "this repository" until its own change.

**The help is tidied to match the READMEs afterwards.** `archive --help` says
"the closed backlog" where the README says closed items, and `create --help`
says "Create a new item" and does not say where the item is written.
`create --help` also ends by pointing at `explain flow` for the rest, which
is the kind of pointer the READMEs are being cleared of. They are not part
of this change: the READMEs are decided first, and the help is brought into
line with them in a change of its own.

A README now points the reader at `<command> --help`, so the help is the
place the reader arrives at next, and it has to say what the README no
longer says. The help a command gives is the command's own description, and
it is the one text the command owns; it is corrected with the command.
`create --help` says that the item is written to `backlog/open/` -- its
first line becomes "Create a new item in `backlog/open/`" -- `close --help`
already says the item is moved to `backlog/closed/`, so it needs no change,
and the help that points at `explain flow` for its behaviour says its own
behaviour instead.
Whether the help is self-describing throughout -- whether every command
says its own behaviour rather than pointing at a topic -- is a larger
question, and this RFC settles only the commands the READMEs now point at.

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

**Keep the `explain` topic named in the README and accept the staleness.**
The shortest chain: one line and the topic is there. It loses because a
topic's name is the thing that changes when a topic is split, and the README
is the one file that cannot be corrected -- the `--help` line has the same
length and does not name a topic.

**Point `open/README.md` at `nokori check --help`.** It follows from "a
reader of a directory is pointed at the command that runs on it", and
`check` is the command for an item in `open/`. It loses because `check` acts
on one item and what a README is about is the directory; the thing that says
what `open/` holds is `explain flow`, and a README that names the directory's
state at all is pointing at a topic rather than a command.

**Say "closed backlogs" in `archive/README.md`.** It matches the name of the
directory and the command in it. It loses because "backlogs" reads as more
than one `backlog/` directory, and what was filed is not a backlog at all:
the closed items are, and there is one `backlog/`.

## Open questions

- **Whether the existing READMEs in a repository are left alone.** They are:
  `init` writes once and refuses to overwrite, and this change is to the
  templates. A repository that wants the new text rewrites its READMEs by
  hand, or runs `nokori init` after removing them.

## Outcome

Accepted. Implemented in PR
[sile/nokori#21](https://github.com/sile/nokori/pull/21): the three directory
READMEs were cut to what they hold and point at `<command> --help`, and the
help was brought into line with them (`create --help` names `backlog/open/`
and its own behaviour, `archive --help` says "closed items").

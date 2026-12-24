# RFC: the flow says what the reader needs and no more

## Summary

`explain flow` is cut down to the order the commands are run in, and the
details that are not a step in that order are left out. Today the topic
repeats the shape of a file, the options of a command, the reason one command
is its own command, and the exception one kind gets to a rule about every
kind. Each of those is in the topic that is about it, or in the command's own
help, and a reader of the flow has to read past it to find the order.

The rule the change is made by is general, and the feedback section is the
one it is applied to in full. The other sections are trimmed where the same
detail has grown in them, and the flow keeps one line for every command so
that none of them becomes hard to find.

The orders, the commands and the files are unchanged.

## Motivation

The flow is read by somebody learning how an item moves from open to closed.
What that reader needs is the order and the reason for it -- open, write,
check, close -- and a sentence on where to go for the rest.

What is in the topic now is more than that. The section on `check` explains
what happens with several files and what the exit status means, which is the
command's behaviour and in its help. The section on `close` lists what the
check refuses, which is also in its own message. The section on writing a
report carries the options every command has -- `-m`, `-f`, standard input --
and the shape of a name, which is in `explain feedback`. A reader who wants
the order has to read a page about details to find it.

The same thing has happened inside a paragraph. A rule about every kind that
cites another -- look for the earlier item first -- ends with a sentence
saying that a `feedback` does not have to, which is an exception to a rule
stated one paragraph above. The reader who follows the rule now has to work
out whether they are the exception, and the reader who is not has read a
sentence about a kind they do not use.

The cost is that the topic stops being the one to read first, and starts
being the one to search in for the detail you remember.

## Design

**One rule: the flow states the order and the reason for it; the shape of a
file, the options of a command, and the exceptions of one kind belong in the
topic that is about them.**

**Each command keeps one entry.** A reader who knows the name of a command
finds it in the flow, with the one sentence saying what it does in the order
and a pointer to its topic or its help where there is one. The pointer is
kept even when the section around it is short: it is what makes the rest of
the material findable.

**`nokori feedback` stays a section, not a paragraph in another one.** It is
a different way into the flow -- the item is written without `create` -- and a
reader looking for where a report goes must find it. The section says what
the command does and points at `nokori explain feedback` for the reporter's
side; the options, the name, and the reason it is a command rather than an
option are left to that topic and to `--help`.

**The exception in the relation paragraph goes.** The rule that a new item
looks for the one it cites is stated as it applies to every kind. The
`feedback` case is in `explain kinds` and `explain feedback`, which are the
topics about that kind. The same goes for the other kind-specific remarks in
the flow, where there are any.

**Nothing is lost from the tool.** The material is not deleted, only taken
out of the flow because it is said elsewhere already. Where something in the
flow has no other place yet, the detail stays until the topic it belongs in
is written; trimming is not the same as losing.

**`flow_still_mentions_feedback` in `tests/explain.rs` still passes.** It
asks for `nokori feedback` and `nokori explain feedback` in the flow, and the
section keeps both.

## Alternatives

**Leave the flow as it is, and fix it only when a detail is wrong.** The
smallest change. It loses because the page has not become long by one wrong
sentence; it has become long by a habit of putting the detail where it was
first written down, and a reader still has to read past it.

**Cut the flow to the two states and the four commands, and move every
sentence that is not a step.** The shortest flow. It loses because the reason
is what the flow is for, not only the order: without the paragraph on why a
closed item is not edited, `close` moving the file is a move and not a rule.

**Give each detail to a topic of its own, and have the flow link to all of
them.** It makes each small piece findable. It loses because most of the
material already has a topic, and a new one per detail is more to keep in line
than the flow was.

## Open questions

- **How much of the flow is a step, and how much is behaviour.** The rule
  says the order and the reason for it; whether a paragraph like the one on
  `check` with no file is behaviour (move it) or a reason (keep it) is a
  reading of the text, and it is made by editing it and reading the result.
- **Whether the detail fits in the topic it names.** The first step is to
  check that each thing taken out of the flow is already in the topic the
  pointer names. Where it is not, it goes there in the same change, or stays
  in the flow until it does.

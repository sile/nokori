# RFC: the flow says the order and the rule, not the details

## Summary

`explain flow` is the topic a user opens first and reads most often, so what
it says has to be the shape of the whole and the rules that hold everywhere,
not the full account of any one command. As it is now, the topic runs to some
250 lines and the order is carried in a handful of them; the rest is detail
somebody would look up, side notes between the steps, and reasons only one
reader needs.

The change writes the flow for a reader who is meeting the tool: the two
states, the commands in the order they are run, the rule each step follows,
and where to go for the rest. The details stay where they already are -- in
the command's help and in the topic about it -- and are cut from the flow.

The orders, the commands and the files are unchanged.

## Motivation

A user reads the flow before anything else, and comes back to it after. It is
the one topic that has to be short enough to read in one sitting and to hold
in the head afterwards.

The text is longer than that for four reasons, and they are different
problems.

**The detail of a command is written out in full.** `check` gets five
paragraphs on which files are stopped at first, what the exit status means,
what the run with no file is a shorthand for, and why `## Outcome` is left
out. The section about committing says how a `plan` is carried out over
branches, how an accepted RFC is closed after its merge, and what `close`
refuses to enforce. Each is true and worth saying somewhere; none of it is
the order.

**Side notes sit between the steps.** The paragraph on naming the file
(`YYYYMMDD-feedback-<HHMMSS>.md`, no slug, no title line) is between the
command and what happens to the report, so the reader who wants to know
where the report goes reads it first. So is the paragraph on why moving an
item to another repository is a command and not an option. These are
reasons about a design choice, not steps.

**One-off decisions are written where the rule belongs.** Three closed
feedback items were fixed by changing `explain flow`: whether a settled
relation is ambiguous for an accepted RFC, whether closed links keep
their links in `tree`, what a `close` of a file already closed does.
Each change added the case and its reason. The result is that the rule is
stated once and then argued about in the same place, for the one reader who
would ask.

**One kind is given its own treatment in the middle of a rule about every
kind.** A rule about citing an earlier item ends by saying that a `feedback`
does not have to look. A reader following the rule has to work out whether
they are the exception; a reader who does not use `feedback` reads a sentence
about a kind they never see.

## Design

**A rule for the flow: it states the order of the steps and the rule each
step follows. The detail of a command, the reason for a design choice, and
the exception of one kind belong in the topic about them.**

- **The order is a sequence of steps, each with a command and one sentence
  of what it does.** `create`, write the item, `check`, write `## Outcome`,
  `close`, `feedback` as the way in from outside. A reader who has only read
  this should be able to say what happens to an item and in what order.
- **Buttons for the rest are one line each.** Each step ends with the topic
  or help that has its detail, so the flow stays the entry point and not the
  reference. Where the detail has no other place yet, it stays in the flow
  until the topic it belongs in exists; trimming is not losing.
- **A command has one entry in the order.** A reader who knows a command name
  finds it where the order reaches it, and nowhere twice.
- **The static shape of the files is stated once**, at the top: two states,
the two directories, and that the directory is the state. The naming of a
file is the command's detail, not the flow's.
- **A rule covers every kind unless it says so.** Exceptions a kind gets go
  in that kind's topic (`explain kinds`, `explain feedback`), not after the
  rule.
- **The topic stays short enough to read whole.** The measure is the reader
  who reads it once: when a paragraph is written for a reader who already
  knows the tool, it goes in the topic that reader would search in.

The feedback section is where the rule is applied in full: it says who
sends a report, that it lands in `backlog/open/` of the repository given,
and that the rest of the flow happens there. The name, the options, and why
it is a command rather than an option go to `explain feedback` and `--help`.

`flow_still_mentions_feedback` in `tests/explain.rs` asks for `nokori
feedback` and `nokori explain feedback` in the flow; the section keeps both.

## Alternatives

**Fix the flow only where a sentence is wrong.** The smallest change. It
loses because the text did not get long from one wrong sentence -- it got
long from writing every detail where it was first thought of, and a reader
still has to read past it.

**Cut the flow to the two states and the commands, and move everything else.**
The shortest. It loses because the rule is what the flow is for, not only
the order: without the sentence on why a closed item is not edited, `close`
moving a file is a move and not a rule.

**Give every detail a topic of its own and link to all of them.** It makes
each small piece findable. It loses because most of the detail already has
a topic, and a new one per detail is more to keep in line than the flow was.

## Open questions

- **The notation and the form of the text.** How the steps are shown --
  headings, a numbered list, a table, the shell block with the line under it
  -- and how long a paragraph should be. This RFC says what goes in; the
  writing itself is the next step and is judged by reading the result.
- **How much of the text is a step and how much is behaviour.** The rule says
  the order and the rule for it. Whether a paragraph like the one on `check`
  with no file is behaviour (move it) or a rule (keep it) is a reading of
  each paragraph.
- **Whether each thing cut is in the topic the pointer names.** The first
  step is to check that; where it is not, it is added there in the same
  change, or stays in the flow until it is.

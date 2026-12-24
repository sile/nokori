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

What is left of the flow is the operation of the backlog -- the commands to
run, in order, and the rule each step follows -- and not the story of an
item's life. The part of that story that is a rule holds either way: an item
is closed when it is settled, and `## Outcome` says how it settled, which is
why one that is not settled stays open. That moves to `overview`, which
already says what a backlog is and what an item is, and which is where the
reason for a rule is given.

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

**The life of an item is told as a story rather than stated as a rule.**
The `Closing` section runs through what an item is when it is settled, which
kinds are closed without the work being done, how an accepted RFC differs,
why it stays open until its change lands, how an item and its change are
committed apart, and how a `plan` and a `review` fit. The part of that which
is the operation of the backlog -- close when settled, write `## Outcome` --
belongs in the flow. The rest is the rule the life follows, and a rule is
read once and applied, not read in the middle of the steps.

## Design

**The flow is the operation of the backlog: the commands in the order they
are run and the rule each one follows.** It states the order of the steps
and the rule each step follows. The detail of a command, the reason for a
design choice, and the life of an item beyond the rule belong in the topic
about them.

- **The order is a sequence of steps, each with a command and one sentence
  of what it does.** `create`, write the item, `check`, write `## Outcome`,
  `close`, `feedback` as the way in from outside. A reader who has only read
  this should be able to say what happens to an item and in what order.
- **Buttons for the rest are one line each.** Each step ends with the topic
  or help that has its detail, so the flow stays the entry point and not the
  reference. A detail that has no other place yet is written in the help of
  its command first (see below); trimming is not losing.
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

**The rule an item's life follows moves out of the flow into `overview`.**
What the flow keeps is the
one rule a step needs: write `## Outcome` saying how it settled, and `close`
the item once it is settled. What it gives up is the story -- why an item is
closed when settled and not when the work is done, the accepted RFC that
stays open until its change lands, the item committed apart from its change,
and how a `plan` and a `review` are closed. The reader who meets the commands
has to apply one rule at each step; the reader asking what being settled
means is reading about the rule, and asks for it by name.

That rule goes into `overview`, under what an item is. It is not `flow`: the
flow is the operation of the backlog, and telling an item's life is a
different question from which command to run next. It is not a topic of its
own either: a topic named for the rule would have to be named for a concept,
and "settled" is not a state any file shows -- what a file shows is the
directory it is in and whether `## Outcome` has text. A reader looking for
what being settled means finds the answer under what a backlog is, next to
the reason the rule has. The flow keeps one line pointing there.

**Nothing the code or a pull request says points at an item.** An item may
cite `src/` and `README.md`, but neither may point back, and a pull request
carries the change and not the item. The rule is stated in `explain overview`
under `What an item is`, and the flow has a paragraph explaining it because
the flow's own statement -- an accepted RFC stays open until its change lands
-- is the reason the two end up together. Once the life of an item leaves
the flow, that paragraph goes with it, and the rule stays where it already is,
in `overview`. The flow keeps at most a line pointing at it.

**The feedback section is where the rule is applied in full**: it says who
sends a report, that it lands in `backlog/open/` of the repository given,
and that the rest of the flow happens there. The name, the options, and why
it is a command rather than an option go to `explain feedback` and `--help`.

`flow_still_mentions_feedback` in `tests/explain.rs` asks for `nokori
feedback` and `nokori explain feedback` in the flow; the section keeps both.

**The work is done in three small changes.** The rule for an item's life
goes into `overview`, and the detail no topic holds goes into the help of
`check` and `close`, each as a change of its own. The flow is cut last and
keeps only the steps and the pointer each one has.

## Alternatives

**Fix the flow only where a sentence is wrong.** The smallest change. It
loses because the text did not get long from one wrong sentence -- it got
long from writing every detail where it was first thought of, and a reader
still has to read past it.

**Cut the flow to the two states and the commands, and move everything else.**
The shortest. It loses because the rule is what the flow is for, not only
the order: without the sentence on why a closed item is not edited, `close`
moving a file is a move and not a rule.

**Leave the life of an item in the flow and only cut the command details.**
The smaller change, and the one that keeps the accepted-RFC paragraph where a
reader of the commands meets it. It loses because the life is the largest
part of the flow after the command detail, and it is read the way a rule is
read, not the way a step is. A reader who comes back to the flow for the form
of `close` steps past all of it every time.

**Give every detail a topic of its own and link to all of them.** It makes
each small piece findable. It loses because most of the detail already has
a topic, and a new one per detail is more to keep in line than the flow was.

## Open questions

- **How `overview` takes the rule without turning into a flow.** `overview`
  is a premise and a set of reasons, not a list of steps; the rule is carried
  by what it says about why a closed item is not edited and why an item and
  its change are kept apart, with the steps themselves left in `flow`.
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
  change, or goes into the help of its command (see below). The pointer
  names a topic; a command's own help is not a topic.
- **How much of the detail the help of `check` and `close` has to say.**
  Their help now refers to `explain flow` for where they fit and what closing
  means. The help takes what a topic does not hold before the flow is cut,
  without a separate RFC: the help says what the command accepts and what it
  refuses, and `explain` stays what spans commands. How much each paragraph
  cut from the flow needs is read off that paragraph.

## Outcome

Accepted and implemented in PR #17 (`5260dd2`). `explain flow` is cut to the
two states, the commands in the order they are run, the rule each step
follows, and a one-line pointer to the topic or help that has the detail. The
detail it gave up went to `check --help` and `close --help`, to
`explain references`, and to `explain kinds`; the rule an item's life follows
-- settled, `## Outcome`, the accepted RFC that stays open until its change
lands, the item committed apart from its change -- moved into
`explain overview`, and kind-by-kind close timing into `explain kinds`.
`templates/item_rfc.md` points at `explain overview` for the reason.

Open questions: `overview` carries the rule as reasons, not steps; the form of
the text is the one the implementation settled on; the details `check` had
went into its help; what a topic did not hold went into the help of its
command; and the help of `check` and `close` now says what each accepts and
refuses before the flow is cut.

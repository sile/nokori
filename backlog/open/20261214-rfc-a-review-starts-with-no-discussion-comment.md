# RFC: a review starts without a comment in its discussion

## Summary

`## Discussion` in the `review` template stops carrying a `NOKORI_TODO:`
comment. A new review has an empty `Discussion` and no comment to delete, so
the state between `create` and the first question is one state rather than
two, and `check` has nothing to report until a question is written.

It is the one section of the five templates that starts without a comment.
What its comment said -- the shape of a numbered question, who is named on
an entry, what a review does with an unanswered one -- moves to `nokori
explain kinds`, which already describes the section and is where a writer
looks for the form.

## Motivation

A review is opened before the change is read, so it is opened with nothing to
discuss, and it stays that way until the first question. That is the state
the template describes and the state that has to be easy to be in.

`create review` writes `## Discussion` with a comment saying what an entry
looks like. The comment is the only thing in the section, so there are two
ways to leave a review that has just been opened, and neither is one the
file makes easy:

- leave the comment, and `nokori check` reports the section as not written --
  a red `Error:` and a non-zero exit on a review that has only just started,
  which is a state every review passes through;
- delete the comment, and the file has an empty section that the template
  never says is a state to be in, next to four sections whose comments are
  the record of what is still to write.

The second is what the template already asks for -- it says an open
`Discussion` with no questions is a review that has not found anything yet,
not one that ended -- but it says it after a paragraph about entries arriving
as the change is read, and the instruction itself sits at the very end of the
comment, which is the thing the writer has to delete.

The cost is not one writer's mistake, which is small and was made here
already. It is that the written rule and the program disagree about a state every
review is in, and the disagreement is met at the first minute of the first
review. A writer who is told by the program that a section is unfinished, and
by the template that it is supposed to be empty, learns to read both with
less care.

## Design

**The template.** `## Discussion` in `templates/item_review.md` is a heading
and nothing else:

```markdown
## Discussion
```

No comment, no placeholder text, no example that would be read as content.
The section stays, and stays empty until the first question -- an empty
section is what the heading without anything under it already is.

**Why this section and no other.** The comments in the other sections are
read while the file is being written, and they go in the same edit as the
text they ask for. `## Discussion` is different: it is empty for as long as
the review has not found anything, which is a normal state that may last for
days, and its comment would be sitting in the file the whole time asking to
be deleted. `## Outcome` is the other long-lived one and keeps its comment,
because the close is what deletes it, and nothing is written there by hand
until then.

**Where the guidance goes.** Everything the comment said that a writer needs
-- the `### Q<n>` heading, the quote with the asker's name, the answer with
the answerer's name, an answer that asks further belongs to the same
question, an entry with no question does not exist, a question nobody will
answer is written down as an answer before the close -- is in the `review`
part of `templates/explain_kinds.md`, under a heading of its own. What is
left in the template is the rule it has now: the section may be empty while
the review is being read, and an open `Discussion` with no questions is a
review that has not found anything yet. That rule moves above the heading,
since there is no comment to hold it -- one short paragraph, kept to the part
a writer needs at the moment of opening.

`nokori explain kinds` is not only for a writer who has opened a file. It is
where `create review` already sends any question about the kind, and the
format of a question is closer to what an explain topic is for than to the
one thing a section says about itself.

**What does not change.** `check` and `close` keep their rules. A marker in
any section is still reported, `## Outcome` alone is still left out of the
check, and no section is checked for being empty. This RFC removes a
comment rather than teaching the checker about a section, so the checker
needs no list of sections it may ignore.

**The test.** `tests/create.rs` has one that writes a `review` and reads it
back. It asserts that the file has the sections it should; the one for
`## Discussion` changes from the template text to the heading with nothing
under it.
## Alternatives

**Report a marker in `## Discussion` the way `## Outcome`'s is left out of
`check`.** It is the smallest change to the checker: add one heading to the
rule that already skips `## Outcome`, and the comment may stay. It loses
because it makes the checker know a second section that is allowed to be
empty for a long time, and the rule would then be a list rather than a
reason -- `## Outcome` is left out because the close is what writes it, and
`## Discussion` would be left out because it may be empty, which is true of
any section nobody has written yet. The writer would also still have the
comment in the file for the length of the review, which is the thing this
RFC is about.

**Make `## Discussion` optional, and write `## Outcome` instead of it when
there is nothing to discuss.** It gives the empty case a place to be. It
loses because a review whose discussion section is missing is one where the
`Q1` a commit message or a comment elsewhere names has nothing to point at,
and the section is the one thing that makes a review different from a
`review`-shaped `rfc`. It also makes the writer decide, at opening time and
before reading the change, whether there will be no questions -- which is
not a thing anybody knows then.

**Write a stand-in entry into the section, so that it is not empty.** A line
saying there are no questions yet. It loses because a `Discussion` holds
numbered questions with names on them, and a line that is neither is exactly
what the template forbids: a remark nobody has to answer is a question the
writer asked themselves. A second kind of entry in the section is a second
kind of entry for every reader to tell apart.

**Give the section a comment that says it may be empty, and leave it there.**
This is what was asked for when the template was written, and what the
comment says today. It loses because it leaves the writer two states where one would
do, and because the sentence that matters is inside the comment that has to
be deleted -- a writer who follows the rest of the template deletes it before
reading it, and is then left with an empty section and no rule about it.
## Open questions

**Does the writer lose the example?** The numbered question with its quote
and names is the one place in that template where the shape is shown by
example rather than described. The expected answer is that nothing is lost:
`nokori explain kinds` has the same example, and `create review` prints a
line pointing at `kinds` in the same output that named the file.

**Does `## Discussion` having no comment make `review` look unfinished?**
A writer who has read the other templates may read a section with no comment
as one nobody got round to. The expected answer is no, since the paragraph
above the heading says the section starts empty, which is what a comment
would have said.

**Was the feedback this came from right about the program?** No, and the
record says so: the template already told the writer to delete the comment
when the file was opened, and the red `Error:` was a step missed rather than
a defect. The feedback is closed as accepted and cannot be edited, so the
correction lives here rather than there -- which is the rule the backlog
keeps about its past. What it does not change is the argument: the instruction
that was missed sat at the end of the comment, after a paragraph about entries
arriving later, and the section it was about was the only one where the first
state to be in was the one the checker reports.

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

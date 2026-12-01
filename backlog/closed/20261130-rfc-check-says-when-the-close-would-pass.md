# RFC: `check` says when the close would pass

## Summary

When `## Outcome` is written, `nokori check` says that the item can be closed
and that the `check` was the last one needed -- the `close` makes the same
checks itself, so running one just before closing it says nothing new. Today
the run says the item is written and prints the `close` command, whether or
not the outcome is there, so a writer who has finished the item is told to
close it in the same words as one who still has the outcome to write. The
message is added to the run that finds the file finished, and nothing else
about what `check` reports changes.

## Motivation

`check` has two moments where it is worth running: after `create`, and after
an edit, to see what a section still wants. Both are about a file that is
being written. There is a third moment that is not about that at all --
before the `close` -- and it is the one that gets used, because the `close`
is the step that feels risky: it moves the file, and a refusal there reads
like a mistake.

That third run cannot find anything the close would not. `close` is what
refuses an unfinished file, it makes the same checks, and a refusal moves
nothing, so the run is done and the file is exactly as it was. Running
`check` first is two commands to learn the same thing, one of which cannot
fail in a way the other would not.

The rule that says not to do it is already written in `nokori explain flow`,
and it is not enough. A reader does not go back to the topic before each
close, and the run that is supposed to be unnecessary prints in the same
words as the run that is the point of the command: "the file is written, run
`nokori close`". Nothing in the output says "and you did not need me for
this".

The moment it would say so is the one moment the reader is looking at the
output with the question in mind -- the run after the outcome is written,
which is the run just before the close. So the sentence goes there, and there
only, since before the outcome is written the close would still be refused
and the run is the ordinary one.

## Design

The run that finds nothing to report, when `## Outcome` has been written,
says so after the lines it already prints:

    backlog/open/20261130-rfc-<slug>.md is written, so it can be closed once
    `## Outcome` says what happened:

      nokori close backlog/open/20261130-rfc-<slug>.md

    The outcome is written, so this is the last time `check` is needed:
    `close` makes the same checks, and running this one first says nothing
    that it would not.

Whether the outcome is written is the question `close` already asks: the
heading is there, the section has text, and the comment under it is gone. The
same function answers both, so `check` does not grow a second definition of
an outcome that is written, and the sentence cannot be printed for a file the
close would refuse.

What `check` reports does not change. An empty `## Outcome` is still not a
finding: the section is *expected* to be empty while the item is open, and
reporting it would report every item anybody is working on. The sentence is
not one more check -- it is the same "nothing to report" answer, said
differently for the one file that is finished rather than only written.

`nokori explain flow` gains a sentence in its `check` section, saying that
the run after the outcome says the close is the next step and the check is
not. The topic keeps the advice it already gives -- that `check` is for the
stretch between `create` and `close` -- and the sentence is where that advice
reaches a reader who is past it.


## Alternatives

**Say it in `explain flow` alone.** That is what the topic does today, and
it is where the reason is. It loses because the topic is read once and the
command is run many times, and the moment of doubt is at the command, not at
the page. Moving the reason nearer to where the doubt is costs output that
is wrong for nobody: a writer who never runs `check` before a close never
sees it.

**Say it every time `check` finds nothing.** Then the writer hears it as
soon as the sections are written, which is earlier. It loses because the
first "nothing to report" is not the point where the close is next, and the
sentence would be printed to somebody who is still going to rewrite a
section. A sentence that is printed when it is not yet true is read as
noise, and it is then skipped on the run where it is true.

**Make `close` accept `--dry-run`.** The writer's question -- will this be
refused? -- gets its own command, and `check` and `--dry-run` differ by
nothing. It loses because the answer is "it will not be refused", said
without the file moving, and the run after it is the same `close`. Two
commands remain the shape of the doubt, and the doubt is what the sentence in
the output is meant to remove.

**Take the guidance out of `check` and leave `close` as it is.** The
refusal is already written in the same words, so the writer learns from it
and does not repeat the run. It loses because the lesson arrives after the
mistake, and the mistake is not a mistake: a `check` before a close harms
nothing and takes a second. What is worth removing is the habit, and the
habit is cheaper to remove before it is formed.

## Open questions

None. The sentence rides on an answer `check` already produces, and whether
it belongs there is settled by the run that produces it.

## Outcome

Accepted, and in. `nokori check` prints the sentence on the run where
`## Outcome` is written, and on no other; what it reports is unchanged. The
work is [918073e](https://github.com/sile/nokori/commit/918073e) on top of
[0a4962a](https://github.com/sile/nokori/commit/0a4962a), merged in
[b005a5b](https://github.com/sile/nokori/pull/5).

Two things went differently from the Design, both found by writing it.

**The sentence in `explain flow` is not a new one.** The Design puts a
sentence in the `check` section, and what went in is the last clause of the
sentence already there about `check` not being a step. A new paragraph was
written first and cut: with "which is why" it joined itself to the rule
above, but the reason was not in it -- the reason is the Motivation of this
file -- so it said the conclusion twice and argued it nowhere. The rule it
leans on is already in the topic, and the run after the outcome is that
rule's last case.

**`check_outcome` was not asking the question it seemed to.** It looked only
for text in `## Outcome` and left the comment to the marker check, which is
how it worked for `close`, whose check covers every section. `check` skips
the marker in `## Outcome`, so a section holding only its comment passed as
written -- the one answer this sentence must not get wrong. The fix is
`marker::without_comments`, shared by both, so the close and the check read
the section the way a reader sees it.

The sentence is printed only when the close would accept the file, which is
the promise it makes; an item that would still be refused is told nothing
about the close being next.

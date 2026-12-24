# RFC: a template comment that is cut in half is refused

## Summary

`check` and `close` refuse an item whose template comment is broken, and the
`rfc` template no longer writes a heading of its own file inside a comment.

Today a `-->` that no `<!--` opens is not looked for, so an item that holds
the second half of a cut comment passes `check` and is closed with the piece
still in it. The `rfc` template makes that easy to produce: the comment
under `## Open questions` says "rather than in `## Outcome`", and a script
that cuts the file at the first occurrence of `## Outcome` cuts the comment
in two.

So `check` and `close` report a `-->` outside any comment, the same
questions the marker check asks already, and the template comment says "in
the Outcome section" instead. A closed item is not edited again, so the
refusal has to come before the move.

## Motivation

An agent created an `rfc` and filled it in with a script that kept everything
from the first `## Outcome` onwards:

```python
i = s.index('## Outcome')
write(new_sections + s[i:])
```

The first `## Outcome` in the template is not the heading. It is inside the
comment under `## Open questions`, so the file was cut in the middle of that
comment and this was left above the real section:

```markdown
## Outcome`: they are still part of the proposal,
and the Outcome says whether it was accepted.

Delete this comment once the section is here. -->
```

The last line is the end of the template comment, left open by the cut,
without the opening that would have made it one.

The mistake is the script's: it should have matched the whole line. But
nothing noticed it. It happened in two RFCs on the same day, both were
committed, and a person found it later by reading the file.

`nokori check` said the file "is written, so it can be closed once
`## Outcome` says what happened", and exited with 0. The real `## Outcome`
was then written and `nokori close` closed the item with the fragment still
in it. The opening `<!--` and the marker were in the half that was cut off,
so what remains is not a comment to `find_marker`, and `check_outcome` looks
for a line that is exactly `## Outcome` and skips the broken one.

A closed item is not edited again, so a fragment that gets past `close` stays
there. See [20261224-feedback-114055](20261224-feedback-114055.md).

## Design

**`check` and `close` report a `-->` that no `<!--` opens.** The scan is the
one the marker check already uses: it skips fenced code blocks and inline
code, since a `-->` there is prose and not a comment. Walking the text,
track whether a comment is open; a `-->` while none is open is reported with
its line number, the way an unclosed `NOKORI_TODO:` marker is reported today.
The check does not depend on how the file was broken, so it also covers a
comment that was deleted by hand but not to its end.

**The template comments do not spell a heading of their own file literally.**
In `templates/item_rfc.md` the comment under `## Open questions` says
"rather than in `## Outcome`"; it becomes "rather than in the Outcome
section", which says the same thing and cannot be taken for the heading.
This is the only such comment in the item templates.

**The flow does not change.** `create`, the writing of the sections, `check`,
and `close` keep their order; what is added is a refusal in the check that
`close` runs before the move.

## Alternatives

**Do nothing, and let a reader find the fragment.** That is what happened:
the fragment was found later by reading the file, after both items were
committed. The cost of finding it late is a closed item that cannot be
fixed, so a check is worth its line in `check`.

**Report a heading that appears twice, or a line that starts with `##
Outcome` but is not the heading.** This is narrower, and probably not needed
if the `-->` check is there: it catches this one way of breaking the file,
and it would also catch a line that quotes the heading on purpose. The
`-->` check catches every way a comment can be left cut.

**Fix only the template and not the check.** The template fix alone stops
this particular script, but a comment can be cut by hand or by another
script just as easily, and the check is the part that keeps a fragment out
of a closed item.

## Outcome

Accepted and implemented in PR #16 (`04cd780`). `check` and `close` now
report a `-->` that no `<!--` opens, in the same scan as the marker check and
skipping code, with its line number, and `templates/item_rfc.md` says "in the
Outcome section" instead of a literal heading. `templates/explain_flow.md` is
left as it was: the flow is not the place for the details of an error case,
which the command's own message says when it is met.

Open question 1: yes, `check` is the right place, since the marker check
already asks about the form of the template comment. Open question 2: no, a
`-->` in code is not reported -- the rule follows the marker check.

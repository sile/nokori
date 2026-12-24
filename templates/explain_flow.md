An item is created in `backlog/open/` and closed by moving it to
`backlog/closed/`. Those are the only two states, and the directory a file is
in is the state. Both are under `backlog/`, so the backlog is one directory,
and neither sits next to the source tree. The commands in the order they are
run are below: `create`, write the item, `check`, write `## Outcome`, `close`,
with `feedback` as the way in from outside.


Opening
=======

```shell
nokori create <kind> <slug>
```

Writes `backlog/open/YYYYMMDD-<kind>-<slug>.md` from the template for that
kind. Every section starts with a `<!-- NOKORI_TODO: ... -->` comment saying
what belongs there; the file is written by replacing each comment with the
section it asks for and deleting the comment.

An item may stay in `backlog/open/` for as long as it needs to. The open
directory means everything not closed, whether or not anybody is working on
it right now.

The item is linked to the item it settles; `nokori explain references` has
the rule and the form.


Writing down what somebody said
===============================

```shell
nokori feedback <path>
```

A person outside this repository sends a report with this command, and
`nokori explain feedback` has their side of the flow. The rest of the flow
happens in the repository it landed in.


Checking what is written
========================

```shell
nokori check backlog/open/<file> [backlog/open/<file>]...
nokori check                    # every item in backlog/open/
```

Says whether the work is written down. A `NOKORI_TODO:` comment left in the
file stops it, and so does a link that does not resolve. The run stops at the
first item with something left to write, and with no file it checks every
open item. `nokori check --help` has the rest.

Running `check` is not a step in the flow: `close` makes the checks itself,
and a file moved without a `check` is closed the same way.


Closing
=======

An item is closed once `## Outcome` says how it settled. Why a closed item
is never edited, and when each kind is settled, is in `nokori explain
overview`.

```shell
nokori close backlog/open/<file>
```

Moves the item to `backlog/closed/` and changes nothing in it. `close` refuses
an unfinished file; `nokori close --help` has the cases.

Committing the move, with the `## Outcome`, is the last step of the user's.
A file in `backlog/closed/` is not edited afterwards.


Stopping without closing
========================

An item that is not settled stays in `backlog/open/` with the reason written
in its body. For a `plan`, that is the normal way to stop and resume later:
the unchecked steps say where the work stopped, so no other record is needed.

A `bug` that cannot be fixed for now, and an `rfc` whose open questions are
waiting on something, are the same: they stay open, and the body says why. A
`review` with a question nobody has answered yet is the same case again, and
an answer saying that the question will not be answered is what lets it close.


A file the command does not take
================================

Running `close` on a file already in `backlog/closed/` is an ordinary
mistake, and the error says only that the move is not allowed. What the states
mean is above.

A closed item is left as it was written, so there is nothing for `close` to
do with it and nothing to fix. If something has changed since it closed, open
a new item that cites the closed one, rather than editing the record.

Passing a bare file name to `close` is also common: the item is probably
`backlog/open/<file>`, and `close` wants the path it can read.

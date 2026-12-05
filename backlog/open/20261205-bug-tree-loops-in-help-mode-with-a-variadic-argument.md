# Bug: `tree --help` loops forever

## Summary

`nokori tree --help` never returns. The same happens to any command whose
help is asked for while a variadic positional argument is being collected.
The smallest input is the command and the flag, with no item:
`nokori tree --help`.

## Reproduction

```shell
nokori tree --help
```

It hangs rather than printing the help. Nothing is written to standard out
and the process does not end, so the run has to be interrupted.

## Observed behavior

`run_tree` collects the items in a loop, one `[<ITEM>]...` declaration taken
repeatedly:

```rust
let item_arg = noargs::arg("[<ITEM>]...") /* ... */;
let mut files = Vec::<String>::new();
while let Some(file) = item_arg
    .take(&mut args)
    .present_and_then(|a| a.value().parse())?
{
    files.push(file);
}
```

`Arg::take` answers in help mode without looking at the arguments, and its
answer never stops the loop:

```rust
if args.metadata().help_mode {
    return if self.default.is_some() {
        Arg::Default { /* ... */ }
    } else if self.example.is_some() {
        Arg::Example { /* ... */ }
    } else {
        Arg::None { spec: self }
    };
}
```

because the declaration in `run_tree` has an example:

```rust
.example("backlog/open/20250101-rfc-panic-on-empty-input.md");
```

so every call answers `Arg::Example`, which `is_present` calls present, which
`present_and_then` hands a value for. The loop asks again and gets the same
answer: `take` consumes nothing, and the help text is what is being built, so
nothing in the loop ever changes.

`tree` is the command that does this today, since it is the one that takes a
variadic argument. The shape of the bug is not `tree`'s: any loop that takes
the same declaration until it is absent repeats the same run in help mode.

## Expected behavior

The contract is what `nokori tree --help` says it is: the run prints the help
and returns. `Arg::take` documents the example value as one "used while
generating help text", which is a value for the help to show rather than one
for the run to loop on.

## Notes

A loop is what has no natural end here; the fix does not have to change how
`take` answers in help mode. Read the help before the loop, or bail out of it
when `args.metadata().help_mode` is set -- either ends the run where the help
is asked for rather than where the arguments run out.

Where the fix goes is worth deciding before writing it. In `run_tree` it is
one command, and the next variadic argument copies it; in `noargs` it is one
rule for every loop that will ever be written against it, but it changes a
crate this repository does not own.

Nothing else in this repository loops on a declaration, so `tree` is the only
place to check after the fix.

## Outcome

<!-- NOKORI_TODO: the one section written later, when `nokori close` moves
this file. It stays empty while the bug is open, this comment and all, and
the comment is deleted in the same edit that writes the section -- which is
the close, since `close` refuses a file whose outcome is still empty.

The sections above are written before the item moves: by the time `nokori
close` moves this file, they are written and their comments are gone.

Those sections may be rewritten as long as the item is open, as often as the
understanding changes. What they may not become is a description of work
already done.

Say what actually happened, and name the change that fixed it; link the
commit or pull request when there is one.

To refer to another item, link it:
[20261114-bug-empty-input](../closed/20261114-bug-empty-input.md). Link only an item
that is already closed: never link one that is still open, not even as
background. The rule is about this section and not the file: a closed item
may not cite an open one, while an open item may cite either, so a section
above this one may link an open item. Run `nokori explain references` for the
paths and the rule.

When the fix differs from what the sections above expected, say so here rather
than editing them: those sections record what was thought while the bug was
open, and rewriting them erases the very difference that is worth knowing.

Once this section is written, treat the file as closed: do not
edit any part of it again, and append nothing later. If something turns up
later -- most of all, if this turns out not to have been a bug -- leave the
file as it is and open a new item (an RFC or another bug) that cites this one
and acts on it.

Delete this comment in the same edit that writes the section, and commit both
together with the move. -->

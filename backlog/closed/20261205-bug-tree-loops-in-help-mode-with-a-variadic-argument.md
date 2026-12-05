# Bug: `tree --help` loops forever

## Summary

`nokori tree --help` never returns. The cause is `run_tree` giving its
`[<ITEM>]...` declaration an example: an example makes `take` answer present
in help mode, and a loop that takes until absent then never stops. The
smallest input is the command and the flag, with no item:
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

The loop is the right loop. Taking one declaration until it is absent is how
a variadic argument is collected, and `tree` is the only command in this
repository that loops. What is wrong is the declaration: a spec that a loop
takes repeatedly must not carry an example, because in help mode an example
is an answer that is always present.

## Expected behavior

The contract is what `nokori tree --help` says it is: the run prints the help
and returns. `ArgSpec::example` documents its value as one "used while
generating help text", and that is all it is worth here: a value for the help
to show, not one for the run to loop on. `noargs`'s own `examples/arrays.rs`
leaves the example off the variadic declaration for the same reason, and
the help still reads well without it.

## Notes

The fix is one line: drop `.example(...)` from the `[<ITEM>]...` declaration
in `run_tree`. The declaration is then `Arg::None` in help mode, the loop
never starts, and the help is built from what `take`s the flags.

That leaves the help text with no example under `[<ITEM>]...`. The path in
the example is already in the `doc` of the same declaration and in the error
message for a missing file, so the help loses a line and nothing else.

Reading the help before the loop, or bailing out when
`args.metadata().help_mode` is set, would also end the run -- and would still
hang the next variadic declaration somebody writes. The rule the fix should
leave behind is the one about the spec, not one about the loop.

Nothing else in this repository loops on a declaration, so `tree` is the only
place to check after the fix.

## Outcome

Fixed as the Notes said: the `.example(...)` came off the `[<ITEM>]...`
declaration in `run_tree`, and nothing else in the run changed. The help
prints again, and the declaration no longer says why it has no example --
a reader who wants one back will add it and see the help hang, which is what
the test catches.

One thing the Notes did not have. `tests/help.rs` asks every command for its
help rather than only `tree`, because the rule is about the spec a loop takes
and the next command to take one should be covered before it is written. The
test hangs rather than failing on the old code, which is what a loop that
never ends does to a test run: there is no deadline in it, so the failure is
the run not finishing.

[PR #6](https://github.com/sile/nokori/pull/6)

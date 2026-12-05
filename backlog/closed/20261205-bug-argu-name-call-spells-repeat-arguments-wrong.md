# Bug: the argument names are spelled against `noargs`'s convention

## Summary

`noargs::arg` documents how an argument is named: `[NAME]` for an optional
one, `[NAME]...` for zero or more, and `<NAME>...` for one or more. Three of
the commands name theirs against that, and the help text carries the wrong
spelling as the argument name and in the usage line:

```shell
$ nokori check --help
Usage: nokori ... check [OPTIONS] [<FILE>]...

Arguments:
  [<FILE>]...
$ nokori explain --help
Usage: nokori ... explain [OPTIONS] [<TOPIC>]

Arguments:
  [<TOPIC>]
$ nokori tree --help
Usage: nokori ... tree [OPTIONS] [<ITEM>]...

Arguments:
  [<ITEM>]...
```

The two repeated ones bracket `<...>` inside `[...]` and add `...` on top, so
the name says the same thing three times. `explain` only brackets `<...>`
inside `[...]`, which is not among the forms either.

`close`'s `<FILE>` is right: a required single argument is `<NAME>`.

The names are also not chosen the same way across the commands: `check` and
`close` take an item but call it `FILE`, while `tree` takes one and calls it
`ITEM`.

## Reproduction

```shell
cargo run -q -- check --help | grep '<FILE>'
cargo run -q -- explain --help | grep '<TOPIC>'
cargo run -q -- tree --help | grep '<ITEM>'
```

Each prints a line, and so does its usage line. The source is one line each:

```rust
let file_arg = noargs::arg("[<FILE>]...").doc(/* ... */);
let topic = noargs::arg("[<TOPIC>]").doc(/* ... */);
let item_arg = noargs::arg("[<ITEM>]...").doc(/* ... */);
```

## Observed behavior

Each argument is handed to `noargs` as a literal string, and `noargs` prints an
argument's name as it was given. So `check`'s name shows up bracketed twice
over -- once as `<...>` for "a value goes here" and once as `[...]` for "may
be absent" -- around a `...`, all three of them saying the same thing. `explain`
brackets it twice and stops there.

The `noargs` rustdoc is the contract it breaks:

```text
/// - Required: `<NAME>`
/// - Optional: `[NAME]`
/// - Zero or more: `[NAME]...`
/// - One or more: `<NAME>...`
```

There is no fourth form, and `<NAME>` inside `[...]` is not among the four,
with or without a `...` after it.

## Expected behavior

Following the convention, an optional single argument is `[TOPIC]`, and the
two repeated ones are `[FILE]...` and `[ITEM]...` -- or `[ITEM]...` for both
of the item-taking commands, which is the second half of the fix. The calls
are handed the names unchanged, so the help text reads:

```shell
Usage: nokori ... check [OPTIONS] [ITEM]...
Usage: nokori ... explain [OPTIONS] [TOPIC]
Usage: nokori ... tree [OPTIONS] [ITEM]...
```

This is also how GNU man pages spell these -- `ls` has `[OPTION]... [FILE]...`,
`rm` has `[OPTION]... [FILE]...`, and `mkdir` has `DIRECTORY...` -- with the
placeholder bare and `[...]`/`...` outermost. The angle brackets are
`noargs`'s own mark for a required argument, not the placeholder.

## Notes

What the argument is called is a decision, not a restoration: the spelling
is what the rustdoc promises, but `FILE` and `ITEM` are both defensible for
the same thing. All three commands take an item, and the item's name is a
path to a file, so which of the two wins is a choice for whoever fixes it.
The fix has to make one choice for all three, since the point is partly that
the help text of one command does not read differently from the next.

`close` keeps `<FILE>`, or moves to `<ITEM>` with the rest: a required single
argument is `<NAME>` either way, so its shape was never wrong.

The comment above each call restates the name, so it moves with it. Both
repeatable calls also say a missing first argument is not an error, which
stays true -- `[NAME]...` is the zero-or-more form.

## Outcome

Fixed in [pull request #8](https://github.com/sile/nokori/pull/8), merged as
commit `2ba887d`.

`check`, `close`, `tree`, and `explain` now hand `noargs` one of its three
forms: `[ITEM]...`, `<ITEM>`, `[ITEM]...`, and `[TOPIC]`. The item an argument
takes is called `ITEM` everywhere -- `Notes` above left the choice open, and it
went to `ITEM` because `check` and `tree` already said that and only `close`
said `FILE`.

The same pull request carries a second commit for something this item did not
mention: the line `check` prints when it is handed no item wrote
`` `backlog/open` `` and now writes `` `backlog/open/` ``. It was in the same
file and three lines long, so it rode along rather than waiting for an item
of its own.

What changes is the help text and that one line; nothing else.

//! The `nokori` binary: parse arguments, do the I/O, and print.
//!
//! The Sans I/O core lives in the `nokori` library. This file is the edge: it
//! owns the argument specs, opens and writes the files, runs `date` for the
//! clock, reads standard input, and prints. Every decision it makes is one the
//! core cannot make without a file system or a terminal, and everything else
//! is a call into `nokori`.

#![forbid(unsafe_code)]

use std::io::Write;
use std::path::{Path, PathBuf};

fn main() -> noargs::Result<()> {
    let mut args = noargs::raw_args();
    args.metadata_mut().app_name = env!("CARGO_PKG_NAME");
    args.metadata_mut().app_description = concat!(
        env!("CARGO_PKG_DESCRIPTION"),
        "\n\n",
        "If you are new to `nokori`, read `nokori explain overview`."
    );

    if noargs::VERSION_FLAG.take(&mut args).is_present() {
        println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    noargs::HELP_FLAG.take_help(&mut args);

    // Each handler takes `RawArgs` by value, so that it can call `finish`
    // itself: the help text and the argument checks both happen inside the
    // handler, after its `take`s and before any of its work. That is what
    // keeps a stray argument from being reported once the work is done.
    if noargs::cmd("init")
        .doc(
            "Set up a backlog in this repository\n\nFind out what a backlog is here with `nokori explain overview`.",
        )
        .take(&mut args)
        .is_present()
    {
        return run_init(args);
    }
    if noargs::cmd("create")
        .doc(
            concat!(
                "Create a new item in `backlog/open/`\n",
                "\n",
                "Choose the kind with `nokori explain kinds`. The item is written to `backlog/open/`; `nokori check` says whether it is written, and `nokori close` moves it to `backlog/closed/` when it is done.",
            ),
        )
        .take(&mut args)
        .is_present()
    {
        return run_create(args);
    }
    if noargs::cmd("feedback")
        .doc(
            "Write down what somebody said, as a feedback item\n\nSee how it differs from the other kinds with `nokori explain feedback`.",
        )
        .take(&mut args)
        .is_present()
    {
        return run_feedback(args);
    }
    if noargs::cmd("check")
        .doc(concat!(
            "Say whether an open item is written yet\n",
            "\n",
            "Stops at a `NOKORI_TODO:` comment left in the file, and at a link that does not resolve. Nothing else stops it.\n",
            "\n",
            "The files are checked in the order given, and the run stops at the first one with something left to write. With no file, every item in `backlog/open/` is checked, in path order.\n",
            "\n",
            "The sections only the close writes are left out: `## Outcome` is expected to be empty while the item is open, and a link into `backlog/open/` is allowed.",
        ))
        .take(&mut args)
        .is_present()
    {
        return run_check(args);
    }
    if noargs::cmd("close")
        .doc(concat!(
            "Close an item\n",
            "\n",
            "Moves the item to `backlog/closed/` and changes nothing in it. The directory a file is in is its state, and a file in `backlog/closed/` is not edited afterwards.\n",
            "\n",
            "`close` refuses the move in three cases:\n",
            "\n",
            "- a `NOKORI_TODO:` comment is left, which means a section is not written;\n",
            "- `## Outcome` is missing or empty, so there is nothing recording how it settled;\n",
            "- a link in the file would not resolve once it is in `backlog/closed/`, or would name an item still in `backlog/open/`, so the closed file would hold a link that is wrong and cannot be fixed. The message says what to write instead; `nokori explain references` has the form.\n",
            "\n",
            "The checks are the ones `check` makes, and running `check` first is not required. Nothing is asked of git: whether the file is committed is the user's step.",
        ))
        .take(&mut args)
        .is_present()
    {
        return run_close(args);
    }
    if noargs::cmd("archive")
        .doc(concat!(
            "File closed items away under a group named for today\n",
            "\n",
            "Moves `backlog/closed/` into `backlog/archive/<YYYYMMDD>/closed/`, leaving `backlog/open/` where it is. The next batch of closed items grows in a fresh `backlog/closed/`.\n",
            "\n",
            "Run this when the directory has grown too long to read. Nothing calls it for you, and nothing is counted: the groups are read from their paths, so every command finds the items in them.",
        ))
        .take(&mut args)
        .is_present()
    {
        return run_archive(args);
    }
    if noargs::cmd("tree")
        .doc(
            "Print the items reachable from one item\n\nSee how items refer to each other with `nokori explain references`.",
        )
        .take(&mut args)
        .is_present()
    {
        return run_tree(args);
    }
    if noargs::cmd("forest")
        .doc(
            "Print the open items of every backlog under the current directory\n\nWalks each `backlog/` found one level down, with the same branches and the same mark as `tree`.",
        )
        .take(&mut args)
        .is_present()
    {
        return run_forest(args);
    }
    if noargs::cmd("explain")
        .doc(
            "Print the rules behind the commands\n\n`overview`, `kinds`, `flow`, `references`, and `feedback` are the topics.",
        )
        .take(&mut args)
        .is_present()
    {
        return run_explain(args);
    }

    // No subcommand: top-level help, and the top-level argument checks.
    if let Some(help) = args.finish()? {
        print!("{help}");
    }

    Ok(())
}

fn run_init(args: noargs::RawArgs) -> noargs::Result<()> {
    if let Some(help) = args.finish()? {
        print!("{help}");
        return Ok(());
    }

    init_backlog()?;

    for (path, _) in nokori::README_FILES {
        println!("Created {path}");
    }
    println!();
    println!("Next, create an item:");
    println!();
    println!("  nokori create <kind> <slug>");
    println!();
    println!("Run `nokori create --help` to see the usage and");
    println!("`nokori explain kinds`");
    println!("to choose a kind.");

    Ok(())
}

fn run_create(mut args: noargs::RawArgs) -> noargs::Result<()> {
    let kind: String = noargs::arg("<KIND>")
        .doc("Kind of item to create (`nokori explain kinds` lists them)")
        .example("bug")
        .take(&mut args)
        .then(|a| a.value().parse())?;
    let slug: String = noargs::arg("<SLUG>")
        .doc("Short name for the item, used in its filename")
        .example("panic-on-empty-input")
        .take(&mut args)
        .then(|a| a.value().parse())?;

    if let Some(help) = args.finish()? {
        print!("{help}");
        return Ok(());
    }

    let path = create_item(&kind, &slug)?;
    let file = path.display();

    println!("Created {file}");
    println!();
    println!(
        "Next, do the work and write it down: replace each `{}`",
        nokori::TODO_MARKER
    );
    println!("comment with what it asks for, and delete the comment.");
    println!();
    println!("Run `nokori check {file}` to see what is left.");
    println!();
    println!(
        "When nothing is, say what happened in `{}` and close",
        nokori::OUTCOME_SECTION
    );
    println!("the item with `nokori close {file}`.");

    Ok(())
}

fn run_feedback(mut args: noargs::RawArgs) -> noargs::Result<()> {
    // The options are taken before the path, as `noargs` asks: with the path
    // first, the value of `--file` or `--message` is read as the path and the
    // run fails with the value named as an unexpected argument.
    let message: Option<String> = noargs::opt("message")
        .short('m')
        .doc("Take the words from this argument, or give `--file` or standard input")
        .take(&mut args)
        .present_and_then(|a| a.value().parse())?;
    let source: Option<String> = noargs::opt("file")
        .short('f')
        .doc("Take the words from this file")
        .take(&mut args)
        .present_and_then(|a| a.value().parse())?;
    let path: String = noargs::arg("<PATH>")
        .doc("Repository to write the item in, given as the directory holding `backlog/`")
        .example("../other")
        .take(&mut args)
        .then(|a| a.value().parse())?;

    if let Some(help) = args.finish()? {
        print!("{help}");
        return Ok(());
    }

    let words = feedback_words(message, source)?;
    let path = write_feedback(Path::new(&path), &words)?;
    let file = path.display();

    println!("Created {file}");
    println!();
    println!("The item belongs to the repository it was written into, so it is read");
    println!("and closed there. Nothing is committed and the file was not opened.");

    Ok(())
}

/// Reads the words from the one place they were given, and refuses the run
/// that would write an empty `## Feedback`.
///
/// The empty text is one error however it arrived, since the run that writes
/// it is the run that had nothing to say, and which flag was typed is not the
/// part to tell the writer about.
fn feedback_words(message: Option<String>, source: Option<String>) -> Result<String, String> {
    if message.is_some() && source.is_some() {
        return Err(
            r"`--message` and `--file` cannot be used together, since which one was meant
is not something this command can tell. Give the words one way."
                .to_owned(),
        );
    }

    let words = match (message, source) {
        (Some(words), _) => words,
        (None, Some(source)) => std::fs::read_to_string(&source).map_err(|e| {
            format!(
                r"failed to read the words from `{source}`: {e}

Check the path, or leave `--file` out to type the words instead."
            )
        })?,
        (None, None) => read_stdin()?,
    };

    let words = words.trim();
    if words.is_empty() {
        return Err(
            r"the words are empty, so the item would have nothing in it. Say what the
person said: with `--message`, with `--file`, or on standard input."
                .to_owned(),
        );
    }
    Ok(words.to_owned())
}

/// Reads the words from standard input, saying so first when it is a terminal.
///
/// At a terminal the read looks like a hang, and one line on standard error is
/// what takes the silence away. A pipe is somebody already sending, so nothing
/// is written for it -- a line there would land in the output of whatever is
/// being piped.
fn read_stdin() -> Result<String, String> {
    use std::io::{IsTerminal, Read};

    let stdin = std::io::stdin();
    if stdin.is_terminal() {
        eprintln!("Reading the words from standard input. End them with Ctrl-D.");
    }
    let mut words = String::new();
    stdin
        .lock()
        .read_to_string(&mut words)
        .map_err(|e| format!("failed to read the words from standard input: {e}"))?;
    Ok(words)
}

/// Writes the feedback item under `root`, and returns the path.
///
/// The name is the day and the second, with no slug: a slug is a summary, and
/// this run has not read the words yet. The title line comes out of the file
/// for the same reason, since its content would be the first line of the
/// section a little higher up.
fn write_feedback(root: &Path, words: &str) -> Result<PathBuf, String> {
    let template = nokori::feedback_template()?;

    check_backlog_at(root)?;

    let path = root.join(nokori::feedback_name(&now()?));
    if path.exists() {
        return Err(format!(
            r"`{}` already exists, so an item was written in this second already.
Wait a second and run the command again; if it was this run, nothing was lost.",
            path.display()
        ));
    }

    let content = nokori::feedback_content(template, words)?;
    std::fs::write(&path, content)
        .map_err(|e| format!("failed to write `{}`: {e}", path.display()))?;
    Ok(path)
}

/// Says which way `root` is not a repository with a backlog, with a next step
/// for each.
///
/// The path is the one thing the command cannot help with -- where another
/// repository is, only somebody who knows does -- so every way of getting it
/// wrong says which way it was.
fn check_backlog_at(root: &Path) -> Result<(), String> {
    if !root.is_dir() {
        return Err(format!(
            r"`{}` is not a directory, so there is no repository to write the item in.
Give the path of the directory that holds that repository's `{}/`, as
this command read it -- a relative path is read from where you ran `nokori`.",
            root.display(),
            nokori::BACKLOG_DIR
        ));
    }

    if !root.join(nokori::BACKLOG_DIR).join("README.md").is_file() {
        return Err(format!(
            r"`{}` has no `{}/README.md`, so its backlog is not set up.

Run `nokori init` in that directory, or give the path of a repository that has
one. Whether to make a backlog there is that repository's decision, so this
command does not make it.",
            root.display(),
            nokori::BACKLOG_DIR
        ));
    }

    // The same three parts `forest` asks of a directory before it reads one, so
    // that the command that accepts a backlog and the one that reads it agree
    // on what a backlog is.
    for (dir, what) in [
        (nokori::OPEN_DIR, "an open item goes"),
        (nokori::CLOSED_DIR, "a closed item goes"),
    ] {
        if !root.join(dir).is_dir() {
            return Err(format!(
                r"`{}` has a `{}/README.md` but no `{}/`, so its layout is
not the one this version of nokori writes.

`{}/` is where {}. If `{}/` was made by an older
nokori, `nokori --version` here will say which one this run is.",
                root.display(),
                nokori::BACKLOG_DIR,
                dir,
                dir,
                what,
                nokori::BACKLOG_DIR
            ));
        }
    }

    Ok(())
}

fn run_check(mut args: noargs::RawArgs) -> noargs::Result<()> {
    // Any number of items, in the order given. The name says `[ITEM]...` for
    // the help text, as `noargs` spells zero or more; a missing first one is
    // not an error, since the run without one is the run that checks every
    // open item.
    let item_arg = noargs::arg("[ITEM]...").doc(
        "Items to check, given as their paths. With none, every item in `backlog/open/` is checked.",
    );
    let mut files = Vec::<PathBuf>::new();
    while let Some(file) = item_arg
        .take(&mut args)
        .present_and_then(|a| a.value().parse())?
    {
        files.push(file);
    }

    if let Some(help) = args.finish()? {
        print!("{help}");
        return Ok(());
    }

    // No argument is the same run with the open items as the list, so it is one
    // loop either way. The run says which items it answered for, since those
    // were not the ones it was handed.
    if files.is_empty() {
        println!(
            "No item was given, so every item in `{}/` is checked.",
            nokori::OPEN_DIR
        );
        files = open_item_files(Path::new("."))?;
        if files.is_empty() {
            eprintln!(
                "No item is open: `{}/` has nothing in it but its README.",
                nokori::OPEN_DIR
            );
            return Ok(());
        }
        // The line above is the run speaking, so the first item follows it
        // directly; the blank line keeps the two apart.
        println!();
    }

    // Stops at the first item with something left to write. Stopping is what
    // keeps the exit status meaningful: an item is either written or it is not,
    // and a run that named the unwritten ones and still exited zero would be a
    // status a script could not read. An item that *is* written is not a reason
    // to stop, so a list of written items prints one `close` per item and ends.
    for (i, file) in files.iter().enumerate() {
        if i > 0 {
            println!();
        }
        check_one(file)?;
    }
    Ok(())
}

/// Checks one item and prints what it says: what is left to write, or the
/// `close` that the file is ready for.
fn check_one(file: &Path) -> noargs::Result<()> {
    // The text is read only for a file, since a path that is not one is
    // refused before its content would be used, and reading it would only
    // replace the core's message with an I/O error.
    let content = match file.is_file() {
        true => Some(
            std::fs::read_to_string(file)
                .map_err(|e| format!("failed to read `{}`: {e}", file.display()))?,
        ),
        false => None,
    };
    let exists = |p: &Path| p.exists();
    // The core reports the file by name, so it is handed the path as text.
    // Nothing else reads it: what the core decides is done on the content and
    // on the paths the links resolve to.
    let file = file.to_string_lossy();
    let report = nokori::check_item(nokori::ItemSource {
        file: &file,
        is_file: content.is_some(),
        content: content.as_deref().unwrap_or(""),
        exists: &exists,
    })?;

    println!(
        "{file} is written, so it can be closed once `{}`",
        nokori::OUTCOME_SECTION
    );
    println!("says what happened:");
    println!();
    println!("  nokori close {file}");

    // Only on the run where the outcome is already there, which is the run
    // just before the close. Said any earlier it would be printed to somebody
    // who is still going to rewrite a section, and a sentence that arrives
    // before it is true is a sentence the reader learns to skip.
    if report.outcome_written {
        println!();
        println!(
            "The outcome is written, so this is the last time `check` is needed:\n\
             `close` makes the same checks, and running this one first says nothing\n\
             that it would not."
        );
    }

    Ok(())
}

fn run_close(mut args: noargs::RawArgs) -> noargs::Result<()> {
    let file: String = noargs::arg("<ITEM>")
        .doc("Item to close, given as its path")
        .example("backlog/open/20250101-bug-panic-on-empty-input.md")
        .take(&mut args)
        .then(|a| a.value().parse())?;

    if let Some(help) = args.finish()? {
        print!("{help}");
        return Ok(());
    }

    let (closed, broken) = close_item(&file)?;

    println!("Links checked; the move will not break one in the file.");
    println!("Closed {}", closed.display());
    if !broken.is_empty() {
        print_linking_open_items(&broken);
    }
    println!();
    println!("Commit the move, and leave the file as it is from then on:");
    println!(
        "`{}` is a record, so later work cites it rather than editing it.",
        nokori::CLOSED_DIR
    );

    Ok(())
}

/// Says which open items link the one that just moved, so their links can be
/// repaired. The list is gathered before the move, while the links still
/// resolve; after it they would read as broken files rather than as links that
/// were right until now.
fn print_linking_open_items(broken: &[PathBuf]) {
    println!();
    if broken.len() == 1 {
        println!("An open item links it and would break. Update it:");
    } else {
        println!(
            "{} open items link it and would break. Update them:",
            broken.len()
        );
    }
    for path in broken {
        println!("  {}", path.display());
    }
}

/// Reads `file`, hands the decision to the core, and performs the move it
/// asks for. Returns where the item is now, and the open items whose links to
/// it the move broke.
fn close_item(file: &str) -> Result<(PathBuf, Vec<PathBuf>), String> {
    let path = Path::new(file);
    let content = match path.is_file() {
        true => Some(
            std::fs::read_to_string(path).map_err(|e| format!("failed to read `{file}`: {e}"))?,
        ),
        false => None,
    };
    let exists = |p: &Path| p.exists();
    let read = |p: &Path| std::fs::read_to_string(p).ok();
    let decision = nokori::close_item(nokori::CloseSource {
        file,
        is_file: content.is_some(),
        content: content.as_deref().unwrap_or(""),
        exists: &exists,
        read: &read,
    })?;

    let source = decision.source();
    let destination = decision.destination();
    // Read before the move, since the links being gathered are the ones the
    // move is about to break.
    let items = read_items(Path::new("."))?;
    let broken = nokori::open_items_linking(source, &items);
    std::fs::create_dir_all(nokori::CLOSED_DIR)
        .map_err(|e| format!("failed to create `{}`: {e}", nokori::CLOSED_DIR))?;
    std::fs::rename(source, destination).map_err(|e| {
        format!(
            "failed to move `{}` to `{}`: {e}",
            source.display(),
            destination.display()
        )
    })?;

    Ok((destination.to_path_buf(), broken))
}

/// Files `backlog/closed/` away under `backlog/archive/<YYYYMMDD>/closed/`.
///
/// The day is the one `date` gives, so a group is named for the run that
/// filed it and the groups sort by day. A day already taken is refused rather
/// than merged into: two archives on one day is more than the purpose asks.
/// Nothing is moved if `backlog/closed/` is not there or holds no item, and no
/// link is checked: the links that break are the open side's, and that side
/// is still edited.
fn run_archive(args: noargs::RawArgs) -> noargs::Result<()> {
    if let Some(help) = args.finish()? {
        print!("{help}");
        return Ok(());
    }

    let date = now()?.date;
    let source = Path::new(nokori::CLOSED_DIR);
    if !source.is_dir() {
        return Err(format!(
            r"`{}/` is not there, so there is no closed backlog to file away.",
            nokori::CLOSED_DIR
        )
        .into());
    }

    let closed_items = item_files_in(source, nokori::CLOSED_DIR)?;
    if closed_items.is_empty() {
        println!(
            "`{}/` holds no item to file away, so nothing was moved.",
            nokori::CLOSED_DIR
        );
        return Ok(());
    }

    let group = Path::new(nokori::ARCHIVE_DIR).join(&date);
    let destination = group.join("closed");
    if destination.exists() {
        return Err(format!(
            r"`{}` is already there, so there is a group for this day.
Filing twice on one day is not merged into; run the command again tomorrow.",
            destination.display()
        )
        .into());
    }

    std::fs::create_dir_all(Path::new(nokori::ARCHIVE_DIR).join(&date))
        .map_err(|e| format!("failed to create `{}`: {e}", group.display()))?;
    // `archive/` gets a README the first time a group is filed, so that the
    // directory says what the groups are. `init` does not write one: a
    // backlog that never archives would have a directory for nothing. One
    // already there is the user's, and is left alone.
    let archive_readme = Path::new(nokori::ARCHIVE_DIR).join("README.md");
    if !archive_readme.exists() {
        std::fs::write(&archive_readme, nokori::ARCHIVE_README_TEMPLATE)
            .map_err(|e| format!("failed to write `{}`: {e}", archive_readme.display()))?;
    }
    // The README of `backlog/closed/` is not an item and does not belong to a
    // group: it is the closed directory's note on the directory, and the
    // fresh `backlog/closed/` gets a new one below.
    let readme = source.join("README.md");
    if readme.is_file() {
        std::fs::remove_file(&readme)
            .map_err(|e| format!("failed to remove `{}`: {e}", readme.display()))?;
    }
    std::fs::rename(source, &destination).map_err(|e| {
        format!(
            "failed to move `{}` to `{}`: {e}",
            source.display(),
            destination.display()
        )
    })?;

    // `closed/` is a place an item goes, and a backlog without it is one the
    // layout check refuses. The fresh one is made the way `init` makes it,
    // README and all; the group holds none, since there is no closed directory
    // of its own for a README to describe.
    std::fs::create_dir_all(nokori::CLOSED_DIR)
        .map_err(|e| format!("failed to create `{}`: {e}", nokori::CLOSED_DIR))?;
    std::fs::write(
        Path::new(nokori::CLOSED_DIR).join("README.md"),
        nokori::CLOSED_README_TEMPLATE,
    )
    .map_err(|e| format!("failed to write `{}/README.md`: {e}", nokori::CLOSED_DIR))?;

    println!(
        "Archived {} into {}",
        source.display(),
        destination.display()
    );
    println!();
    println!(
        "Commit the move. `{}/` is a fresh directory for the next closed items; `check`",
        nokori::CLOSED_DIR
    );
    println!("reports the open items whose links to the moved ones are now broken.");

    Ok(())
}

/// The item files directly in `dir`, named relative to the repository root as
/// `relative`, sorted by path.
fn item_files_in(dir: &Path, relative: &str) -> Result<Vec<PathBuf>, String> {
    let entries =
        std::fs::read_dir(dir).map_err(|e| format!("failed to read `{}`: {e}", dir.display()))?;
    let mut files = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| format!("failed to read `{}`: {e}", dir.display()))?;
        let name = entry.file_name();
        let path = Path::new(relative).join(&name);
        if nokori::is_item_path(&nokori::normalize(&path)) {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}

fn run_tree(mut args: noargs::RawArgs) -> noargs::Result<()> {
    let closed_hops: usize = noargs::opt("closed-hops")
        .ty("N")
        .doc("How many hops of links out of a closed item to follow. With none, none are followed.")
        .default("0")
        .take(&mut args)
        .then(|a| a.value().parse())?;
    // Any number of items, in the order given. The name says `[ITEM]...` for
    // the help text, as `noargs` spells zero or more; a missing first one is
    // not an error, since the run without one is the run that walks every open
    // item.
    let item_arg = noargs::arg("[ITEM]...").doc(
        "Items to start from, given as their paths. With none, every item in `backlog/open/` is walked.",
    );
    let mut files = Vec::<PathBuf>::new();
    while let Some(file) = item_arg
        .take(&mut args)
        .present_and_then(|a| a.value().parse())?
    {
        files.push(file);
    }

    if let Some(help) = args.finish()? {
        print!("{help}");
        return Ok(());
    }

    let items = read_items(Path::new("."))?;

    // No argument is the same run with the open items as the list, so it is one
    // walk either way. The run says which items it answered for, since those
    // were not the ones it was handed.
    let defaulted = files.is_empty();
    if defaulted {
        println!("No item was given, so every open item is walked.");
        files = open_item_files(Path::new("."))?;
        if files.is_empty() {
            eprintln!(
                "No item is open: `{}/` has nothing in it but its README.",
                nokori::OPEN_DIR
            );
            return Ok(());
        }
        // The line above is the run speaking, so the tree follows it directly;
        // the blank line keeps the two apart.
        println!();
    }

    let tree = nokori::tree_command(&files, &items, closed_hops)?;

    // Written in one go through a locked handle. A run with no argument walks
    // every open item, and its text can be long enough that one `write_all` is
    // both cheaper and kinder than a line-by-line print.
    let mut stdout = std::io::stdout().lock();
    stdout
        .write_all(tree.as_str().as_bytes())
        .map_err(|e| format!("failed to write the tree: {e}"))?;

    Ok(())
}

fn run_forest(args: noargs::RawArgs) -> noargs::Result<()> {
    if let Some(help) = args.finish()? {
        print!("{help}");
        return Ok(());
    }

    // Nothing is an error here, not even finding no backlog. A directory that
    // holds none is a directory `forest` was not the command for, and saying so
    // with an empty output is what lets the command be run in any directory.
    let backlogs = find_backlogs(Path::new("."))?;
    let mut blocks = Vec::with_capacity(backlogs.len());
    for root in &backlogs {
        let items = read_items(root)?;
        let files = open_item_files(root)?;
        let refs: Vec<&nokori::Item> = files
            .iter()
            .filter_map(|file| items.iter().find(|item| &item.path == file))
            .collect();
        if root == Path::new(".") {
            blocks.push(nokori::Block::at_home(&refs, &items));
        } else {
            blocks.push(nokori::Block::new(root, &refs, &items));
        }
    }

    let mut stdout = std::io::stdout().lock();
    stdout
        .write_all(nokori::forest_of(&blocks).as_bytes())
        .map_err(|e| format!("failed to write the forest: {e}"))?;

    Ok(())
}

/// The directories under `start` that hold a backlog, in path order.
///
/// `start` itself is one when it holds a backlog; otherwise the search is one
/// level down and no further. One level is the depth of the arrangement worth
/// naming -- a directory holding its projects -- and a deeper search finds the
/// `backlog/` inside test fixtures and vendored code, which are not records
/// anybody is working on. A directory that holds a backlog is not looked
/// inside, since its subdirectories belong to it.
fn find_backlogs(start: &Path) -> Result<Vec<PathBuf>, String> {
    if is_backlog(start) {
        return Ok(vec![start.to_path_buf()]);
    }

    let entries = match std::fs::read_dir(start) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(format!("failed to read `{}`: {e}", start.display())),
    };

    let mut found = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| format!("failed to read `{}`: {e}", start.display()))?;
        // `file_type` does not follow a symlink, which is what keeps a link to a
        // parent directory from making the search go round.
        let kind = entry
            .file_type()
            .map_err(|e| format!("failed to read `{}`: {e}", entry.path().display()))?;
        if !kind.is_dir() {
            continue;
        }
        let path = start.join(entry.file_name());
        if is_backlog(&path) {
            found.push(path);
        }
    }
    found.sort();
    Ok(found)
}

/// Says whether `dir` holds a backlog: the three things `nokori init` writes,
/// which is the test `feedback` makes of the directory it writes into.
///
/// All three rather than `README.md` and `open/` alone, so that the command
/// that reads a backlog and the one that writes into it agree on what one is.
/// A directory without `closed/` is one `init` never finished, and nothing
/// removes it once it is there.
fn is_backlog(dir: &Path) -> bool {
    dir.join(nokori::BACKLOG_DIR).join("README.md").is_file()
        && dir.join(nokori::OPEN_DIR).is_dir()
        && dir.join(nokori::CLOSED_DIR).is_dir()
}

/// The files in `backlog/open/`, sorted by path: the items walked when `tree`
/// is given none.
///
/// Only the open half is read: the closed items are what an open one needs, and
/// a run that walked them as roots too would print the whole backlog every time.
/// A directory that is not there is a backlog with nothing open, not a reason
/// to refuse the walk.
fn open_item_files(root: &Path) -> Result<Vec<PathBuf>, String> {
    let dir = root.join(nokori::OPEN_DIR);
    let entries = match std::fs::read_dir(&dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(format!("failed to read `{}`: {e}", dir.display())),
    };

    let mut files = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| format!("failed to read `{}`: {e}", dir.display()))?;
        let name = entry.file_name();
        // Relative to the backlog, as `read_items` reads them.
        let path = Path::new(nokori::OPEN_DIR).join(&name);
        if nokori::is_item_path(&nokori::normalize(&path)) {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}

/// Reads every item under `backlog/open/`, `backlog/closed/` and the `closed/`
/// of each group of `backlog/archive/` in `root`, with the links each one
/// holds, keyed by the path the links are resolved against.
///
/// The paths are relative to `root` rather than to where the run was started,
/// so that one backlog is read the same way wherever it is found. A link that
/// leaves the backlog is dropped with the rest that are not item paths: two
/// backlogs are two records, and the walk stays inside the one it is reading.
///
/// Nothing is cached between runs: a link from a closed item is a relation like
/// any other, and a copy of the graph would be right until somebody edited a
/// file.
fn read_items(root: &Path) -> Result<Vec<nokori::Item>, String> {
    let mut items = Vec::new();
    let mut places = vec![
        PathBuf::from(nokori::OPEN_DIR),
        PathBuf::from(nokori::CLOSED_DIR),
    ];
    places.extend(group_closed_dirs());
    for state in places {
        let dir = root.join(&state);
        let entries = match std::fs::read_dir(&dir) {
            Ok(entries) => entries,
            // A directory that is not there holds no item, and a backlog with
            // nothing closed yet has no `closed/`. That is a backlog with
            // fewer relations in it, not a reason to refuse the walk.
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => return Err(format!("failed to read `{}`: {e}", dir.display())),
        };
        for entry in entries {
            let entry = entry.map_err(|e| format!("failed to read `{}`: {e}", dir.display()))?;
            let name = entry.file_name().to_string_lossy().into_owned();
            if name == "README.md" || !Path::new(&name).extension().is_some_and(|e| e == "md") {
                continue;
            }
            let on_disk = dir.join(&name);
            let content = std::fs::read_to_string(&on_disk)
                .map_err(|e| format!("failed to read `{}`: {e}", on_disk.display()))?;
            // Relative to the backlog, so that a backlog read from anywhere
            // gives the same paths to the walk.
            let path = state.join(&name);
            items.push(item_from(&path, &name, &content));
        }
    }
    Ok(items)
}

/// The `closed/` directories of the groups of `backlog/archive/`, relative to
/// the repository root, in path order.
///
/// A group is a directory with a `closed/` in it: nokori reads the groups from
/// the path rather than from a list, so there is nothing to configure and a
/// group filed by hand is read as well. A `archive/` that is not there, and a
/// directory in it without a `closed/`, hold no item and are skipped.
fn group_closed_dirs() -> Vec<PathBuf> {
    let archive = Path::new(nokori::ARCHIVE_DIR);
    let entries = match std::fs::read_dir(archive) {
        Ok(entries) => entries,
        Err(_) => return Vec::new(),
    };
    let mut dirs = Vec::new();
    for entry in entries.flatten() {
        if !entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            continue;
        }
        let group = archive.join(entry.file_name());
        if group.join("closed").is_dir() {
            dirs.push(group.join("closed"));
        }
    }
    dirs.sort();
    dirs
}

/// Builds an item from its path and text: the label a line prints, and the
/// items it links as resolved paths.
///
/// A link that is not a path in this repository, and one that does not name an
/// item, is dropped: the walk is of the item graph, and a link to a source file
/// in a `Summary` is prose rather than part of it.
fn item_from(path: &Path, name: &str, content: &str) -> nokori::Item {
    let here = path.parent().unwrap_or_else(|| Path::new("."));
    let links = nokori::links(content)
        .into_iter()
        .filter(|link| !nokori::is_external(&link.target))
        .map(|link| nokori::target_path(here, &link.target))
        .filter(|target| nokori::is_item_path(target))
        .collect();
    nokori::Item {
        path: nokori::normalize(path),
        name: nokori::item_label(name),
        links,
    }
}

fn run_explain(mut args: noargs::RawArgs) -> noargs::Result<()> {
    let topic = noargs::arg("[TOPIC]")
        .doc("Topic to explain (`overview`, `kinds`, `flow`, `references`, or `feedback`)")
        .example("kinds")
        .take(&mut args)
        .present();
    let topic: Option<String> = topic.map(|a| a.value().parse()).transpose()?;

    if let Some(help) = args.finish()? {
        print!("{help}");
        return Ok(());
    }

    // With no topic, the list itself is the answer: it is short enough to print
    // whole, and `overview` comes first so that a reader who asked for nothing
    // in particular is handed the one to read first.
    let Some(topic) = topic else {
        println!("The topics are:");
        println!();
        for (name, _) in nokori::TOPICS {
            println!("- {name}");
        }
        println!();
        println!("Run `nokori explain <topic>` for one of them.");
        return Ok(());
    };

    let Some(text) = nokori::topic(&topic) else {
        let known: Vec<&str> = nokori::TOPICS.iter().map(|(t, _)| *t).collect();
        return Err(format!(
            r"`{topic}` is not a topic. The topics are: {}.

A topic is the material behind the commands, not the usage of one: run
`nokori --help` for the commands, and `nokori <command> --help` for one of
them.",
            known.join(", ")
        )
        .into());
    };

    print!("{text}");

    Ok(())
}

fn create_item(kind: &str, slug: &str) -> Result<PathBuf, String> {
    // `item_name` checks the kind and the slug, and refuses with the list of
    // kinds when it does not know one, so this lookup cannot fail after it.
    let path = nokori::item_name(&now()?, kind, slug)?;
    let template =
        nokori::template_for(kind).ok_or_else(|| format!("`{kind}` is not a known kind."))?;

    if !Path::new(nokori::BACKLOG_DIR).join("README.md").is_file() {
        return Err(format!(
            r"`{}/README.md` does not exist, so this repository has no
backlog yet. Run `nokori init` first.",
            nokori::BACKLOG_DIR
        ));
    }

    if path.exists() {
        return Err(format!(
            r"`{}` already exists, so an item with that kind and slug was created
today. Pick another slug, or edit the existing file.",
            path.display()
        ));
    }

    std::fs::write(&path, template)
        .map_err(|e| format!("failed to write `{}`: {e}", path.display()))?;
    Ok(path)
}

/// The day and the time, read from `date` in one run so that a name made of
/// both is of one moment.
///
/// `date` is called rather than a crate being added for it: the tool already
/// leans on the machine for its clock, and a dependency for two format strings
/// is more to keep up to date than it is to save.
fn now() -> Result<nokori::Clock, String> {
    let output = std::process::Command::new("date")
        .arg("+%Y%m%d %H%M%S")
        .output()
        .map_err(|e| format!("failed to run `date`: {e}"))?;
    if !output.status.success() {
        let message = "`date` failed, so the date and the time could not be read";
        return Err(message.to_owned());
    }
    let text = String::from_utf8(output.stdout)
        .map_err(|e| format!("`date` printed non-UTF-8 text: {e}"))?;
    let text = text.trim();
    let (date, time) = text
        .split_once(' ')
        .ok_or_else(|| format!("`date` printed `{text}`, which is not a date and a time"))?;
    Ok(nokori::Clock {
        date: date.to_owned(),
        time: time.to_owned(),
    })
}

fn init_backlog() -> Result<(), String> {
    let backlog_readme = Path::new(nokori::BACKLOG_DIR).join("README.md");
    if backlog_readme.exists() {
        return Err(format!(
            r"`{}` already exists, so `{}/` is already set up in
this repository. There is nothing left for `init` to do; you can start
creating items now (see `nokori create --help`).

If this `{}/` belongs to something else, rename it and run `nokori init`
again, or run `nokori` from another directory to use a different one.",
            backlog_readme.display(),
            nokori::BACKLOG_DIR,
            nokori::BACKLOG_DIR
        ));
    }

    for (path, template) in nokori::README_FILES {
        let path = Path::new(path);
        let dir = path
            .parent()
            .expect("a README path should have a parent directory");
        std::fs::create_dir_all(dir)
            .map_err(|e| format!("failed to create `{}`: {e}", dir.display()))?;
        std::fs::write(path, template)
            .map_err(|e| format!("failed to write `{}`: {e}", path.display()))?;
    }
    Ok(())
}

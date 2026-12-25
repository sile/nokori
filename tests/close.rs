use std::path::Path;
use std::process::Command;

fn nokori(dir: &Path, args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_nokori"))
        .args(args)
        .current_dir(dir)
        .output()
        .expect("failed to run nokori")
}

fn git(dir: &Path, args: &[&str]) {
    let output = Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .expect("failed to run git");
    assert!(output.status.success(), "git {args:?}: {output:?}");
}

fn temp_dir(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "nokori-test-close-{name}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock before epoch")
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).expect("failed to create temp dir");
    git(&dir, &["init", "--quiet"]);
    git(&dir, &["config", "user.email", "test@example.com"]);
    git(&dir, &["config", "user.name", "Test"]);
    dir
}

/// Sets up a repository with one item, written out and committed.
fn repo_with_item(name: &str, body: &str) -> (std::path::PathBuf, String) {
    let dir = temp_dir(name);
    assert!(nokori(&dir, &["init"]).status.success());
    let output = nokori(&dir, &["create", "bug", "done-thing"]);
    assert!(output.status.success(), "{output:?}");

    let name = std::fs::read_dir(dir.join("backlog/open"))
        .expect("failed to read the open dir")
        .map(|e| e.expect("failed to read entry").file_name())
        .map(|n| n.to_string_lossy().into_owned())
        .find(|n| n != "README.md")
        .expect("create made no item");
    let item = format!("backlog/open/{name}");
    std::fs::write(dir.join(&item), body).expect("failed to write item");

    git(&dir, &["add", "."]);
    git(&dir, &["commit", "--quiet", "-m", "add item"]);
    (dir, item)
}

const FINISHED: &str =
    "# Bug: empty input panics\n\n## Summary\n\nIt panics.\n\n## Outcome\n\nFixed in abc1234.\n";

#[test]
fn archive_files_the_closed_dir_under_a_group_named_for_today() {
    let dir = temp_dir("archive");
    assert!(nokori(&dir, &["init"]).status.success());
    std::fs::create_dir_all(dir.join("backlog/closed")).expect("failed to create backlog/closed");
    std::fs::write(dir.join("backlog/closed/20250101-bug-done.md"), FINISHED)
        .expect("failed to write the closed item");
    std::fs::write(dir.join("backlog/open/20250201-bug-now.md"), FINISHED)
        .expect("failed to write the open item");

    let output = nokori(&dir, &["archive"]);
    assert!(output.status.success(), "{output:?}");

    // `closed/` moved, `open/` stayed, and the group is the day's name.
    assert!(!dir.join("backlog/closed/20250101-bug-done.md").exists());
    assert!(dir.join("backlog/open/20250201-bug-now.md").exists());
    // `archive/` holds the README and the groups, and a group is a directory.
    let groups: Vec<_> = std::fs::read_dir(dir.join("backlog/archive"))
        .expect("failed to read archive")
        .filter(|e| {
            e.as_ref()
                .expect("entry")
                .file_type()
                .expect("type")
                .is_dir()
        })
        .map(|e| e.expect("entry").file_name())
        .collect();
    assert_eq!(groups.len(), 1, "{groups:?}");
    let group = groups[0].to_string_lossy().into_owned();
    assert_eq!(group.len(), 8, "{group}");
    assert!(group.chars().all(|c| c.is_ascii_digit()), "{group}");
    assert!(
        dir.join("backlog/archive")
            .join(&group)
            .join("closed/20250101-bug-done.md")
            .is_file()
    );

    // The old README is not an item and a group holds no README of its own.
    assert!(
        !dir.join("backlog/archive")
            .join(&group)
            .join("closed/README.md")
            .exists()
    );

    // `archive/` says what the groups are, and is written once, short, with
    // the rest left to the command's help as the other READMEs are.
    let archive_readme = dir.join("backlog/archive/README.md");
    assert!(archive_readme.is_file());
    let content = std::fs::read_to_string(&archive_readme).expect("failed to read archive README");
    assert!(content.contains("nokori archive --help"), "{content}");

    // The fresh `backlog/closed/` is made the way `init` makes it: the
    // directory and its README, so that the layout check still finds a
    // backlog after the move.
    assert!(dir.join("backlog/closed").is_dir());
    assert!(dir.join("backlog/closed/README.md").is_file());

    // The next batch grows in a fresh `backlog/closed/`, and a second run on
    // the same day is refused rather than merged into.
    std::fs::create_dir_all(dir.join("backlog/closed")).expect("failed to create backlog/closed");
    std::fs::write(dir.join("backlog/closed/20250102-bug-more.md"), FINISHED)
        .expect("failed to write the closed item");
    let output = nokori(&dir, &["archive"]);
    assert!(!output.status.success(), "{output:?}");

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

#[test]
fn archive_with_nothing_closed_says_so_and_succeeds() {
    let (dir, _item) = repo_with_item("archive-empty", FINISHED);
    // `create` writes into `backlog/open/`, and the fixture has no `closed/`
    // until something is closed, so the success case is the one with a
    // `closed/` that holds no item.
    std::fs::create_dir_all(dir.join("backlog/closed")).expect("failed to create backlog/closed");

    let output = nokori(&dir, &["archive"]);
    assert!(output.status.success(), "{output:?}");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("nothing was moved"), "{stdout}");
    assert!(dir.join("backlog/closed").is_dir());

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

#[test]
fn check_reports_an_open_item_whose_link_to_a_group_item_does_not_resolve() {
    // The move into a group breaks the open side's links, and `check` is what
    // reports them: the closed side is not edited, but the open one still is.
    let dir = temp_dir("archive-breaks");
    assert!(nokori(&dir, &["init"]).status.success());
    std::fs::write(
        dir.join("backlog/open/20250201-bug-now.md"),
        "# Bug: now\n\n## Summary\n\nSee [bug-done](../closed/20250101-bug-done.md).\n\n## Outcome\n\n",
    )
    .expect("failed to write the open item");
    std::fs::create_dir_all(dir.join("backlog/archive/20250101/closed"))
        .expect("failed to create the group");
    std::fs::write(
        dir.join("backlog/archive/20250101/closed/20250101-bug-done.md"),
        FINISHED,
    )
    .expect("failed to write the closed item");

    let output = nokori(&dir, &["check", "backlog/open/20250201-bug-now.md"]);
    assert!(!output.status.success(), "{output:?}");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("not a file"), "{stderr}");

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

#[test]
fn check_accepts_an_open_item_linking_a_group_item_by_its_path() {
    let dir = temp_dir("archive-links");
    assert!(nokori(&dir, &["init"]).status.success());
    std::fs::write(
        dir.join("backlog/open/20250201-bug-now.md"),
        "# Bug: now\n\n## Summary\n\nSee [bug-done](../archive/20250101/closed/20250101-bug-done.md).\n\n## Outcome\n\n",
    )
    .expect("failed to write the open item");
    std::fs::create_dir_all(dir.join("backlog/archive/20250101/closed"))
        .expect("failed to create the group");
    std::fs::write(
        dir.join("backlog/archive/20250101/closed/20250101-bug-done.md"),
        FINISHED,
    )
    .expect("failed to write the closed item");

    let output = nokori(&dir, &["check", "backlog/open/20250201-bug-now.md"]);
    assert!(output.status.success(), "{output:?}");

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

#[test]
fn close_refuses_a_link_that_names_a_group_item_as_if_it_were_in_closed() {
    // The link resolves from `open/` today because the file is in a group?
    // No -- `../closed/x.md` names `backlog/closed/x.md`, which is not where
    // the group item is. So the link is wrong now and again after the move.
    let (dir, item) = repo_with_item(
        "group-wrong",
        "# Bug: empty input panics\n\n## Summary\n\nSee [bug-done](../closed/20250101-bug-done.md).\n\n## Outcome\n\nFixed in abc1234.\n",
    );
    std::fs::create_dir_all(dir.join("backlog/archive/20250101/closed"))
        .expect("failed to create the group");
    std::fs::write(
        dir.join("backlog/archive/20250101/closed/20250101-bug-done.md"),
        FINISHED,
    )
    .expect("failed to write the closed item");

    let output = nokori(&dir, &["close", &item]);
    assert!(!output.status.success(), "{output:?}");

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

#[test]
fn close_moves_a_finished_item() {
    let (dir, item) = repo_with_item("moves", FINISHED);

    let output = nokori(&dir, &["close", &item]);
    assert!(output.status.success(), "{output:?}");
    assert!(!dir.join(&item).exists(), "item was left in backlog/");

    let closed = dir
        .join("backlog/closed")
        .join(item.trim_start_matches("backlog/open/"));
    assert!(closed.is_file(), "{} is missing", closed.display());

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

#[test]
fn close_refuses_an_item_with_a_cut_comment() {
    let body = "# Bug: x\n\n## Summary\n\nIt panics.\n\n\
                   ## Outcome`: they are still part of the proposal.\n\n\
                   Delete this comment once the section is here. -->\n\n\
                   ## Outcome\n\nFixed.\n";
    let (dir, item) = repo_with_item("orphan-close", body);

    let output = nokori(&dir, &["close", &item]);
    assert!(!output.status.success(), "close should have failed");
    assert!(dir.join(&item).exists(), "item was moved anyway");

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("`-->` that no `<!--` opens"), "{stderr}");

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

#[test]
fn close_refuses_an_item_with_a_todo() {
    let body = "# Bug: x\n\n## Summary\n\n<!-- NOKORI_TODO: say what is broken. -->\n\n## Outcome\n\nFixed.\n";
    let (dir, item) = repo_with_item("todo", body);

    let output = nokori(&dir, &["close", &item]);
    assert!(!output.status.success(), "close should have failed");
    assert!(dir.join(&item).exists(), "item was moved anyway");

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("## Summary"), "{stderr}");

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

#[test]
fn close_ignores_a_todo_written_in_the_body() {
    // The marker is `NOKORI_TODO:` so that a report may name a `TODO` in the
    // code without the item reading as unfinished.
    let body = "# Bug: x\n\n## Summary\n\nAn old `TODO:` was left in `src/lib.rs`,\nand nothing reads it as unfinished work.\n\n## Outcome\n\nFixed in abc1234.\n";
    let (dir, item) = repo_with_item("body-todo", body);

    let output = nokori(&dir, &["close", &item]);
    assert!(output.status.success(), "{output:?}");

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

#[test]
fn close_ignores_a_marker_written_in_prose() {
    // An item may write *about* the marker -- a report on this check is one --
    // so a marker in a sentence is not a section left unfinished.
    let body = "# Bug: x\n\n## Summary\n\n`close` refuses a file that has any `NOKORI_TODO:` left,\nwhich is what this sentence says about it.\n\n## Outcome\n\nFixed in abc1234.\n";
    let (dir, item) = repo_with_item("prose-marker", body);

    let output = nokori(&dir, &["close", &item]);
    assert!(output.status.success(), "{output:?}");

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

#[test]
fn close_refuses_an_empty_outcome() {
    let body = "# Bug: x\n\n## Summary\n\nIt panics.\n\n## Outcome\n\n";
    let (dir, item) = repo_with_item("empty-outcome", body);

    let output = nokori(&dir, &["close", &item]);
    assert!(!output.status.success(), "close should have failed");
    assert!(dir.join(&item).exists(), "item was moved anyway");

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

#[test]
fn close_moves_an_uncommitted_item() {
    // The `## Outcome` is written by whoever closes the item, so the edit and
    // the move are the same commit. `close` asks nothing of git, which is
    // what lets it be one commit instead of two.
    let (dir, item) = repo_with_item("dirty", FINISHED);
    std::fs::write(dir.join(&item), "# Bug: x\n\n## Outcome\n\nEdited.\n")
        .expect("failed to edit item");

    let output = nokori(&dir, &["close", &item]);
    assert!(output.status.success(), "{output:?}");
    assert!(!dir.join(&item).exists(), "item was left in backlog/open/");

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

#[test]
fn close_refuses_an_item_already_closed() {
    let (dir, item) = repo_with_item("twice", FINISHED);
    assert!(nokori(&dir, &["close", &item]).status.success());

    let output = nokori(&dir, &["close", &item]);
    assert!(!output.status.success(), "closing twice should fail");

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("already closed"), "{stderr}");

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

/// Creates a second open item, so that there is something for a link to point
/// at, and says how the item being closed names it: a neighbour is a bare file
/// name.
fn add_open_item(dir: &Path, name: &str) {
    let path = dir.join("backlog/open").join(name);
    std::fs::write(&path, format!("# Bug: {name}\n\n## Outcome\n\nFixed.\n"))
        .expect("failed to write item");
    git(dir, &["add", "."]);
    git(dir, &["commit", "--quiet", "-m", "add second item"]);
}

/// Creates a second item that is already closed, so that a link to it keeps
/// resolving after the move.
fn add_closed_item(dir: &Path, name: &str) {
    let path = dir.join("backlog/closed").join(name);
    std::fs::write(&path, format!("# Bug: {name}\n\n## Outcome\n\nFixed.\n"))
        .expect("failed to write closed item");
    git(dir, &["add", "."]);
    git(dir, &["commit", "--quiet", "-m", "close another item"]);
}

#[test]
fn close_refuses_a_link_into_open() {
    // The link is in `Outcome`, and the section above it is left bare: a link
    // in any section is refused, and the line the error names says which one
    // was read. The target is written the way a neighbour is named, so it
    // would resolve after the move as well; the rule about citing an open item
    // is what refuses it, not the move.
    let body = "# Bug: x\n\n## Summary\n\nIt was declined.\n\n## Outcome\n\nDeclined; see\n[bug-done-thing](20250101-bug-done-thing.md).\n";
    let (dir, item) = repo_with_item("link-open", body);
    add_open_item(&dir, "20250101-bug-done-thing.md");

    let output = nokori(&dir, &["close", &item]);
    assert!(!output.status.success(), "close should have failed");
    assert!(dir.join(&item).exists(), "item was moved anyway");

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("A closed item never cites an open one"),
        "{stderr}"
    );
    // The line the error names is the one the link is on, so that a writer
    // with several links knows which of them to fix.
    let line = body
        .lines()
        .position(|line| line.contains("]("))
        .map(|line| line + 1)
        .expect("the body has no link");
    assert!(
        stderr.contains(&format!("line {line}")),
        "line {line} in {stderr}"
    );

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

#[test]
fn close_says_to_write_a_name_when_the_other_file_links_back() {
    // Two items answering each other is the normal state, so the item closed
    // first has a link to a file that is still open. The other file holding
    // the link back means the relation survives the link becoming a name, so
    // the message stops after saying what to write.
    let body = "# Bug: x\n\n## Summary\n\nIt came from\n[bug-done-thing](20250101-bug-done-thing.md).\n\n## Outcome\n\nFixed in abc1234.\n";
    let (dir, item) = repo_with_item("name-back", body);
    add_open_item_answering(&dir, "20250101-bug-done-thing.md", Some(&item));

    let output = nokori(&dir, &["close", &item]);
    assert!(!output.status.success(), "close should have failed");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Write the target as a name"), "{stderr}");
    // The name is the link text, which is the file name without `.md`, in a
    // code span.
    assert!(stderr.contains("`20250101-bug-done-thing`"), "{stderr}");
    assert!(stderr.contains("links back"), "{stderr}");
    assert!(!stderr.contains("does not link back"), "{stderr}");

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

#[test]
fn close_asks_for_the_link_back_when_the_other_file_has_none() {
    // Without the link back, the name would be the only thing recording the
    // relation and a name cannot be followed, so the message names the other
    // file and says to add the link there while it is still open.
    let body = "# Bug: x\n\n## Summary\n\nIt came from\n[bug-done-thing](20250101-bug-done-thing.md).\n\n## Outcome\n\nFixed in abc1234.\n";
    let (dir, item) = repo_with_item("name-ask", body);
    add_open_item_answering(&dir, "20250101-bug-done-thing.md", None);

    let output = nokori(&dir, &["close", &item]);
    assert!(!output.status.success(), "close should have failed");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("does not link back"), "{stderr}");
    assert!(
        stderr.contains("backlog/open/20250101-bug-done-thing.md"),
        "{stderr}"
    );
    assert!(stderr.contains("`20250101-bug-done-thing`"), "{stderr}");

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

#[test]
fn close_reads_the_named_file_and_not_the_rest_of_open() {
    // The question is about these two items: a link from a third one says
    // nothing about whether this relation is held, so it does not count as the
    // link back.
    let body = "# Bug: x\n\n## Summary\n\nIt came from\n[bug-done-thing](20250101-bug-done-thing.md).\n\n## Outcome\n\nFixed in abc1234.\n";
    let (dir, item) = repo_with_item("name-third", body);
    add_open_item_answering(&dir, "20250101-bug-done-thing.md", None);
    add_open_item_answering(
        &dir,
        "20250101-bug-third.md",
        Some("backlog/open/20250101-bug-name-third.md"),
    );

    let output = nokori(&dir, &["close", &item]);
    assert!(!output.status.success(), "close should have failed");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("does not link back"), "{stderr}");

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

/// Creates an open item that answers `name`, linking `back` when it is given.
fn add_open_item_answering(dir: &Path, name: &str, back: Option<&str>) {
    let link = match back {
        Some(item) => format!(
            "\n\nIt came from\n[bug-friend]({}).",
            item.rsplit('/').next().unwrap_or(item)
        ),
        None => String::new(),
    };
    let path = dir.join("backlog/open").join(name);
    std::fs::write(
        &path,
        format!("# Bug: {name}\n\n## Outcome\n\nFixed.{link}\n"),
    )
    .expect("failed to write item");
    git(dir, &["add", "."]);
    git(dir, &["commit", "--quiet", "-m", "add second item"]);
}

#[test]
fn close_ignores_a_link_inside_a_comment_or_code() {
    // `close` reads links through the same `links` as `check`, so a link that
    // is not rendered must not stop the move either.
    let body = "# Bug: x\n\n## Summary\n\nAnswers.\n\n```\n[no](nope-fence.md)\n```\n\n\
                A span: `[no](nope-span.md)`.\n\n## Outcome\n\nFixed in abc1234.\n\n\
                <!-- [no](nope-comment.md) -->\n";
    let (dir, item) = repo_with_item("comment-link", body);

    let output = nokori(&dir, &["close", &item]);
    assert!(output.status.success(), "{output:?}");
    assert!(!dir.join(&item).exists(), "the item was not moved");

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

#[test]
fn close_keeps_a_link_to_a_closed_item() {
    // `../closed/x.md` names the closed item from the open directory, and the
    // same text names it from the closed one: the two directories are at the
    // same depth, so the move does not touch the target.
    let body = "# Bug: x\n\n## Summary\n\nAnswers\n[bug-done-thing](../closed/20250101-bug-done-thing.md).\n\n## Outcome\n\nFixed in abc1234.\n";
    let (dir, item) = repo_with_item("link-closed", body);
    add_closed_item(&dir, "20250101-bug-done-thing.md");

    let output = nokori(&dir, &["close", &item]);
    assert!(output.status.success(), "{output:?}");
    assert!(
        !dir.join(&item).exists(),
        "the item was left in backlog/open/"
    );

    let closed = dir
        .join("backlog/closed")
        .join(item.trim_start_matches("backlog/open/"));
    let written = std::fs::read_to_string(&closed).expect("failed to read closed item");
    // Nothing in the file changed: the moving commit records the move alone.
    assert_eq!(written, body, "close edited the file it moved");

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

#[test]
fn close_refuses_a_target_that_means_two_files() {
    // `closed/x.md` read from `backlog/open/` is the closed item, and read from
    // `backlog/closed/` it is `backlog/closed/closed/x.md`. The move would
    // change what the link says, so it is refused rather than repaired.
    let body = "# Bug: x\n\n## Summary\n\nAnswers\n[bug-done-thing](closed/20250101-bug-done-thing.md).\n\n## Outcome\n\nFixed in abc1234.\n";
    let (dir, item) = repo_with_item("link-twice", body);
    add_closed_item(&dir, "20250101-bug-done-thing.md");

    let output = nokori(&dir, &["close", &item]);
    assert!(!output.status.success(), "close should have failed");
    assert!(dir.join(&item).exists(), "the item was moved anyway");

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("line 6"), "{stderr}");

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

#[test]
fn close_does_not_touch_what_is_already_in_closed() {
    // A closed item is not edited, so a link that was wrong when it landed is
    // read as the record of what that `close` produced.
    let dir = temp_dir("no-sweep");
    std::fs::create_dir_all(dir.join("backlog/open")).expect("failed to create backlog/open/");
    std::fs::create_dir_all(dir.join("backlog/closed")).expect("failed to create backlog/closed/");
    std::fs::write(dir.join("backlog/README.md"), "# Backlog\n").expect("failed to write");
    std::fs::write(dir.join("backlog/open/README.md"), "# Open\n").expect("failed to write");
    std::fs::write(dir.join("backlog/closed/README.md"), "# Closed\n").expect("failed to write");
    let broken =
        "# Bug: old\n\n## Outcome\n\nSee\n[bug-nowhere](closed/20250101-bug-nowhere.md).\n";
    std::fs::write(dir.join("backlog/closed/20240101-bug-old.md"), broken)
        .expect("failed to write closed item");
    let body = "# Bug: x\n\n## Summary\n\nDone.\n\n## Outcome\n\nFixed.\n";
    std::fs::write(dir.join("backlog/open/20250101-bug-new.md"), body)
        .expect("failed to write item");
    git(&dir, &["add", "."]);
    git(&dir, &["commit", "--quiet", "-m", "setup"]);

    let output = nokori(&dir, &["close", "backlog/open/20250101-bug-new.md"]);
    assert!(output.status.success(), "{output:?}");

    let untouched = std::fs::read_to_string(dir.join("backlog/closed/20240101-bug-old.md"))
        .expect("failed to read closed item");
    assert_eq!(untouched, broken, "a closed item was rewritten");

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

#[test]
fn close_refuses_a_link_that_does_not_resolve() {
    // A bare file name resolves inside `backlog/open/` before the move and
    // inside `backlog/closed/` after it, which is the neighbour that should be
    // there once it closes -- but nothing is there, so the target is missing.
    let body = "# Bug: x\n\n## Summary\n\nAnswers\n[bug-never-written](20250101-bug-never-written.md).\n\n## Outcome\n\nFixed in abc1234.\n";
    let (dir, item) = repo_with_item("link-broken", body);

    let output = nokori(&dir, &["close", &item]);
    assert!(!output.status.success(), "close should have failed");
    assert!(dir.join(&item).exists(), "item was moved anyway");

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("does not resolve"), "{stderr}");

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

#[test]
fn close_checks_a_path_that_is_not_an_item() {
    // The scope is every path in the file, not only the ones that point at an
    // item: a check with a narrower scope is one the writer has to remember,
    // and there is nothing to gain from the narrower one now that `close` does
    // not rewrite targets. `../src/main.rs` reaches out of both directories at
    // the same depth, so it is kept.
    let body = "# Bug: x\n\n## Summary\n\nSee [src](../../src/main.rs) and\n[the docs](https://example.com/none).\n\n## Outcome\n\nFixed in abc1234.\n";
    let (dir, item) = repo_with_item("link-other", body);
    std::fs::create_dir_all(dir.join("src")).expect("failed to create src/");
    std::fs::write(dir.join("src/main.rs"), "fn main() {}\n").expect("failed to write src");
    git(&dir, &["add", "."]);
    git(&dir, &["commit", "--quiet", "-m", "add src"]);

    let output = nokori(&dir, &["close", &item]);
    assert!(output.status.success(), "{output:?}");

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

#[test]
fn close_refuses_a_link_to_a_file_that_is_not_there() {
    // The same refusal covers a path that is not an item: the target is
    // missing, and a closed file is not edited to repair it.
    let body = "# Bug: x\n\n## Summary\n\nSee [src](../../src/main.rs).\n\n## Outcome\n\nFixed in abc1234.\n";
    let (dir, item) = repo_with_item("link-missing", body);

    let output = nokori(&dir, &["close", &item]);
    assert!(!output.status.success(), "close should have failed");
    assert!(dir.join(&item).exists(), "the item was moved anyway");

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

#[test]
fn close_refuses_a_path_outside_open() {
    let (dir, item) = repo_with_item("outside", FINISHED);

    let output = nokori(&dir, &["close", "README.md"]);
    assert!(!output.status.success(), "close should have failed");
    assert!(dir.join(&item).exists(), "the item was moved anyway");

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

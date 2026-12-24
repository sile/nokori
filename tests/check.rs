use std::path::Path;
use std::process::Command;

fn nokori(dir: &Path, args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_nokori"))
        .args(args)
        .current_dir(dir)
        .output()
        .expect("failed to run nokori")
}

fn temp_dir(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "nokori-test-check-{name}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock before epoch")
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).expect("failed to create temp dir");
    dir
}

/// Sets up a backlog with one item, written out with `body`. Nothing is
/// committed: an item being written is not committed yet, and `check` says
/// nothing about the working tree.
fn repo_with_item(name: &str, body: &str) -> (std::path::PathBuf, String) {
    let dir = temp_dir(name);
    assert!(nokori(&dir, &["init"]).status.success());
    assert!(
        nokori(&dir, &["create", "bug", "half-written"])
            .status
            .success()
    );

    let name = std::fs::read_dir(dir.join("backlog/open"))
        .expect("failed to read the open dir")
        .map(|e| e.expect("failed to read entry").file_name())
        .map(|n| n.to_string_lossy().into_owned())
        .find(|n| n != "README.md")
        .expect("create made no item");
    let item = format!("backlog/open/{name}");
    std::fs::write(dir.join(&item), body).expect("failed to write item");
    (dir, item)
}

/// An item that has every section written but no `## Outcome`, which is what
/// an open item looks like: the outcome is written at the close.
const WRITTEN: &str = "# Bug: empty input panics\n\n## Summary\n\nIt panics.\n\n## Outcome\n\n";

/// The same, with the `## Outcome` comment still in place. That is how an item
/// looks for most of its life: the comment is only deleted in the edit that
/// writes the outcome, which is the close.
const WRITTEN_WITH_OUTCOME_COMMENT: &str = "# Bug: empty input panics\n\n## Summary\n\nIt panics.\n\n## Outcome\n\n<!-- NOKORI_TODO: say what happened, when the item is closed. -->\n";

#[test]
fn check_says_a_written_item_is_written() {
    let (dir, item) = repo_with_item("written", WRITTEN);

    let output = nokori(&dir, &["check", &item]);
    assert!(output.status.success(), "{output:?}");

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("is written"), "{stdout}");
    assert!(stdout.contains("nokori close"), "{stdout}");

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

#[test]
fn check_does_not_report_the_outcome_comment() {
    let (dir, item) = repo_with_item("outcome-comment", WRITTEN_WITH_OUTCOME_COMMENT);

    let output = nokori(&dir, &["check", &item]);
    assert!(output.status.success(), "{output:?}");

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("can be closed"),
        "a written item should be told it can be closed: {stdout}"
    );

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

/// The same as `WRITTEN`, with the outcome in it: this is the file the close
/// is the next step for, and the one the run says the check was the last one
/// needed of.
const WRITTEN_WITH_OUTCOME: &str = "# Bug: empty input panics\n\n## Summary\n\nIt panics.\n\n\
                                  ## Outcome\n\nIt was a missing guard, fixed in `abc1234`.\n";

#[test]
fn check_says_the_close_is_next_once_the_outcome_is_written() {
    let (dir, item) = repo_with_item("outcome-written", WRITTEN_WITH_OUTCOME);

    let output = nokori(&dir, &["check", &item]);
    assert!(output.status.success(), "{output:?}");

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("this is the last time `check` is needed"),
        "the run before the close should say so: {stdout}"
    );
    assert!(stdout.contains("nokori close"), "{stdout}");

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

#[test]
fn check_does_not_say_the_close_is_next_before_the_outcome_is_written() {
    // The sentence would be false here: the close would refuse the file. It is
    // also the run that comes first, and one printed too early is one the
    // reader learns to skip.
    let (dir, item) = repo_with_item("outcome-empty", WRITTEN);

    let output = nokori(&dir, &["check", &item]);
    assert!(output.status.success(), "{output:?}");

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        !stdout.contains("this is the last time `check` is needed"),
        "there is still the outcome to write: {stdout}"
    );

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

#[test]
fn check_reports_a_closing_marker_without_an_opening_one() {
    let body = "# Bug: x\n\n## Summary\n\nIt panics.\n\n\
                   ## Outcome`: they are still part of the proposal.\n\n\
                   Delete this comment once the section is here. -->\n\n\
                   ## Outcome\n\n";
    let (dir, item) = repo_with_item("orphan-close", body);

    let output = nokori(&dir, &["check", &item]);
    assert!(!output.status.success(), "check should have failed");

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("`-->` that no `<!--` opens"), "{stderr}");

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

#[test]
fn check_ignores_a_closing_marker_in_code() {
    let body = "# Bug: x\n\n## Summary\n\nUse `-->` to end a comment.\n\n```\n<!-- a -->\n```\n\n\
                   ## Outcome\n\n";
    let (dir, item) = repo_with_item("orphan-close-code", body);

    let output = nokori(&dir, &["check", &item]);
    assert!(output.status.success(), "{output:?}");

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

#[test]
fn check_reports_a_todo_and_names_the_section() {
    let body =
        "# Bug: x\n\n## Summary\n\n<!-- NOKORI_TODO: say what is broken. -->\n\n## Outcome\n\n";
    let (dir, item) = repo_with_item("todo", body);

    let output = nokori(&dir, &["check", &item]);
    assert!(!output.status.success(), "check should have failed");

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("NOKORI_TODO:"), "{stderr}");
    assert!(stderr.contains("## Summary"), "{stderr}");

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

#[test]
fn check_ignores_a_marker_written_in_prose() {
    let body = "# Bug: x\n\n## Summary\n\n`close` refuses a file that has any `NOKORI_TODO:` left.\n\n## Outcome\n\n";
    let (dir, item) = repo_with_item("prose", body);

    let output = nokori(&dir, &["check", &item]);
    assert!(output.status.success(), "{output:?}");

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

#[test]
fn check_reports_a_todo_before_the_outcome_comment() {
    // Both comments are there; the one to report is the one that is work.
    let body = "# Bug: x\n\n## Summary\n\n<!-- NOKORI_TODO: say what is broken. -->\n\n\
                ## Outcome\n\n<!-- NOKORI_TODO: say what happened. -->\n";
    let (dir, item) = repo_with_item("todo-before-outcome", body);

    let output = nokori(&dir, &["check", &item]);
    assert!(!output.status.success(), "check should have failed");

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("The comment is in `## Summary`"),
        "{stderr}"
    );
    assert!(
        !stderr.contains("The comment is in `## Outcome`"),
        "the outcome is not reported: {stderr}"
    );

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

/// A `review` with everything written but `## Discussion`, which still has its
/// comment. That is how every review looks when it is opened: the questions
/// arrive as the change is read, and there may be none.
fn review_with_the_discussion_comment(name: &str) -> (std::path::PathBuf, String) {
    let dir = temp_dir(name);
    assert!(nokori(&dir, &["init"]).status.success());
    assert!(
        nokori(&dir, &["create", "review", "empty-discussion"])
            .status
            .success()
    );

    let name = std::fs::read_dir(dir.join("backlog/open"))
        .expect("failed to read the open dir")
        .map(|e| e.expect("failed to read entry").file_name())
        .map(|n| n.to_string_lossy().into_owned())
        .find(|n| n != "README.md")
        .expect("create made no item");
    let item = format!("backlog/open/{name}");
    let body = "# Review: x\n\n## Target\n\nThe change.\n\n\
                ## Discussion\n\n<!-- NOKORI_TODO: the review itself. -->\n\n## Outcome\n\n";
    std::fs::write(dir.join(&item), body).expect("failed to write item");
    (dir, item)
}

#[test]
fn check_says_an_empty_discussion_is_the_review_starting() {
    // The section is empty on purpose until the first question, so the sentence
    // for an unwritten section would be false. The comment is still reported --
    // the file still has to be opened -- but for the reason it is there.
    let (dir, item) = review_with_the_discussion_comment("review-discussion");

    let output = nokori(&dir, &["check", &item]);
    assert!(!output.status.success(), "check should have failed");

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("delete the comment when the file is opened"),
        "the message should say what to do with it: {stderr}"
    );
    assert!(
        !stderr.contains("so that section is not written yet"),
        "an empty discussion is not an unwritten section: {stderr}"
    );

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

#[test]
fn check_reports_a_link_that_does_not_resolve() {
    let body = "# Bug: x\n\n## Summary\n\nAnswers\n[bug-never-written](20250101-bug-never-written.md).\n\n## Outcome\n\n";
    let (dir, item) = repo_with_item("broken-link", body);

    let output = nokori(&dir, &["check", &item]);
    assert!(!output.status.success(), "check should have failed");

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("line 6"), "{stderr}");

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

#[test]
fn check_ignores_a_link_inside_a_comment() {
    // A comment is not rendered, so a link in one is not a link. The templates
    // put their example there, and `create` would otherwise hand out an item
    // that `check` refuses until the comment is deleted.
    let body = "# Bug: x\n\n## Summary\n\nAnswers.\n\n## Outcome\n\n\
                <!-- NOKORI_TODO: [bug-never-written](20250101-bug-never-written.md) -->\n";
    let (dir, item) = repo_with_item("comment-link", body);

    let output = nokori(&dir, &["check", &item]);
    assert!(output.status.success(), "{output:?}");

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

#[test]
fn check_ignores_a_link_inside_code() {
    // Neither a fence nor a span is rendered as a link, so neither is one.
    let body = "# Bug: x\n\n## Summary\n\nAnswers.\n\n\
                A fence:\n\n```\n[bug-never-written](20250101-bug-never-written.md)\n```\n\n\
                And a span: `[bug-never-written](20250101-bug-never-written.md)`.\n\n\
                ## Outcome\n\n";
    let (dir, item) = repo_with_item("code-link", body);

    let output = nokori(&dir, &["check", &item]);
    assert!(output.status.success(), "{output:?}");

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

#[test]
fn check_allows_a_link_into_open() {
    // The direction is only forbidden for a file in `backlog/closed/`, and the
    // item is not there yet.
    let (dir, item) = repo_with_item("link-open", WRITTEN);
    let neighbour = dir.join("backlog/open/20250101-bug-still-open.md");
    std::fs::write(&neighbour, "# Bug: y\n").expect("failed to write neighbour");
    std::fs::write(
        dir.join(&item),
        "# Bug: x\n\n## Summary\n\nAnswers\n[bug-still-open](20250101-bug-still-open.md).\n\n## Outcome\n\n",
    )
    .expect("failed to write item");

    let output = nokori(&dir, &["check", &item]);
    assert!(output.status.success(), "{output:?}");

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

#[test]
fn check_with_no_file_checks_every_open_item() {
    // A writer who has just edited a file in `backlog/open/` has a
    // date-prefixed name nobody types from memory, so the run without an
    // argument is the one they make.
    let (dir, _) = repo_with_item("every-written", WRITTEN);
    std::fs::write(
        dir.join("backlog/open/20250101-bug-also-written.md"),
        "# Bug: y\n\n## Summary\n\nIt does not.\n\n## Outcome\n\n",
    )
    .expect("failed to write the second item");

    let output = nokori(&dir, &["check"]);
    assert!(output.status.success(), "{output:?}");

    let stdout = String::from_utf8_lossy(&output.stdout);
    // The line that says which question was answered, and one `close` per
    // item: the path is handed over rather than typed again.
    assert!(
        stdout.contains("every item in `backlog/open/` is checked"),
        "{stdout}"
    );
    assert_eq!(
        stdout.matches("nokori close backlog/open/").count(),
        2,
        "{stdout}"
    );

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

#[test]
fn check_takes_several_files() {
    // The run with no file is the same list as this one, filled in by the
    // command, so taking several is the shape the command already had rather
    // than a second one beside it.
    let (dir, item) = repo_with_item("several", WRITTEN);
    std::fs::write(
        dir.join("backlog/open/20250101-bug-also-written.md"),
        "# Bug: y\n\n## Summary\n\nIt does not.\n\n## Outcome\n\n",
    )
    .expect("failed to write the second item");

    let output = nokori(
        &dir,
        &["check", &item, "backlog/open/20250101-bug-also-written.md"],
    );
    assert!(output.status.success(), "{output:?}");

    let stdout = String::from_utf8_lossy(&output.stdout);
    // One `close` per path, in the order given rather than in path order, and
    // the line the no-file run starts with is not there: nothing stood in for
    // the paths.
    assert_eq!(
        stdout.matches("nokori close backlog/open/").count(),
        2,
        "{stdout}"
    );
    assert!(
        !stdout.contains("No item was given"),
        "paths were given: {stdout}"
    );

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

#[test]
fn check_with_several_files_stops_at_the_first_unwritten_one() {
    // The same rule as the no-file run, on a list the user chose: the reason
    // for stopping is the exit status, which does not care where the list came
    // from.
    let (dir, item) = repo_with_item("several-unwritten", WRITTEN);
    std::fs::write(
        dir.join("backlog/open/20250101-bug-unwritten.md"),
        "# Bug: y\n\n## Summary\n\n<!-- NOKORI_TODO: x -->\n\n## Outcome\n\n",
    )
    .expect("failed to write the second item");

    let output = nokori(
        &dir,
        &["check", &item, "backlog/open/20250101-bug-unwritten.md"],
    );
    assert!(!output.status.success(), "check should have failed");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    // The written item came first, so it was reported; the unwritten one came
    // second and ended the run.
    assert!(stdout.contains("is written"), "{stdout}");
    assert!(stderr.contains("unwritten"), "{stderr}");

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

#[test]
fn check_does_not_reach_the_file_after_the_unwritten_one() {
    // Given in the other order, the unwritten one comes first and the written
    // one is never read: a name typed twice is not a reason to keep going.
    let (dir, item) = repo_with_item("several-stop", WRITTEN);
    std::fs::write(
        dir.join("backlog/open/20250101-bug-unwritten.md"),
        "# Bug: y\n\n## Summary\n\n<!-- NOKORI_TODO: x -->\n\n## Outcome\n\n",
    )
    .expect("failed to write the second item");

    let output = nokori(
        &dir,
        &["check", "backlog/open/20250101-bug-unwritten.md", &item],
    );
    assert!(!output.status.success(), "check should have failed");

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.contains("is written"), "{stdout}");

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

#[test]
fn check_with_no_file_stops_at_the_first_unwritten_item() {
    // The exit status has to be readable by a script, and a run that named the
    // unwritten items and still exited zero would not be. The item that is
    // written comes first in path order, so the run prints it and then stops.
    let (dir, _) = repo_with_item(
        "every-unwritten",
        "# Bug: x\n\n## Summary\n\n<!-- NOKORI_TODO: x -->\n\n## Outcome\n\n",
    );
    // `20250101-…-also-unwritten` sorts first, so the run meets an unwritten
    // item at once and stops there, without reaching `half-written`.
    std::fs::write(
        dir.join("backlog/open/20250101-bug-also-unwritten.md"),
        "# Bug: y\n\n## Summary\n\n<!-- NOKORI_TODO: x -->\n\n## Outcome\n\n",
    )
    .expect("failed to write the second item");

    let output = nokori(&dir, &["check"]);
    assert!(!output.status.success(), "check should have failed");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    // The item named is the first one with something left to write, and the
    // one after it is never reached.
    assert!(
        stdout.contains("every item in `backlog/open/` is checked"),
        "{stdout}"
    );
    assert!(stderr.contains("also-unwritten"), "{stderr}");
    assert!(!stderr.contains("half-written"), "{stderr}");

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

#[test]
fn check_with_no_file_and_nothing_open_is_not_an_error() {
    // The `tree` run with no item is not an error either: a backlog with
    // nothing open is a backlog whose open items are all written.
    let dir = temp_dir("every-empty");
    assert!(nokori(&dir, &["init"]).status.success());

    let output = nokori(&dir, &["check"]);
    assert!(output.status.success(), "{output:?}");

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("No item is open"), "{stderr}");

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

#[test]
fn check_refuses_a_path_outside_open() {
    let (dir, item) = repo_with_item("outside", WRITTEN);

    let output = nokori(&dir, &["check", "README.md"]);
    assert!(!output.status.success(), "check should have failed");

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("backlog/open/"), "{stderr}");
    assert!(dir.join(&item).is_file(), "the item was moved");

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

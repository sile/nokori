use std::path::{Path, PathBuf};
use std::process::Command;

fn nokori(dir: &Path, args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_nokori"))
        .args(args)
        .current_dir(dir)
        .output()
        .expect("failed to run nokori")
}

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "nokori-test-forest-{name}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock before epoch")
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).expect("failed to create temp dir");
    dir
}

/// Sets up a backlog in `dir` with the items it is given: each one is a name
/// and a body, written into `backlog/open/` unless it starts with `closed/`.
fn backlog_at(dir: &Path, items: &[(&str, &str)]) {
    std::fs::create_dir_all(dir).expect("failed to create the directory");
    assert!(nokori(dir, &["init"]).status.success());
    for (file, body) in items {
        let path = dir.join("backlog").join(file);
        std::fs::create_dir_all(path.parent().expect("a path has a parent"))
            .expect("failed to create the item dir");
        std::fs::write(&path, format!("# Bug: x\n\n## Summary\n\n{body}\n"))
            .expect("failed to write item");
    }
}

fn forest(dir: &Path) -> String {
    let output = nokori(dir, &["forest"]);
    assert!(output.status.success(), "{output:?}");
    String::from_utf8_lossy(&output.stdout).into_owned()
}

#[test]
fn forest_prints_one_block_per_backlog_in_path_order() {
    let dir = temp_dir("blocks");
    backlog_at(&dir.join("foo"), &[("open/20250101-bug-a.md", "a")]);
    backlog_at(&dir.join("bar"), &[("open/20250102-bug-b.md", "b")]);

    let printed = forest(&dir);
    assert_eq!(
        printed,
        "== ./bar/ ==\nopen/20250102-bug-b\n\n== ./foo/ ==\nopen/20250101-bug-a\n"
    );

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

#[test]
fn forest_keeps_the_heading_of_a_backlog_with_nothing_open() {
    let dir = temp_dir("empty");
    backlog_at(&dir.join("foo"), &[]);

    let printed = forest(&dir);
    assert_eq!(printed, "== ./foo/ ==\n(no open item)\n");

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

#[test]
fn forest_reads_the_directory_it_is_run_in_as_one_backlog() {
    // `.` is either a backlog or the directory that holds them, so a run made
    // in a project reads that project rather than looking below it.
    let dir = temp_dir("home");
    backlog_at(&dir, &[("open/20250101-bug-a.md", "a")]);
    backlog_at(&dir.join("sub"), &[("open/20250102-bug-b.md", "b")]);

    let printed = forest(&dir);
    assert_eq!(printed, "== ./ ==\nopen/20250101-bug-a\n");

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

#[test]
fn forest_follows_the_links_inside_a_block() {
    let dir = temp_dir("links");
    backlog_at(
        &dir.join("foo"),
        &[
            (
                "open/20250101-bug-later.md",
                "came from [bug-earlier](../closed/20250102-bug-earlier.md)",
            ),
            ("closed/20250102-bug-earlier.md", "earlier"),
        ],
    );

    let printed = forest(&dir);
    assert_eq!(
        printed,
        "== ./foo/ ==\nopen/20250101-bug-later\n└── closed/20250102-bug-earlier\n"
    );

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

#[test]
fn forest_does_not_follow_a_link_into_another_backlog() {
    // Two backlogs are two records. The link is written the way a path between
    // the two directories would be, and the walk still stops at the one it is
    // reading -- `close` does not check such a link either.
    let dir = temp_dir("across");
    backlog_at(
        &dir.join("foo"),
        &[(
            "open/20250101-bug-a.md",
            "[bug-b](../../bar/backlog/open/20250102-bug-b.md)",
        )],
    );
    backlog_at(&dir.join("bar"), &[("open/20250102-bug-b.md", "b")]);

    let printed = forest(&dir);
    assert_eq!(
        printed,
        "== ./bar/ ==\nopen/20250102-bug-b\n\n== ./foo/ ==\nopen/20250101-bug-a\n"
    );

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

#[test]
fn forest_prints_nothing_when_there_is_no_backlog_to_read() {
    let dir = temp_dir("none");
    std::fs::create_dir_all(dir.join("foo")).expect("failed to create the directory");

    let output = nokori(&dir, &["forest"]);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

#[test]
fn forest_looks_one_level_down_and_no_further() {
    // What a full walk would find in a source tree is the `backlog/` inside
    // test fixtures and vendored code, which is not a record anybody is
    // working on.
    let dir = temp_dir("depth");
    backlog_at(&dir.join("foo/baz"), &[("open/20250101-bug-a.md", "a")]);

    let printed = forest(&dir);
    assert_eq!(printed, "");

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

#[test]
fn forest_does_not_read_a_directory_that_holds_a_backlog() {
    // A backlog's subdirectories belong to it: the one below `foo/` is not a
    // backlog of its own for this run.
    let dir = temp_dir("nested");
    backlog_at(&dir.join("foo"), &[]);
    backlog_at(&dir.join("foo/inner"), &[("open/20250101-bug-a.md", "a")]);

    let printed = forest(&dir);
    assert_eq!(printed, "== ./foo/ ==\n(no open item)\n");

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

#[test]
fn forest_wants_a_backlog_with_all_three_parts() {
    // A directory `init` never finished is not a backlog: the test is the same
    // one `feedback` makes of the directory it writes into.
    let dir = temp_dir("partial");
    backlog_at(&dir.join("foo"), &[("open/20250101-bug-a.md", "a")]);
    std::fs::remove_dir_all(dir.join("foo/backlog/closed")).expect("failed to remove closed/");

    let printed = forest(&dir);
    assert_eq!(printed, "");

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

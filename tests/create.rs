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
        "nokori-test-create-{name}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock before epoch")
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).expect("failed to create temp dir");
    dir
}

fn today() -> String {
    let output = Command::new("date")
        .arg("+%Y%m%d")
        .output()
        .expect("failed to run date");
    String::from_utf8(output.stdout)
        .expect("date printed non-UTF-8")
        .trim()
        .to_owned()
}

fn items(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir.join("backlog/open"))
        .expect("failed to read the open dir")
        .map(|e| e.expect("failed to read entry").file_name())
        .map(|n| n.to_string_lossy().into_owned())
        .filter(|n| n != "README.md")
        .collect();
    names.sort();
    names
}

/// Creates an item and returns its contents, checking what every template has
/// to look like: the sections `close` relies on are there, and every marker is
/// the one `close` looks for.
fn create_and_read(name: &str, kind: &str, slug: &str, title: &str, sections: &[&str]) -> String {
    let dir = temp_dir(name);
    assert!(nokori(&dir, &["init"]).status.success());

    let output = nokori(&dir, &["create", kind, slug]);
    assert!(output.status.success(), "{output:?}");

    let expected = format!("{}-{kind}-{slug}.md", today());
    assert_eq!(items(&dir), vec![expected.clone()]);

    let content = std::fs::read_to_string(dir.join("backlog/open").join(&expected))
        .expect("failed to read created item");
    assert!(content.starts_with(title), "{content}");
    for section in sections {
        assert!(content.contains(section), "{section} in {content}");
    }
    assert!(content.contains("## Outcome"), "{content}");
    assert!(content.contains("NOKORI_TODO:"), "{content}");
    assert!(!content.contains("<!-- TODO:"), "{content}");

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
    content
}

#[test]
fn create_writes_the_bug_template() {
    create_and_read(
        "bug",
        "bug",
        "empty-input",
        "# Bug:",
        &[
            "## Summary",
            "## Reproduction",
            "## Observed behavior",
            "## Expected behavior",
            "## Notes",
        ],
    );
}

#[test]
fn create_writes_the_rfc_template() {
    create_and_read(
        "rfc",
        "rfc",
        "cache-the-parse",
        "# RFC:",
        &[
            "## Summary",
            "## Motivation",
            "## Design",
            "## Alternatives",
            "## Open questions",
        ],
    );
}

#[test]
fn create_writes_the_plan_template() {
    let content = create_and_read(
        "plan",
        "plan",
        "split-the-lexer",
        "# Plan:",
        &["## Goal", "## Steps", "## Notes"],
    );
    // The steps are checkboxes, and the template shows what one looks like:
    // without an example the format would be left for the author to guess.
    assert!(content.contains("- [ ] "), "{content}");
    // A relation belongs in the step it matters in, so there is no section
    // listing items on their own.
    assert!(!content.contains("## Items"), "{content}");
}

#[test]
fn create_writes_the_feedback_template() {
    create_and_read(
        "feedback",
        "feedback",
        "faster-listing",
        "# Feedback:",
        &["## Feedback"],
    );
}

#[test]
fn create_writes_the_review_template() {
    let content = create_and_read(
        "review",
        "review",
        "check-the-parse",
        "# Review:",
        &[
            "## Target",
            "## Goal",
            "## Participants",
            "## Background",
            "## Progress",
            "## Discussion",
        ],
    );
    // A review is an exchange: the template has to show how one is written,
    // since the shape is the only thing separating it from the other kinds.
    assert!(content.contains("### Q1"), "{content}");
    // The names on the entries mean nothing unless something says who they
    // are, and the section is where a name is added when somebody joins.
    assert!(content.contains("- author:"), "{content}");
    assert!(content.contains("(by "), "{content}");
    // A review is opened before the first question has formed, so the comment
    // has to say that an empty `Discussion` is a state the file may be in.
    // Without it the writer reads the one instruction as "do both at once".
    assert!(
        content.contains("may be empty while the review is being read"),
        "{content}"
    );
    // The goal comes after the target, so a reader knows what is reviewed
    // before what it is being reviewed for. `Background` and `Progress` are
    // optional and come after `Participants` and before the exchange, so what
    // the reviewer brings is read before the questions.
    let target = content.find("## Target").expect("no target section");
    let goal = content.find("## Goal").expect("no goal section");
    let participants = content
        .find("## Participants")
        .expect("no participants section");
    let background = content
        .find("## Background")
        .expect("no background section");
    let progress = content.find("## Progress").expect("no progress section");
    let discussion = content
        .find("## Discussion")
        .expect("no discussion section");
    assert!(target < goal, "{content}");
    assert!(goal < participants, "{content}");
    assert!(participants < background, "{content}");
    assert!(background < progress, "{content}");
    assert!(progress < discussion, "{content}");
    // A box is what `Progress` is made of, and the template shows the empty
    // box the writer will tick.
    assert!(content.contains("- [ ]"), "{content}");
}

#[test]
fn every_template_says_how_to_refer_to_an_item() {
    // The rule is in `explain references`, and every template meets the writer
    // where they are: one line, one example, and the pointer.
    for (kind, slug) in [
        ("bug", "empty-input"),
        ("rfc", "cache-the-parse"),
        ("plan", "split-the-lexer"),
        ("feedback", "faster-listing"),
        ("review", "check-the-parse"),
    ] {
        let content = create_and_read(&format!("refs-{kind}"), kind, slug, "# ", &[]);
        assert!(
            content.contains("nokori explain references"),
            "{kind} does not point at the rule: {content}"
        );
        assert!(
            content.contains("](../closed/"),
            "{kind} has no example link: {content}"
        );
    }
}

#[test]
fn create_refuses_an_existing_file() {
    let dir = temp_dir("exists");
    assert!(nokori(&dir, &["init"]).status.success());
    assert!(nokori(&dir, &["create", "bug", "twice"]).status.success());

    let output = nokori(&dir, &["create", "bug", "twice"]);
    assert!(!output.status.success(), "create should have failed");
    assert_eq!(items(&dir).len(), 1);

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

#[test]
fn create_refuses_an_unknown_kind() {
    let dir = temp_dir("kind");
    assert!(nokori(&dir, &["init"]).status.success());

    let output = nokori(&dir, &["create", "memo", "x"]);
    assert!(!output.status.success(), "create should have failed");
    assert!(items(&dir).is_empty());
    // The error has to say which kinds there are, since the reader guessed
    // wrong and `create` has no other way to tell them.
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("rfc, bug, plan, feedback, review"),
        "{stderr}"
    );

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

#[test]
fn create_refuses_a_slug_that_is_not_a_filename() {
    let dir = temp_dir("slug");
    assert!(nokori(&dir, &["init"]).status.success());

    let output = nokori(&dir, &["create", "bug", "a b"]);
    assert!(!output.status.success(), "create should have failed");
    assert!(items(&dir).is_empty());

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

#[test]
fn create_fails_without_a_backlog() {
    let dir = temp_dir("no-backlog");

    let output = nokori(&dir, &["create", "bug", "x"]);
    assert!(!output.status.success(), "create should have failed");
    assert!(!dir.join("backlog").exists(), "backlog/ was created");

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

#[test]
fn create_points_at_check() {
    // The command is found from the run that made the file, rather than from
    // the help of a tool the writer has already started using.
    let dir = temp_dir("points-at-check");
    assert!(nokori(&dir, &["init"]).status.success());

    let output = nokori(&dir, &["create", "bug", "x"]);
    assert!(output.status.success(), "{output:?}");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("nokori check"), "{stdout}");

    std::fs::remove_dir_all(&dir).expect("failed to clean up");
}

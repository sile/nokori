use std::process::Command;

/// Runs `nokori` with `args` and returns what it printed on standard output.
///
/// Help is answered before any file is read, so these runs need no backlog.
fn help(args: &[&str]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_nokori"))
        .args(args)
        .output()
        .expect("failed to run nokori");
    assert!(output.status.success(), "{output:?}");
    String::from_utf8_lossy(&output.stdout).into_owned()
}

#[test]
fn every_command_answers_help() {
    // A command that collects a variadic argument takes the declaration until
    // it is absent, and an example on that declaration is an answer that is
    // always present in help mode: the loop never ends and the help never
    // prints. `tree` is the command that takes one, and asking it for help is
    // the run that used to hang.
    //
    // Every command is asked, not just `tree`: the rule is about the spec a
    // loop takes, and the next command to take one has to be covered before
    // it is written rather than after.
    for args in [
        &["--help"][..],
        &["-h"][..],
        &["init", "--help"],
        &["create", "--help"],
        &["close", "--help"],
        &["check", "--help"],
        &["archive", "--help"],
        &["tree", "--help"],
        &["forest", "--help"],
        &["explain", "--help"],
        &["feedback", "--help"],
    ] {
        let stdout = help(args);
        assert!(
            !stdout.is_empty(),
            "`nokori {}` printed nothing",
            args.join(" ")
        );
    }
}

#[test]
fn the_help_points_a_new_reader_at_the_overview() {
    // The first thing somebody who has just installed this reads is the help,
    // and nothing else in it says where to start. It is `--help` and not `-h`
    // that carries this: `-h` keeps only the first line of the description,
    // which is the one sentence about what the tool is.
    let stdout = help(&["--help"]);
    assert!(
        stdout.contains("nokori explain overview"),
        "the help does not name the overview: {stdout}"
    );
}

use std::io::Write;
use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::NamedTempFile;

fn tmp(s: &str) -> NamedTempFile {
    let mut f = NamedTempFile::new().unwrap();
    f.write_all(s.as_bytes()).unwrap();
    f
}

#[test]
fn exits_0_for_identical_and_1_for_different_files() {
    let f1 = tmp("alpha\nbeta\n");
    let f2 = tmp("alpha\nbeta\n");
    let f3 = tmp("alpha\ngamma\n");

    Command::cargo_bin("cli-diff")
        .unwrap()
        .args([f1.path().to_str().unwrap(), f2.path().to_str().unwrap()])
        .assert()
        .code(0)
        .stdout("");

    Command::cargo_bin("cli-diff")
        .unwrap()
        .args([f1.path().to_str().unwrap(), f3.path().to_str().unwrap()])
        .assert()
        .code(1)
        .stdout(predicate::str::contains("-beta").and(predicate::str::contains("+gamma")));
}

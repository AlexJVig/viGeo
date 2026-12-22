//! `vigeo --help` and `vigeo --version`: what a stranger asks first.

use std::process::{Command, Output};

fn vigeo(arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_vigeo"))
        .args(arguments)
        .output()
        .unwrap()
}

#[test]
fn the_version_is_the_packages_in_three_spellings() {
    for word in ["--version", "version", "-V"] {
        let run = vigeo(&[word]);
        assert_eq!(run.status.code(), Some(0), "{word}");
        assert!(run.stderr.is_empty(), "{word}");
        assert_eq!(
            String::from_utf8(run.stdout).unwrap(),
            format!("vigeo {}\n", env!("CARGO_PKG_VERSION")),
            "{word}"
        );
    }
}

#[test]
fn the_help_is_the_same_in_three_spellings_and_says_not_for_navigation() {
    let first = vigeo(&["--help"]);
    assert_eq!(first.status.code(), Some(0));
    assert!(first.stderr.is_empty());
    let text = String::from_utf8(first.stdout.clone()).unwrap();
    assert!(text.starts_with("Usage: vigeo info <file>"), "{text}");
    assert!(text.contains("--help"));
    assert!(text.contains("--version"));
    assert!(text.ends_with("The output is not certified for navigation.\n"));
    for word in ["help", "-h"] {
        let run = vigeo(&[word]);
        assert_eq!(run.status.code(), Some(0), "{word}");
        assert_eq!(run.stdout, first.stdout, "{word}");
    }
}

#[test]
fn a_word_that_is_none_gets_the_help_on_the_error_stream_and_status_2() {
    for arguments in [&["--versions"][..], &["--version", "1"], &["-v"], &[]] {
        let run = vigeo(arguments);
        assert_eq!(run.status.code(), Some(2), "{arguments:?}");
        assert!(run.stdout.is_empty(), "{arguments:?}");
        assert!(String::from_utf8_lossy(&run.stderr).starts_with("Usage:"));
    }
}

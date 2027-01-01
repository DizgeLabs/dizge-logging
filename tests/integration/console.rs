//! What a developer reads at a terminal.

use std::fs::File;
use std::io::Read;
use std::process::{Child, Command, Stdio};

use rustix::pty::{OpenptFlags, grantpt, openpt, ptsname, unlockpt};
use serde_json::{Deserializer, Value};

fn started(service: &str, no_color: &str, stdout: impl Into<Stdio>) -> Child {
    Command::new(env!("CARGO"))
        .args(["run", "--quiet", "--example", service])
        .env("NO_COLOR", no_color)
        .stdout(stdout)
        .spawn()
        .expect("cargo runs the example")
}

fn seen_at_a_terminal(service: &str, no_color: &str) -> String {
    let terminal = openpt(OpenptFlags::RDWR | OpenptFlags::NOCTTY).expect("a terminal opens");
    grantpt(&terminal).expect("the terminal is ours");
    unlockpt(&terminal).expect("the terminal unlocks");
    let path = ptsname(&terminal, Vec::new()).expect("the terminal has a path");
    let path = path.to_str().expect("the path is UTF-8");
    let screen = File::options().write(true).open(path);

    let mut service = started(service, no_color, screen.expect("the terminal opens"));
    let mut seen = Vec::new();
    // Linux ends a terminal that nobody writes to any more with an error.
    let _ = File::from(terminal).read_to_end(&mut seen);
    assert!(service.wait().expect("the service ends").success());
    String::from_utf8(seen)
        .expect("the output is UTF-8")
        .replace("\r\n", "\n")
}

fn records_in(output: &str) -> usize {
    let records: Result<Vec<Value>, _> = Deserializer::from_str(output).into_iter().collect();
    records.expect("the output holds only records").len()
}

#[test]
fn a_developer_reads_a_line_without_the_fields_of_every_line() {
    let seen = seen_at_a_terminal("local_service", "1");
    // Each line starts with its time: `03:08:56.479Z`.
    let lines: Vec<&str> = seen
        .lines()
        .map(|line| line.get(13..).unwrap_or_default())
        .collect();

    assert_eq!(
        lines[..5],
        [
            "  INFO Image resized [media.image.resized] duration_ms=842 image.id=5",
            r#" DEBUG Image named [local_service] image.name="my \u{1b}[31mcat.png""#,
            " TRACE one  two  [31mred [local_service]",
            r#"  WARN Storage opened [media.storage.opened] storage.password="[redacted]""#,
            concat!(
                r#" ERROR Resize failed [media.resize.failed] error.type="_OTHER""#,
                r#" exception.message="the storage did not answer""#,
            ),
        ]
    );
    let causes: Vec<&str> = seen.lines().skip(5).take(2).collect();
    assert_eq!(
        causes,
        [
            "    the storage did not answer",
            "    caused by: connection refused"
        ]
    );
    assert_eq!(
        seen.lines().nth(7).and_then(|line| line.get(13..)),
        Some(r#" DEBUG Cache emptied [local_service] service.name="images""#)
    );
    assert!(seen.starts_with(|first: char| first.is_ascii_digit()));
    assert!(!seen.contains('\u{1b}'));
}

#[test]
fn a_line_at_a_terminal_has_the_limit_of_a_record() {
    let seen = seen_at_a_terminal("local_service", "1");

    let cut = seen.lines().last().expect("the last record is long");
    assert!((60_000..65_536).contains(&cut.len()), "{}", cut.len());
    assert!(cut.contains("...[truncated]..."));
}

#[test]
fn the_level_has_a_color_unless_the_developer_wants_none() {
    let seen = seen_at_a_terminal("local_service", "");

    for level in [
        "\u{1b}[31mERROR\u{1b}[0m",
        "\u{1b}[33m WARN\u{1b}[0m",
        "\u{1b}[32m INFO\u{1b}[0m",
        "\u{1b}[34mDEBUG\u{1b}[0m",
        "\u{1b}[90mTRACE\u{1b}[0m",
    ] {
        assert!(seen.contains(level), "{level:?}");
    }
}

#[test]
fn only_a_developer_at_a_terminal_reads_anything_but_json() {
    let piped = started("local_service", "", Stdio::piped()).wait_with_output();
    let piped = piped.expect("the service ends").stdout;

    assert_eq!(records_in(&String::from_utf8_lossy(&piped)), 7);
    assert!(records_in(&seen_at_a_terminal("service", "")) > 0);
}

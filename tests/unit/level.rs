//! The levels as a service meets them: read from its configuration, written to a record.

use dizge_logging::LogLevel;

const LEVELS: [LogLevel; 5] = [
    LogLevel::Trace,
    LogLevel::Debug,
    LogLevel::Info,
    LogLevel::Warn,
    LogLevel::Error,
];

#[test]
fn each_level_has_its_severity() {
    let written = LEVELS.map(|level| (level.severity_text(), level.severity_number()));

    assert_eq!(
        written,
        [
            ("TRACE", 1),
            ("DEBUG", 5),
            ("INFO", 9),
            ("WARN", 13),
            ("ERROR", 17),
        ]
    );
}

#[test]
fn a_written_level_reads_back_as_itself() {
    for level in LEVELS {
        assert_eq!(level.severity_text().parse(), Ok(level));
    }
}

#[test]
fn a_name_is_read_whatever_its_case_and_the_space_around_it() {
    for name in ["info", "Info", " INFO\n"] {
        assert_eq!(name.parse(), Ok(LogLevel::Info), "{name:?}");
    }
}

#[test]
fn warning_is_read_as_warn() {
    assert_eq!("WARNING".parse(), Ok(LogLevel::Warn));
}

#[test]
fn a_name_that_is_no_level_is_refused_by_name() {
    for name in ["DEBG", "", "FATAL", "off", "3"] {
        let error = name
            .parse::<LogLevel>()
            .expect_err("no level has this name");

        assert!(error.to_string().contains(&format!("{name:?}")), "{error}");
    }
}

#[test]
fn a_more_severe_level_is_the_greater_one() {
    assert!(LEVELS.is_sorted());
}

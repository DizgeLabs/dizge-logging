//! A record as one line of stdout.

use std::cmp::Reverse;

use serde_json::{Map, Value};

const MAX_BYTES: usize = 65_536;

const CUT: &str = "...[truncated]...";

/// How a record becomes text: `json` or `readable`. The second map is the identity of the program.
pub(crate) type Format = fn(&Map<String, Value>, &Map<String, Value>) -> String;

/// The line of a record. The texts of a record past `MAX_BYTES` lose their middle.
pub(crate) fn line_of(
    mut record: Map<String, Value>,
    program: &Map<String, Value>,
    written: Format,
) -> String {
    let mut line = written(&record, program);
    if line.len() <= MAX_BYTES {
        return line;
    }

    record.insert("logging.truncated".into(), true.into());
    line = written(&record, program);
    // Each text keeps 1 KB, unless even that is too much.
    for least in [1024, 0] {
        for name in cutting_order(&record) {
            if line.len() <= MAX_BYTES {
                return line;
            }
            if let Some(Value::String(text)) = record.get_mut(&name) {
                *text = shortened(text, line.len() - MAX_BYTES, least);
            }
            line = written(&record, program);
        }
    }
    line
}

pub(crate) fn json(record: &Map<String, Value>, _: &Map<String, Value>) -> String {
    let mut line = serde_json::to_string(record).expect("a record is plain JSON");
    line.push('\n');
    line
}

fn cutting_order(record: &Map<String, Value>) -> Vec<String> {
    let mut texts: Vec<(&String, &str)> = record
        .iter()
        .filter_map(|(name, value)| Some((name, value.as_str()?)))
        .collect();
    texts.sort_by_key(|(name, text)| {
        let turn = match name.as_str() {
            "exception.stacktrace" => 0,
            "exception.message" => 2,
            "message" => 3,
            _ => 1,
        };
        (turn, Reverse(text.len()))
    });
    texts.into_iter().map(|(name, _)| name.clone()).collect()
}

fn shortened(text: &str, excess: usize, least: usize) -> String {
    let kept = text.len().saturating_sub(excess + CUT.len()).max(least);
    if kept + CUT.len() >= text.len() {
        return text.into();
    }
    let head = text.floor_char_boundary(kept / 2);
    let tail = text.ceil_char_boundary(text.len() - kept / 2);
    format!("{}{CUT}{}", &text[..head], &text[tail..])
}

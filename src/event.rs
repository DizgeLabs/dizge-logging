//! What an event name and a message must look like, checked while the caller compiles.

#[must_use]
#[track_caller]
pub const fn event_name(name: &'static str) -> &'static str {
    assert!(
        is_event_name(name),
        "an event name is <domain>.<object>.<action>, in lowercase: media.image.resized"
    );
    name
}

#[must_use]
#[track_caller]
pub const fn fixed_message(text: &'static str) -> &'static str {
    let bytes = text.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        assert!(
            bytes[index] != b'{',
            "a message carries no values: write them as fields"
        );
        index += 1;
    }
    text
}

pub(crate) const fn is_event_name(name: &str) -> bool {
    let bytes = name.as_bytes();
    let mut parts = 1;
    let mut at_part_start = true;
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'a'..=b'z' => at_part_start = false,
            b'0'..=b'9' | b'_' if !at_part_start => {}
            b'.' if !at_part_start => {
                parts += 1;
                at_part_start = true;
            }
            _ => return false,
        }
        index += 1;
    }
    parts == 3 && !at_part_start
}

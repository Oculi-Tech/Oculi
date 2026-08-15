//! The Anchor event struct emitted by every `log!` call.

use anchor_lang::prelude::*;

use crate::LogLevel;

/// An Anchor event emitted by the `log!` macro family.
///
/// Each macro invocation emits exactly one `OculiEvent` via Anchor's
/// `emit!` infrastructure. On-chain this produces a `Program data:` log line
/// in the transaction metadata, encoded as base64.
///
/// ## Wire format
///
/// The outer envelope is Borsh-serialized by Anchor with an 8-byte
/// discriminator prefix derived from the type name — this part is Anchor's
/// own doing and unrelated to how `payload` is encoded. Fields follow in
/// declaration order:
///
/// ```text
/// [discriminator: 8 bytes]
/// [level: 1 byte (u8 repr)]
/// [event_name length: 4 bytes LE u32]
/// [event_name: n bytes UTF-8]
/// [payload length: 4 bytes LE u32]
/// [payload: m bytes — see below]
/// ```
///
/// `payload` itself uses Oculi's own self-describing format, not Borsh — see
/// [`crate::encoding`].
#[event]
pub struct OculiEvent {
    /// Severity of this event. Encoded as a single `u8` on the wire.
    pub level: LogLevel,

    /// Caller-supplied name identifying the logical event type,
    /// e.g. `"swap_executed"` or `"position_opened"`.
    ///
    /// Keep names short: every extra byte costs compute units and is paid for
    /// on every invocation.
    pub event_name: String,

    /// Self-describing bytes produced by [`log!`](crate::log): one
    /// `field_count` byte, then per field a `key_len/key/type_tag/value`
    /// tuple (see [`crate::encoding`] for the exact layout).
    ///
    /// Because the field names and types travel with the data, decoding
    /// off-chain does not require knowing the original Rust struct — a
    /// generic decoder that reads `field_count`, then loops over
    /// `key_len → key → type_tag → value`, recovers the full payload.
    pub payload: Vec<u8>,
}

impl OculiEvent {
    /// Constructs a new event.
    ///
    /// Prefer using the `log!` family of macros rather than calling this
    /// directly — they build `payload` using Oculi's field encoding and pass
    /// the result here before calling `emit!`.
    ///
    /// The `payload` argument should be bytes produced by that encoding.
    /// Passing arbitrary bytes is valid but will confuse any off-chain
    /// decoder that expects the `field_count`/`key`/`type_tag`/`value` layout.
    pub fn new(level: LogLevel, event_name: impl Into<String>, payload: Vec<u8>) -> Self {
        Self {
            level,
            event_name: event_name.into(),
            payload,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_sets_all_fields() {
        let event = OculiEvent::new(LogLevel::Info, "test_event", vec![1, 2, 3]);
        assert_eq!(event.level, LogLevel::Info);
        assert_eq!(event.event_name, "test_event");
        assert_eq!(event.payload, vec![1, 2, 3]);
    }

    #[test]
    fn new_accepts_string_and_str() {
        let from_str = OculiEvent::new(LogLevel::Warn, "from_str", vec![]);
        let from_string = OculiEvent::new(LogLevel::Warn, "from_str".to_string(), vec![]);
        assert_eq!(from_str.event_name, from_string.event_name);
    }
}

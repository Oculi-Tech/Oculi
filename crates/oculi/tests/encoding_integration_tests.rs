//! Integration tests for Oculi's self-describing wire format.
//!
//! `log!` (and its level wrappers) can't be exercised directly in a plain
//! `#[test]` — `emit!` requires the Anchor/Solana runtime. Instead, these
//! tests build the same buffer `log!`'s macro expansion builds (one
//! `field_count` byte, then per field: key length, key bytes, type tag,
//! value bytes — via [`oculi::OculiEncodeValue`]) and decode it back with a
//! **generic, schema-free decoder** that never references the original
//! field types. That proves the guarantee downstream indexers depend on:
//! any payload `log!` emits can be recovered without knowing the Rust
//! struct that produced it.

use anchor_lang::prelude::Pubkey;
use oculi::OculiEncodeValue;

// ============================================================================
// A minimal, schema-free decoder mirroring the TypeScript backend decoder.
// Lives here (not in the crate) because it's test-only tooling, not part of
// Oculi's public API — off-chain consumers decode with their own SDK.
// ============================================================================

#[derive(Debug, Clone, PartialEq)]
enum DecodedValue {
    U8(u8),
    U16(u16),
    U32(u32),
    U64(u64),
    U128(u128),
    I8(i8),
    I16(i16),
    I32(i32),
    I64(i64),
    Bool(bool),
    Str(String),
    Pubkey([u8; 32]),
}

fn decode_fields(bytes: &[u8]) -> Vec<(String, DecodedValue)> {
    if bytes.is_empty() {
        return Vec::new();
    }

    let mut offset = 0usize;
    let field_count = bytes[offset] as usize;
    offset += 1;

    let mut fields = Vec::with_capacity(field_count);
    for _ in 0..field_count {
        let key_len = bytes[offset] as usize;
        offset += 1;
        let key = String::from_utf8(bytes[offset..offset + key_len].to_vec()).unwrap();
        offset += key_len;

        let type_tag = bytes[offset];
        offset += 1;

        let value = match type_tag {
            0 => {
                let v = DecodedValue::U8(bytes[offset]);
                offset += 1;
                v
            }
            1 => {
                let v = DecodedValue::U16(u16::from_le_bytes(
                    bytes[offset..offset + 2].try_into().unwrap(),
                ));
                offset += 2;
                v
            }
            2 => {
                let v = DecodedValue::U32(u32::from_le_bytes(
                    bytes[offset..offset + 4].try_into().unwrap(),
                ));
                offset += 4;
                v
            }
            3 => {
                let v = DecodedValue::U64(u64::from_le_bytes(
                    bytes[offset..offset + 8].try_into().unwrap(),
                ));
                offset += 8;
                v
            }
            4 => {
                let v = DecodedValue::U128(u128::from_le_bytes(
                    bytes[offset..offset + 16].try_into().unwrap(),
                ));
                offset += 16;
                v
            }
            5 => {
                let v = DecodedValue::I8(bytes[offset] as i8);
                offset += 1;
                v
            }
            6 => {
                let v = DecodedValue::I16(i16::from_le_bytes(
                    bytes[offset..offset + 2].try_into().unwrap(),
                ));
                offset += 2;
                v
            }
            7 => {
                let v = DecodedValue::I32(i32::from_le_bytes(
                    bytes[offset..offset + 4].try_into().unwrap(),
                ));
                offset += 4;
                v
            }
            8 => {
                let v = DecodedValue::I64(i64::from_le_bytes(
                    bytes[offset..offset + 8].try_into().unwrap(),
                ));
                offset += 8;
                v
            }
            9 => {
                let v = DecodedValue::Bool(bytes[offset] == 1);
                offset += 1;
                v
            }
            10 => {
                let len =
                    u32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap()) as usize;
                offset += 4;
                let s = String::from_utf8(bytes[offset..offset + len].to_vec()).unwrap();
                offset += len;
                DecodedValue::Str(s)
            }
            11 => {
                let mut pk = [0u8; 32];
                pk.copy_from_slice(&bytes[offset..offset + 32]);
                offset += 32;
                DecodedValue::Pubkey(pk)
            }
            other => panic!("unknown type tag: {other}"),
        };

        fields.push((key, value));
    }

    fields
}

/// Encodes one field exactly like `log!`'s `__oculi_encode_field!` expansion does.
fn encode_field<T: OculiEncodeValue>(buf: &mut Vec<u8>, key: &str, value: &T) {
    buf.push(key.len() as u8);
    buf.extend_from_slice(key.as_bytes());
    buf.push(value.oculi_type_tag());
    value.oculi_encode_value(buf);
}

// ============================================================================
// Tests
// ============================================================================

#[test]
fn round_trip_matches_the_swap_executed_shape() {
    // Mirrors the struct used in the benchmark program and token_swap example —
    // this is what `log_info!("swap_executed", SwapExecuted { amount, user })`
    // encodes into.
    let amount: u64 = 500_000_000;
    let user = Pubkey::new_from_array([
        1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
        26, 27, 28, 29, 30, 31, 32,
    ]);

    let mut buf = Vec::new();
    buf.push(2u8); // field_count
    encode_field(&mut buf, "amount", &amount);
    encode_field(&mut buf, "user", &user);

    // Schema-free decode — the decoder never sees `amount: u64` or `user: Pubkey`,
    // only the bytes.
    let fields = decode_fields(&buf);
    assert_eq!(fields.len(), 2);
    assert_eq!(
        fields[0],
        ("amount".to_string(), DecodedValue::U64(500_000_000))
    );
    assert_eq!(
        fields[1],
        ("user".to_string(), DecodedValue::Pubkey(user.to_bytes()))
    );
}

#[test]
fn u64_field_is_little_endian() {
    let value: u64 = 1;
    let mut buf = Vec::new();
    value.oculi_encode_value(&mut buf);
    assert_eq!(buf, [1, 0, 0, 0, 0, 0, 0, 0]);
}

#[test]
fn empty_payload_survives_round_trip() {
    let mut buf = Vec::new();
    buf.push(0u8); // zero fields

    let fields = decode_fields(&buf);
    assert!(fields.is_empty());
}

#[test]
fn a_zero_length_payload_also_decodes_to_no_fields() {
    // `log!` always writes at least the field_count byte, but a decoder that
    // receives a genuinely empty payload (e.g. a legacy event) shouldn't panic.
    let fields = decode_fields(&[]);
    assert!(fields.is_empty());
}

#[test]
fn all_supported_types_round_trip_schema_free() {
    let name = "complex_test".to_string();
    let amount_u64: u64 = 18_446_744_073_709_551_615; // u64::MAX
    let amount_u128: u128 = 340_282_366_920_938_463_463_374_607_431_768_211_455; // u128::MAX
    let signed_amount: i64 = -9_223_372_036_854_775_808; // i64::MIN
    let count: u32 = 1_000_000;
    let fee_bps: u16 = 100;
    let is_enabled = true;

    let mut buf = Vec::new();
    buf.push(7u8); // field_count
    encode_field(&mut buf, "name", &name);
    encode_field(&mut buf, "amount_u64", &amount_u64);
    encode_field(&mut buf, "amount_u128", &amount_u128);
    encode_field(&mut buf, "signed_amount", &signed_amount);
    encode_field(&mut buf, "count", &count);
    encode_field(&mut buf, "fee_bps", &fee_bps);
    encode_field(&mut buf, "is_enabled", &is_enabled);

    let fields = decode_fields(&buf);
    assert_eq!(fields.len(), 7);
    assert_eq!(fields[0], ("name".to_string(), DecodedValue::Str(name)));
    assert_eq!(
        fields[1],
        ("amount_u64".to_string(), DecodedValue::U64(amount_u64))
    );
    assert_eq!(
        fields[2],
        ("amount_u128".to_string(), DecodedValue::U128(amount_u128))
    );
    assert_eq!(
        fields[3],
        (
            "signed_amount".to_string(),
            DecodedValue::I64(signed_amount)
        )
    );
    assert_eq!(fields[4], ("count".to_string(), DecodedValue::U32(count)));
    assert_eq!(
        fields[5],
        ("fee_bps".to_string(), DecodedValue::U16(fee_bps))
    );
    assert_eq!(
        fields[6],
        ("is_enabled".to_string(), DecodedValue::Bool(is_enabled))
    );
}

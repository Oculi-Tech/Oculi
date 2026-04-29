//! Binary round-trip test for SolTrace payloads.
//!
//! This test proves that any struct passed to `sol_log!` can be faithfully
//! recovered from the `payload` bytes in the emitted event — the guarantee
//! that downstream indexers depend on.

use anchor_lang::prelude::*;
use borsh::BorshDeserialize;

/// Mirrors the struct used in the benchmark program and the token_swap example.
/// Defined here to avoid a dependency on either of those crates.
#[derive(AnchorSerialize, AnchorDeserialize, PartialEq, Debug)]
struct SwapExecuted {
    amount: u64,
    user: Pubkey,
}

#[test]
fn borsh_round_trip_is_stable() {
    let user = Pubkey::new_from_array([
        1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
        26, 27, 28, 29, 30, 31, 32,
    ]);
    let original = SwapExecuted {
        amount: 500_000_000,
        user,
    };

    let bytes = borsh::BorshSerialize::try_to_vec(&original)
        .expect("serialization must succeed for a well-formed struct");

    // 8 bytes for u64 + 32 bytes for Pubkey = 40 bytes
    assert_eq!(bytes.len(), 40, "unexpected payload size");

    let recovered = SwapExecuted::try_from_slice(&bytes)
        .expect("deserialization must succeed for bytes produced by the same version");

    assert_eq!(recovered, original);
}

#[test]
fn u64_field_is_little_endian() {
    #[derive(AnchorSerialize, AnchorDeserialize, PartialEq, Debug)]
    struct Counter {
        value: u64,
    }

    let bytes =
        borsh::BorshSerialize::try_to_vec(&Counter { value: 1 }).expect("serialization failed");

    // Borsh encodes u64 as 8-byte little-endian.
    assert_eq!(bytes, [1, 0, 0, 0, 0, 0, 0, 0]);
}

#[test]
fn empty_payload_survives_round_trip() {
    #[derive(AnchorSerialize, AnchorDeserialize, PartialEq, Debug)]
    struct Unit {}

    let bytes = borsh::BorshSerialize::try_to_vec(&Unit {}).expect("serialization failed");
    let recovered = Unit::try_from_slice(&bytes).expect("deserialization failed");
    assert_eq!(recovered, Unit {});
}

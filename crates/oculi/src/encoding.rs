//! Self-describing, low-overhead binary encoding used by [`log!`](crate::log)
//! and its level-specific wrappers.
//!
//! # Why this exists
//!
//! Raw Borsh (`try_to_vec`) is cheap (~766 CU) but not self-describing — a
//! decoder needs the exact struct schema to make sense of the bytes. Routing
//! payloads through `serde` instead (JSON text, or MessagePack via
//! `rmp_serde`) makes them self-describing but costs ~12,000 CU on-chain —
//! *more* than `msg!()` — because both formats route every field through
//! serde's generic `Serializer` trait: growable buffers, per-primitive
//! format-selection branching, and `Result`-propagating call chains. That
//! machinery is cheap on x86 but expensive on the BPF VM, which meters
//! instructions directly instead of hiding them behind branch
//! prediction/pipelining.
//!
//! This module sidesteps all of that: [`OculiEncodeValue`] is a plain,
//! monomorphized trait (no dynamic dispatch, no `Result`, no
//! growable-buffer surprises). Every impl just pushes fixed-width bytes —
//! structurally the same style as Borsh's derived code — but it also writes
//! the field *name* and a *type tag* before each value, which is what makes
//! the wire format self-describing off-chain without a schema, at a small
//! (~800 CU) premium over raw Borsh.
//!
//! # Wire format
//!
//! ```text
//! [field_count: u8]
//! repeated field_count times:
//!   [key_len: u8][key: utf8 bytes]
//!   [type_tag: u8]
//!   [value: fixed-width bytes, shape depends on type_tag]
//! ```
//!
//! See [`log!`](crate::log) for the macro that emits this format from an
//! inline struct literal or `{ key: value }` list.

use anchor_lang::prelude::Pubkey;

/// Type tag written before each value on the wire. Off-chain decoders use
/// this to know how many bytes follow and how to interpret them — no
/// external schema required.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OculiTypeTag {
    /// `u8` — 1 byte, unsigned
    U8 = 0,
    /// `u16` — 2 bytes LE, unsigned
    U16 = 1,
    /// `u32` — 4 bytes LE, unsigned
    U32 = 2,
    /// `u64` — 8 bytes LE, unsigned
    U64 = 3,
    /// `u128` — 16 bytes LE, unsigned
    U128 = 4,
    /// `i8` — 1 byte, signed
    I8 = 5,
    /// `i16` — 2 bytes LE, signed
    I16 = 6,
    /// `i32` — 4 bytes LE, signed
    I32 = 7,
    /// `i64` — 8 bytes LE, signed
    I64 = 8,
    /// `bool` — 1 byte, 0 or 1
    Bool = 9,
    /// UTF-8 string — 4-byte LE length prefix + bytes
    String = 10,
    /// Solana `Pubkey` — 32 raw bytes (decode as base58 off-chain)
    Pubkey = 11,
}

/// A value that can be written into Oculi's wire format.
///
/// Every implementation is a direct, monomorphized function — no dynamic
/// dispatch, no heap allocation beyond appending to the caller's buffer, no
/// fallible paths. This mirrors how Borsh's derive macro generates code,
/// which is why this format targets Borsh-like compute cost while remaining
/// self-describing.
///
/// This trait is `#[doc(hidden)]`-adjacent plumbing for [`log!`](crate::log);
/// you should not need to call it directly.
pub trait OculiEncodeValue {
    /// The wire type tag for this Rust type.
    fn oculi_type_tag(&self) -> u8;

    /// Appends this value's bytes (not including the type tag) to `buf`.
    fn oculi_encode_value(&self, buf: &mut Vec<u8>);
}

macro_rules! impl_encode_uint {
    ($ty:ty, $tag:expr) => {
        impl OculiEncodeValue for $ty {
            #[inline(always)]
            fn oculi_type_tag(&self) -> u8 {
                $tag as u8
            }

            #[inline(always)]
            fn oculi_encode_value(&self, buf: &mut Vec<u8>) {
                buf.extend_from_slice(&self.to_le_bytes());
            }
        }
    };
}

impl_encode_uint!(u8, OculiTypeTag::U8);
impl_encode_uint!(u16, OculiTypeTag::U16);
impl_encode_uint!(u32, OculiTypeTag::U32);
impl_encode_uint!(u64, OculiTypeTag::U64);
impl_encode_uint!(u128, OculiTypeTag::U128);
impl_encode_uint!(i8, OculiTypeTag::I8);
impl_encode_uint!(i16, OculiTypeTag::I16);
impl_encode_uint!(i32, OculiTypeTag::I32);
impl_encode_uint!(i64, OculiTypeTag::I64);

impl OculiEncodeValue for bool {
    #[inline(always)]
    fn oculi_type_tag(&self) -> u8 {
        OculiTypeTag::Bool as u8
    }

    #[inline(always)]
    fn oculi_encode_value(&self, buf: &mut Vec<u8>) {
        buf.push(if *self { 1 } else { 0 });
    }
}

impl OculiEncodeValue for str {
    #[inline(always)]
    fn oculi_type_tag(&self) -> u8 {
        OculiTypeTag::String as u8
    }

    #[inline(always)]
    fn oculi_encode_value(&self, buf: &mut Vec<u8>) {
        let bytes = self.as_bytes();
        buf.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
        buf.extend_from_slice(bytes);
    }
}

impl OculiEncodeValue for String {
    #[inline(always)]
    fn oculi_type_tag(&self) -> u8 {
        self.as_str().oculi_type_tag()
    }

    #[inline(always)]
    fn oculi_encode_value(&self, buf: &mut Vec<u8>) {
        self.as_str().oculi_encode_value(buf)
    }
}

impl OculiEncodeValue for Pubkey {
    #[inline(always)]
    fn oculi_type_tag(&self) -> u8 {
        OculiTypeTag::Pubkey as u8
    }

    #[inline(always)]
    fn oculi_encode_value(&self, buf: &mut Vec<u8>) {
        buf.extend_from_slice(&self.to_bytes());
    }
}

// Blanket impl so callers can pass `&T` directly (the macro takes `&$value`).
impl<T: OculiEncodeValue + ?Sized> OculiEncodeValue for &T {
    #[inline(always)]
    fn oculi_type_tag(&self) -> u8 {
        (**self).oculi_type_tag()
    }

    #[inline(always)]
    fn oculi_encode_value(&self, buf: &mut Vec<u8>) {
        (**self).oculi_encode_value(buf)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn u64_encodes_fixed_width_le() {
        let mut buf = Vec::new();
        500_000_000u64.oculi_encode_value(&mut buf);
        assert_eq!(buf, 500_000_000u64.to_le_bytes().to_vec());
        assert_eq!(500_000_000u64.oculi_type_tag(), OculiTypeTag::U64 as u8);
    }

    #[test]
    fn string_encodes_length_prefixed() {
        let mut buf = Vec::new();
        "hello".oculi_encode_value(&mut buf);
        assert_eq!(&buf[0..4], &5u32.to_le_bytes());
        assert_eq!(&buf[4..], b"hello");
    }

    #[test]
    fn pubkey_encodes_32_raw_bytes() {
        let pk = Pubkey::new_unique();
        let mut buf = Vec::new();
        pk.oculi_encode_value(&mut buf);
        assert_eq!(buf.len(), 32);
        assert_eq!(buf, pk.to_bytes().to_vec());
    }
}

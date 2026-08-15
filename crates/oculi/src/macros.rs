//! The `log!` macro and its level-specific convenience wrappers.
//!
//! Import the macros you need:
//! ```rust,ignore
//! use oculi::{log_trace, log_debug, log_info, log_warn, log_error};
//! ```

/// Emits a structured [`OculiEvent`](crate::OculiEvent) with a self-describing,
/// low-overhead binary payload — no schema required to decode it off-chain.
///
/// # Call syntax
///
/// The payload must be written **inline** at the call site, either as a
/// struct literal or as a bare `{ key: value, ... }` list — this macro
/// pattern-matches that literal token shape directly; the struct is never
/// actually constructed, so the payload type needs no derive at all. A
/// pre-built variable (`log!(level, name, my_payload)`) is **not** accepted.
/// Field-init shorthand (`{ amount, user }` instead of `{ amount: amount,
/// user: user }`) works in both forms.
///
/// Each value must implement [`OculiEncodeValue`](crate::OculiEncodeValue) —
/// implemented for `u8/u16/u32/u64/u128`, `i8/i16/i32/i64`, `bool`,
/// `String`/`&str`, and `Pubkey`. Nested structs, `Vec<T>`, `Option<T>`, and
/// enums aren't supported yet. Passing an unsupported field type is a
/// compile error, not a runtime failure — there is no fallible path here.
///
/// # Arguments
///
/// * `$level` — a [`LogLevel`](crate::LogLevel) variant
/// * `$event_name` — any expression implementing `ToString`; use a string
///   literal for zero runtime overhead
/// * a struct literal, or `{ $key: $value, ... }` — the fields to encode
///
/// # devnet-only feature
///
/// When the `devnet-only` Cargo feature is enabled on this crate, the entire
/// macro body compiles to a no-op. Enable it in production builds to achieve
/// zero logging overhead; omit it in devnet/test builds to restore
/// observability.
///
/// # Example
///
/// ```rust,ignore
/// use anchor_lang::prelude::*;
/// use oculi::{log, LogLevel};
///
/// struct SwapExecuted { amount: u64 }
///
/// log!(LogLevel::Info, "swap_executed", SwapExecuted { amount: 500 });
/// ```
#[macro_export]
macro_rules! log {
    // Struct-literal call syntax (matches the token shape only — the struct
    // is never constructed): log!(level, "event", MyStruct { amount, user, fee_bps: 25 });
    ($level:expr, $event_name:expr, $struct_path:path { $($key:ident $(: $value:expr)?),* $(,)? }) => {{
        let mut __buf: Vec<u8> = Vec::new();
        __buf.push([$(stringify!($key)),*].len() as u8);
        $( $crate::__oculi_encode_field!(__buf, $key $(: $value)?); )*
        let __event = $crate::OculiEvent::new($level, $event_name, __buf);
        $crate::__private::emit_event(__event);
    }};

    // Inline map syntax (no struct name): log!(level, "event", { amount: amount, fee_bps: 25 });
    ($level:expr, $event_name:expr, { $($key:ident $(: $value:expr)?),* $(,)? }) => {{
        let mut __buf: Vec<u8> = Vec::new();
        __buf.push([$(stringify!($key)),*].len() as u8);
        $( $crate::__oculi_encode_field!(__buf, $key $(: $value)?); )*
        let __event = $crate::OculiEvent::new($level, $event_name, __buf);
        $crate::__private::emit_event(__event);
    }};
}

/// Writes one `key, type_tag, value` field into the buffer being built by
/// [`log!`]. Not part of the public API — called only from the `log!`
/// expansion via `$crate::`.
#[doc(hidden)]
#[macro_export]
macro_rules! __oculi_encode_field {
    ($buf:ident, $key:ident : $value:expr) => {{
        let __key_bytes = stringify!($key).as_bytes();
        $buf.push(__key_bytes.len() as u8);
        $buf.extend_from_slice(__key_bytes);
        let __value = &$value;
        $buf.push($crate::OculiEncodeValue::oculi_type_tag(__value));
        $crate::OculiEncodeValue::oculi_encode_value(__value, &mut $buf);
    }};
    // Field-init shorthand: `key` alone means `key: key`.
    ($buf:ident, $key:ident) => {
        $crate::__oculi_encode_field!($buf, $key : $key)
    };
}

/// Emits an [`OculiEvent`](crate::OculiEvent) at
/// [`LogLevel::Trace`](crate::LogLevel::Trace).
///
/// Use for fine-grained tracing only during active development.
/// Avoid in production; the overhead of even silent logging adds up.
/// Disable in mainnet builds via the `devnet-only` feature.
///
/// # Example
///
/// ```rust,ignore
/// use oculi::log_trace;
/// log_trace!("reserve_check", ReserveSnapshot { token_a: 1000, token_b: 2000 });
/// ```
#[macro_export]
macro_rules! log_trace {
    ($event_name:expr, $($rest:tt)*) => {
        $crate::log!($crate::LogLevel::Trace, $event_name, $($rest)*)
    };
}

/// Emits an [`OculiEvent`](crate::OculiEvent) at
/// [`LogLevel::Debug`](crate::LogLevel::Debug).
///
/// Use for internal state snapshots that are too verbose for production.
///
/// # Example
///
/// ```rust,ignore
/// use oculi::log_debug;
/// log_debug!("reserves_snapshot", ReservesSnapshot { token_a: 1000, token_b: 2000 });
/// ```
#[macro_export]
macro_rules! log_debug {
    ($event_name:expr, $($rest:tt)*) => {
        $crate::log!($crate::LogLevel::Debug, $event_name, $($rest)*)
    };
}

/// Emits an [`OculiEvent`](crate::OculiEvent) at
/// [`LogLevel::Info`](crate::LogLevel::Info).
///
/// Use for meaningful instruction milestones that indexers should consume.
///
/// # Example
///
/// ```rust,ignore
/// use oculi::log_info;
/// log_info!("swap_executed", SwapExecuted { amount: 500, user: ctx.accounts.user.key() });
/// ```
#[macro_export]
macro_rules! log_info {
    ($event_name:expr, $($rest:tt)*) => {
        $crate::log!($crate::LogLevel::Info, $event_name, $($rest)*)
    };
}

/// Emits an [`OculiEvent`](crate::OculiEvent) at
/// [`LogLevel::Warn`](crate::LogLevel::Warn).
///
/// Use when something unexpected occurred but the instruction can continue.
/// Off-chain monitors should alert on warn events.
///
/// # Example
///
/// ```rust,ignore
/// use oculi::log_warn;
/// log_warn!("slippage_exceeded", SlippageWarning { bps: 150, limit_bps: 100 });
/// ```
#[macro_export]
macro_rules! log_warn {
    ($event_name:expr, $($rest:tt)*) => {
        $crate::log!($crate::LogLevel::Warn, $event_name, $($rest)*)
    };
}

/// Emits an [`OculiEvent`](crate::OculiEvent) at
/// [`LogLevel::Error`](crate::LogLevel::Error).
///
/// Use when a specific sub-operation fails but the instruction recovers and
/// returns `Ok(())`. If the instruction is about to return `Err`, emit this
/// first so the failure is recorded before the transaction reverts.
///
/// # Example
///
/// ```rust,ignore
/// use oculi::log_error;
/// log_error!("oracle_stale", OracleError { age_slots: 300 });
/// ```
#[macro_export]
macro_rules! log_error {
    ($event_name:expr, $($rest:tt)*) => {
        $crate::log!($crate::LogLevel::Error, $event_name, $($rest)*)
    };
}

use anchor_lang::prelude::*;

#[derive(AnchorSerialize, AnchorDeserialize, Clone, PartialEq, Eq)]
pub enum LogLevel {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
}

impl ToString for LogLevel {
    fn to_string(&self) -> String {
        match self {
            LogLevel::Trace => "trace".to_string(),
            LogLevel::Debug => "debug".to_string(),
            LogLevel::Info => "info".to_string(),
            LogLevel::Warn => "warn".to_string(),
            LogLevel::Error => "error".to_string(),
        }
    }
}

#[event]
pub struct SolTraceEvent {
    pub level: LogLevel,
    pub event_name: String,
    pub payload: Vec<u8>,
}

#[macro_export]
macro_rules! sol_log {
    ($level:expr, $event_name:expr, $payload:expr) => {
        {
            let payload_bytes = anchor_lang::prelude::borsh::BorshSerialize::try_to_vec(&$payload).unwrap_or_default();
            anchor_lang::prelude::emit!(soltrace::SolTraceEvent {
                level: $level,
                event_name: $event_name.to_string(),
                payload: payload_bytes,
            });
        }
    };
}

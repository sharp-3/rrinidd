use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum DnsError {
    #[error("unexpected end of message")]
    UnexpectedEof,
    #[error("invalid opcode: {0} (must be 0..=15)")]
    InvalidOpcode(u8),
    #[error("invalid rcode: {0} (must be 0..=15)")]
    InvalidRcode(u8),
    #[error("empty label")]
    EmptyLabel,
    #[error("label too long: {0} bytes (max 63)")]
    LabelTooLong(usize),
}

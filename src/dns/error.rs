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
    #[error("name too long (max 255 bytes)")]
    NameTooLong,
    #[error("invalid label type: {0:#04x}")]
    InvalidLabelType(u8),
    #[error("invalid compression pointer: {0:#06x}")]
    InvalidPointer(usize),
    #[error("relative name")]
    RelativeName,
    #[error("invalid escape")]
    InvalidEscape,
    #[error("trailing data after name")]
    TrailingData,
}

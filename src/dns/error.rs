use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum DnsError {
    #[error("unexpected end of message")]
    UnexpectedEof,
}

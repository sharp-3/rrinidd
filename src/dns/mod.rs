mod error;
pub use error::DnsError;

mod wire;
pub use wire::FromWire;
pub use wire::Reader;
pub use wire::ToWire;
pub use wire::Writer;

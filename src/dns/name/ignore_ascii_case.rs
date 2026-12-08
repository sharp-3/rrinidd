use std::fmt;
use std::hash::{Hash, Hasher};

use crate::dns::name::DomainName;

/// ASCII の大文字・小文字を無視して比較・ハッシュするドメイン名
#[derive(Debug, Clone, Copy)]
pub struct IgnoreAsciiCase<N: DomainName>(pub N);

impl<N: DomainName, M: DomainName> PartialEq<IgnoreAsciiCase<M>> for IgnoreAsciiCase<N> {
    fn eq(&self, other: &IgnoreAsciiCase<M>) -> bool {
        self.0.eq_ignore_ascii_case(&other.0)
    }
}

impl<N: DomainName> Eq for IgnoreAsciiCase<N> {}

impl<N: DomainName> Hash for IgnoreAsciiCase<N> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        for label in self.0.labels() {
            state.write_u8(label.len() as u8);
            for b in label.as_bytes() {
                state.write_u8(b.to_ascii_lowercase());
            }
        }
        state.write_u8(0);
    }
}

impl<N: DomainName> fmt::Display for IgnoreAsciiCase<N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

use std::fmt;

use crate::dns::name::{Labels, Name, NameBuf, NameRef};

mod sealed {
    pub trait Sealed {}
}

/// `&Name`、`NameBuf`、`NameRef` のいずれか
pub trait DomainName: sealed::Sealed + fmt::Display {
    fn labels(&self) -> Labels<'_>;

    fn to_name_buf(&self) -> NameBuf {
        NameBuf::from_labels(self.labels())
    }

    fn eq_ignore_ascii_case(&self, other: &impl DomainName) -> bool {
        self.labels().eq_ignore_ascii_case(other.labels())
    }
}

impl sealed::Sealed for &Name {}
impl sealed::Sealed for NameBuf {}
impl sealed::Sealed for NameRef<'_> {}

impl DomainName for &Name {
    fn labels(&self) -> Labels<'_> {
        Name::labels(self)
    }
}

impl DomainName for NameBuf {
    fn labels(&self) -> Labels<'_> {
        Name::labels(self)
    }
}

impl DomainName for NameRef<'_> {
    fn labels(&self) -> Labels<'_> {
        NameRef::labels(self)
    }
}

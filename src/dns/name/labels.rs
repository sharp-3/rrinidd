use std::fmt;
use std::iter::FusedIterator;

use crate::dns::DnsError;
use crate::dns::name::Label;

pub(super) enum Step<'a> {
    Label(&'a Label, usize),
    Pointer(usize),
    End,
}

pub(super) fn step(bytes: &[u8], pos: usize) -> Result<Step<'_>, DnsError> {
    match bytes.get(pos..).unwrap_or_default() {
        [] => Err(DnsError::UnexpectedEof),
        [0, ..] => Ok(Step::End),
        [len @ 1..=63, rest @ ..] => {
            let len = usize::from(*len);
            let label = rest.get(..len).ok_or(DnsError::UnexpectedEof)?;
            Ok(Step::Label(
                Label::from_bytes_unchecked(label),
                pos + 1 + len,
            ))
        }
        [hi @ 0xc0..=0xff, lo, ..] => Ok(Step::Pointer(
            usize::from(hi & 0x3f) << 8 | usize::from(*lo),
        )),
        [0xc0..=0xff] => Err(DnsError::UnexpectedEof),
        [b, ..] => Err(DnsError::InvalidLabelType(*b)),
    }
}

/// 検査済みのドメイン名のラベルを先頭から返す
#[derive(Clone)]
pub struct Labels<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Labels<'a> {
    pub(crate) fn new(bytes: &'a [u8], pos: usize) -> Self {
        Self { bytes, pos }
    }

    pub(crate) fn eq_ignore_ascii_case(self, other: Labels<'_>) -> bool {
        let mut other = other;
        for label in self {
            match other.next() {
                Some(o) if label.eq_ignore_ascii_case(o) => {}
                _ => return false,
            }
        }
        other.next().is_none()
    }
}

impl<'a> Iterator for Labels<'a> {
    type Item = &'a Label;

    fn next(&mut self) -> Option<&'a Label> {
        loop {
            match step(self.bytes, self.pos) {
                Ok(Step::Label(label, next)) => {
                    self.pos = next;
                    return Some(label);
                }
                Ok(Step::Pointer(target)) => self.pos = target,
                Ok(Step::End) => return None,
                Err(e) => unreachable!("labels of a validated name: {e}"),
            }
        }
    }
}

impl FusedIterator for Labels<'_> {}

pub(super) fn fmt_labels(labels: Labels<'_>, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    let mut root = true;
    for label in labels {
        write!(f, "{label}.")?;
        root = false;
    }
    if root {
        f.write_str(".")?;
    }
    Ok(())
}

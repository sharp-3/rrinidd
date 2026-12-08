const BASE: usize = 0x000C;
const MAX_OFFSET: usize = 0x3FFF;

/// 圧縮ポインタの参照先になれるラベルの開始位置
pub(crate) struct LabelOffsets([u8; 2047]); // (0x3FFF - 0x000C) / u8::BITS

impl LabelOffsets {
    pub(crate) fn new() -> Self {
        Self([0; 2047])
    }

    fn index(offset: usize) -> Option<usize> {
        (BASE..=MAX_OFFSET).contains(&offset).then(|| offset - BASE)
    }

    pub(crate) fn insert(&mut self, offset: usize) {
        if let Some(i) = Self::index(offset) {
            self.0[i / 8] |= 1 << (i % 8);
        }
    }

    pub(crate) fn contains(&self, offset: usize) -> bool {
        Self::index(offset).is_some_and(|i| self.bit(i))
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.0.len() * 8)
            .filter(|&i| self.bit(i))
            .map(|i| i + BASE)
    }

    fn bit(&self, i: usize) -> bool {
        self.0[i / 8] & 1 << (i % 8) != 0
    }
}

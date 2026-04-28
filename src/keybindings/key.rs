#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Key {
    pub vk: u8,
}

impl Key {
    #[inline]
    pub const fn new(vk: u8) -> Self {
        Self { vk }
    }

    #[inline]
    pub fn from_u32(vk: u32) -> Self {
        Self::new(vk as u8)
    }

    #[inline]
    pub fn as_usize(self) -> usize {
        self.vk as usize
    }

    #[inline]
    pub fn as_i32(self) -> i32 {
        self.vk as i32
    }
}

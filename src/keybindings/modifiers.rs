use crate::{
    Key,
};
use windows::{
    Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState,
};


const MOD_KEYS: [Key; 8] = [
    Key::new(0x5B), // VK_LWIN
    Key::new(0x5C), // VK_RWIN
    Key::new(0xA0), // VK_LSHIFT
    Key::new(0xA1), // VK_RSHIFT
    Key::new(0xA2), // VK_LCONTROL
    Key::new(0xA3), // VK_RCONTROL
    Key::new(0xA4), // VK_LMENU
    Key::new(0xA5), // VK_RMENU
];
const MOD_BITMASK_MAP: [u8; 256] = {
    let mut map = [0; 256];
    map[0x5B] = 1 << 0;
    map[0x5C] = 1 << 1;
    map[0xA0] = 1 << 2;
    map[0xA1] = 1 << 3;
    map[0xA2] = 1 << 4;
    map[0xA3] = 1 << 5;
    map[0xA4] = 1 << 6;
    map[0xA5] = 1 << 7;
    map
};


#[derive(Clone, Copy, PartialEq, Eq)]
pub struct ModMask {
    mask: u8,
}

impl ModMask {
    #[inline]
    pub fn from_keys(keys: &[Key]) -> Self {
        let mut mask = 0;
        for key in keys {
            let bitmask = key_to_mod_bitmask(*key);
            mask |= bitmask;
        }
        Self { mask }
    }

    pub fn current_state() -> Self {
        let mut mask = 0;
        for key in MOD_KEYS {
            let keydown = unsafe { GetAsyncKeyState(key.as_i32()) < 0 };
            let bitmask = key_to_mod_bitmask(key);
            if keydown {
                mask |= bitmask;
            }
            // don't need an else block for !keydown because the mask was initially 0.
        }
        Self { mask }
    }

    #[inline]
    pub fn insert(&mut self, key: Key) {
        let bitmask = key_to_mod_bitmask(key);
        // don't even need a comdition for if the bitmask exists or not because if not it returns 0 and this won't affect anything
        self.mask |= bitmask;
    }

    #[inline]
    pub fn remove(&mut self, key: Key) {
        let bitmask = key_to_mod_bitmask(key);
        // same comment thing as above ^^^
        self.mask &= !bitmask;
    }
}


/// If the key is not a valid mod key this function will return 0.
#[inline]
fn key_to_mod_bitmask(key: Key) -> u8 {
    unsafe { *MOD_BITMASK_MAP.get_unchecked(key.as_usize()) }
}

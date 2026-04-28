use crate::{
    ModMask,
    Key,
    messaging,
    Message,
    keybindings,
};
use std::{
    cell::RefCell,
    ffi::c_void,
};
use windows::{
    Win32::{
        UI::{
            WindowsAndMessaging::{
                CallNextHookEx,
                HHOOK,
                KBDLLHOOKSTRUCT,
                WM_KEYDOWN,
                WM_SYSKEYDOWN,
            },
        },
        Foundation::{
            WPARAM,
            LPARAM,
            LRESULT,
        }
    },
};


thread_local! {
    /// Contains the current modifier key state and only needs to be accessed in the keyboard hook thread.
    static MOD_MASK: RefCell<ModMask> = RefCell::new(ModMask::current_state());
}


/// Clones and returns the current ```MOD_MASK``` state.
#[inline]
fn clone_modmask() -> ModMask {
    MOD_MASK.with_borrow(|m| m.clone())
}


/// A low level keyboard hook; handles keyboard events.
pub extern "system" fn keyboard_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    unsafe {
        if code < 0 {
            return CallNextHookEx(Some(HHOOK(0 as *mut c_void)), code, wparam, lparam);
        }
        let keydown = wparam.0 as u32 == WM_KEYDOWN || wparam.0 as u32 == WM_SYSKEYDOWN;
        let event = *(lparam.0 as *const KBDLLHOOKSTRUCT);
        let key = Key::from_u32(event.vkCode);

        if keydown {
            // get the mask before inserting the key for correct keybind matching
            let modmask = clone_modmask();
            MOD_MASK.with_borrow_mut(|mods| mods.insert(key));
            if let Some(binding) = keybindings::get(key, modmask) {
                let msg = Message::RunActions { id: binding.actions_id_p };
                messaging::send(msg);
                if binding.inhibit_p { return LRESULT(1) }
            }
        } else {
            MOD_MASK.with_borrow_mut(|mods| mods.remove(key));
            // get the mask after removing the key for correct keybind matching
            let modmask = clone_modmask();
            if let Some(binding) = keybindings::get(key, modmask) {
                let msg = Message::RunActions { id: binding.actions_id_r };
                messaging::send(msg);
                if binding.inhibit_r { return LRESULT(1) }
            }
        }

        CallNextHookEx(Some(HHOOK(0 as *mut c_void)), code, wparam, lparam)
    }
}

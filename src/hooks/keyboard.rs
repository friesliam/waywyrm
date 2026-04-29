use crate::{
    Key,
    messaging,
    Message,
    keybindings,
    hooks,
    hooks::MOD_MASK,
};
use windows::{
    Win32::{
        UI::{
            WindowsAndMessaging::{
                CallNextHookEx,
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


/// A low level keyboard hook; handles keyboard events.
pub extern "system" fn keyboard_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    unsafe {
        if code < 0 {
            return CallNextHookEx(None, code, wparam, lparam);
        }
        let keydown = wparam.0 as u32 == WM_KEYDOWN || wparam.0 as u32 == WM_SYSKEYDOWN;
        let event = *(lparam.0 as *const KBDLLHOOKSTRUCT);
        let key = Key::from_u32(event.vkCode);

        if keydown {
            // get the mask before inserting the key for correct keybind matching
            let modmask = hooks::clone_modmask();
            MOD_MASK.with_borrow_mut(|mods| mods.insert(key));
            if let Some(binding) = keybindings::get(key, modmask) {
                hooks::set_triggered(key, true);
                let msg = Message::RunActions { id: binding.actions_id_p };
                messaging::send(msg);
                if binding.inhibit_p { return LRESULT(1) }
            }
        } else {
            MOD_MASK.with_borrow_mut(|mods| mods.remove(key));
            // get the mask after removing the key for correct keybind matching
            let modmask = hooks::clone_modmask();
            if let Some(binding) = keybindings::get(key, modmask) {
                let was_triggered = hooks::was_triggered(key);
                hooks::set_triggered(key, false);
                // still run actions if the keybinding was not initially triggered because it pretty much is now
                let msg = Message::RunActions { id: binding.actions_id_r };
                messaging::send(msg);
                // if the keybinding was not triggered on the press, do not inhibit
                if binding.inhibit_r && was_triggered { return LRESULT(1) }
            }
        }

        CallNextHookEx(None, code, wparam, lparam)
    }
}

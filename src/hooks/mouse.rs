use crate::{
    Message,
    messaging,
    Key,
    hooks,
    //hooks::MOD_MASK,
    keybindings,
};
use windows::{
    Win32::{
        UI::{
            WindowsAndMessaging::{
                CallNextHookEx,
                WM_MOUSEMOVE,
                WM_LBUTTONDOWN,
                WM_LBUTTONUP,
                WM_RBUTTONDOWN,
                WM_RBUTTONUP,
                MSLLHOOKSTRUCT,
            },
        },
        Foundation::{
            WPARAM,
            LPARAM,
            LRESULT,
        }
    },
};


/// Low level mouse hook.
pub extern "system" fn mouse_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code < 0 {
        return unsafe { CallNextHookEx(None, code, wparam, lparam) };
    }

    let action = wparam.0 as u32;

    match action {
        WM_MOUSEMOVE => {
            mouse_move_proc(lparam);
        },
        WM_LBUTTONDOWN => {
            println!("lclick");
            let key = Key::from_u32(0x01);
            let modmask = hooks::clone_modmask();
            //MOD_MASK.with_borrow_mut(|mods| mods.insert(key)); // don't need because no mouse buttons are mods as of now
            if let Some(binding) = keybindings::get(key, modmask) {
                hooks::set_triggered(key, true);
                let msg = Message::RunActions { id: binding.actions_id_p };
                messaging::send(msg);
                if binding.inhibit_p { return LRESULT(1) }
            }
        },
        WM_LBUTTONUP => {
            let key = Key::from_u32(0x01);
            let modmask = hooks::clone_modmask();
            if let Some(binding) = keybindings::get(key, modmask) {
                let was_triggered = hooks::was_triggered(key);
                hooks::set_triggered(key, false);
                let msg = Message::RunActions { id: binding.actions_id_r };
                messaging::send(msg);
                if binding.inhibit_r && was_triggered { return LRESULT(1) }
            }
        },
        WM_RBUTTONDOWN => {
            let key = Key::from_u32(0x02);
            let modmask = hooks::clone_modmask();
            if let Some(binding) = keybindings::get(key, modmask) {
                hooks::set_triggered(key, true);
                let msg = Message::RunActions { id: binding.actions_id_p };
                messaging::send(msg);
                if binding.inhibit_p { return LRESULT(1) }
            }
        },
        WM_RBUTTONUP => {
            let key = Key::from_u32(0x02);
            let modmask = hooks::clone_modmask();
            if let Some(binding) = keybindings::get(key, modmask) {
                let was_triggered = hooks::was_triggered(key);
                hooks::set_triggered(key, false);
                let msg = Message::RunActions { id: binding.actions_id_r };
                messaging::send(msg);
                if binding.inhibit_r && was_triggered { return LRESULT(1) }
            }
        },
        _ => { }
    }
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}


/// Handles mouse movement.
#[inline]
fn mouse_move_proc(lparam: LPARAM) {
    let event = unsafe { *(lparam.0 as *const MSLLHOOKSTRUCT) };
    let point = event.pt;
    let msg = Message::MouseMoved { point };
    messaging::send(msg);
}

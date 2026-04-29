mod keyboard;
mod mouse;

use self::{
    keyboard::keyboard_proc,
    mouse::mouse_proc,
};
use crate::{
    ModMask,
    Key,
};
use std::{
    ffi::c_void,
    thread,
    ptr,
    sync::atomic::{
        AtomicPtr,
        AtomicU32,
        Ordering,
    },
    cell::RefCell,
};
use windows::{
    Win32::{
        Foundation::{
            HINSTANCE,
            HWND,
            WPARAM,
            LPARAM,
        },
        System::Threading::{
            GetCurrentThreadId,
        },
        UI::{
            WindowsAndMessaging::{
                DispatchMessageW,
                GetMessageW,
                MSG,
                SetWindowsHookExW,
                TranslateMessage,
                WH_KEYBOARD_LL,
                WH_MOUSE_LL,
                UnhookWindowsHookEx,
                HHOOK,
                PostThreadMessageW,
                WM_QUIT,
            },
        },
    },
};


static THREAD_ID: AtomicU32 = AtomicU32::new(0);
static KEYBOARD_HOOK: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());
static MOUSE_HOOK: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());


thread_local! {
    /// Contains the current modifier key state and only needs to be accessed in the keyboard hook thread.
    /// All hooks that access this must be on the same thread.
    static MOD_MASK: RefCell<ModMask> = RefCell::new(ModMask::current_state());

    /// Stores whether a keybind was triggered so that on the release it can be determined whether or not to trigger the release or inhibit.
    static TRIGGERED_BINDS: RefCell<[bool; 256]> = RefCell::new([false; 256]);
}


/// Clones and returns the current ```MOD_MASK``` state.
#[inline]
fn clone_modmask() -> ModMask {
    MOD_MASK.with_borrow(|m| m.clone())
}

/// Returns whether or not a keybinding was triggered on the keypress.
#[inline]
fn was_triggered(key: Key) -> bool {
    TRIGGERED_BINDS.with_borrow(|t| t[key.as_usize()])
}

/// Sets whether a keybinding was triggered the last press.
#[inline]
fn set_triggered(key: Key, triggered: bool) {
    TRIGGERED_BINDS.with_borrow_mut(|t| t[key.as_usize()] = triggered);
}


/// Launches the hook event thread.
pub fn launch() {
    thread::spawn(move || unsafe {
        THREAD_ID.store(GetCurrentThreadId(), Ordering::Relaxed);

        let keyboard_hook = SetWindowsHookExW(
            WH_KEYBOARD_LL,
            Some(keyboard_proc),
            Some(HINSTANCE(0 as *mut c_void)),
            0);

        let mouse_hook = SetWindowsHookExW(
            WH_MOUSE_LL,
            Some(mouse_proc),
            Some(HINSTANCE(0 as *mut c_void)),
            0);

        KEYBOARD_HOOK.store(keyboard_hook.unwrap().0, Ordering::Relaxed); // currently just crashes if there is an error creating a keyboard hook <--------
        MOUSE_HOOK.store(mouse_hook.unwrap().0, Ordering::Relaxed);

        let mut msg = MSG::default();

        while GetMessageW(&mut msg, Some(HWND(0 as *mut c_void)), 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    });
}

/// Stops the hook event thread.
pub fn destroy() {
    let keyboard_hook = KEYBOARD_HOOK.swap(ptr::null_mut(), Ordering::Relaxed);
    let mouse_hook = MOUSE_HOOK.swap(ptr::null_mut(), Ordering::Relaxed);
    let thread_id = THREAD_ID.load(Ordering::Relaxed);

    if !keyboard_hook.is_null() {
        let _ = unsafe { UnhookWindowsHookEx(HHOOK(keyboard_hook)) };
    }
    if !mouse_hook.is_null() {
        let _ = unsafe { UnhookWindowsHookEx(HHOOK(mouse_hook)) };
    }
    if thread_id != 0 {
        let _ = unsafe { PostThreadMessageW(thread_id, WM_QUIT, WPARAM(0), LPARAM(0)) };
    }
}

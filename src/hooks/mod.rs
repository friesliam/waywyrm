mod keyboard;

use self::{
    keyboard::keyboard_proc,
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


/// Launches the hook event thread.
pub fn launch() {
    thread::spawn(move || unsafe {
        THREAD_ID.store(GetCurrentThreadId(), Ordering::Relaxed);

        let keyboard_hook = SetWindowsHookExW(
            WH_KEYBOARD_LL,
            Some(keyboard_proc),
            Some(HINSTANCE(0 as *mut c_void)),
            0);

        KEYBOARD_HOOK.store(keyboard_hook.unwrap().0, Ordering::Relaxed); // currently just crashes if there is an error creating a keyboard hook <--------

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
    let thread_id = THREAD_ID.load(Ordering::Relaxed);

    if !keyboard_hook.is_null() {
        let _ = unsafe { UnhookWindowsHookEx(HHOOK(keyboard_hook)) };
    }
    if thread_id != 0 {
        let _ = unsafe { PostThreadMessageW(thread_id, WM_QUIT, WPARAM(0), LPARAM(0)) };
    }
}

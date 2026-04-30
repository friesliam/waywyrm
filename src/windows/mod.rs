mod window;
mod interaction;

pub use self::{
    window::{
        ManagementStyle,
        Window,
    },
    interaction::{
        WindowInteraction,
        WindowInteractionType,
        WindowEdge,
    }
};
use windows::Win32::{
    Foundation::{
        HWND,
        LPARAM,
    },
    UI::WindowsAndMessaging::{
        EnumWindows,
        IsWindowVisible,
    },
};
use windows_core::{
    BOOL,
};


/// Contains relevant data about each window.
pub struct Windows {
    windows: Vec<Window>,
}

impl Windows {
    #[inline]
    fn empty() -> Self {
       let windows = Vec::new();
       Self { windows }
    }

    /// Constructs a new instance of ```Windows``` from the current open windows.
    pub fn new() -> Self {
        let mut windows = Self::empty();
        let _ = unsafe { EnumWindows(Some(enum_windows_func), LPARAM(&mut windows as *mut _ as isize)) };
        windows
    }

    /// Inserts a new ```Window``` object to the list given its ```HWND```.
    pub fn insert(&mut self, hwnd: HWND) {
        let window = Window::from_hwnd(hwnd);
        self.windows.push(window);
    }

    /// Removes a window from the list given its ```HWND```.
    #[inline]
    pub fn remove(&mut self, hwnd: HWND) {
        let idx = self.windows.iter().position(|w| hwnd == w.hwnd());
        if let Some(idx) = idx {
            self.windows.swap_remove(idx);
        }
    }
}


extern "system" fn enum_windows_func(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let windows = unsafe { &mut *(lparam.0 as *mut Windows) };

    // skip invisible windows
    let visible = unsafe { IsWindowVisible(hwnd).as_bool() };
    if !visible {
        return true.into();
    }

    windows.insert(hwnd);
    true.into()
}

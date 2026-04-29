use windows::Win32::{
    Foundation::{
        HWND,
        //RECT,
    },
    UI::{
        HiDpi::{
            GetDpiForWindow,
        }
    }
};


/// Defines the window management style for some window.
pub enum ManagementStyle {
    Floating,
    Tiled,
}

/// Holds data about a certain window.
pub struct Window {
    hwnd: HWND,
    style: ManagementStyle,
    //rect: RECT,
}

impl Window {
    pub fn from_hwnd(hwnd: HWND) -> Self {
        let style = ManagementStyle::Floating;
        Self { hwnd, style }
    }

    #[inline]
    pub fn hwnd(&self) -> HWND {
        self.hwnd
    }
}

use crate::{
    ActionsID,
};
use windows::Win32::{
    Foundation::POINT,
};


pub enum Message {
    MouseMoved { point: POINT },
    RunActions { id: ActionsID },
    WindowFocused { hwnd: u32 },
    WindowCreated { hwnd: u32 },
    WindowDestroyed { hwnd: u32 },
}

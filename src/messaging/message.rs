use crate::{
    ActionsID,
};


pub enum Message {
    MouseMoved { x: u32, y: u32 },
    RunActions { id: ActionsID },
    WindowFocused { hwnd: u32 },
    WindowCreated { hwnd: u32 },
    WindowDestroyed { hwnd: u32 },
}

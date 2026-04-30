use windows::Win32::{
    Foundation::{
        HWND,
        POINT,
        RECT,
    },
};


/// Defines information needed to implement window interactions such as drag and resize.
pub struct WindowInteraction {
    pub hwnd: HWND,
    pub start_rect: RECT,
    pub start_mouse: POINT,
    pub category: WindowInteractionType,
}

impl WindowInteraction {
    /// Constructs a new ```WindowInteraction``` instance.
    #[inline]
    pub fn new(hwnd: HWND, start_mouse: POINT, start_rect: RECT, category: WindowInteractionType) -> Self {
        Self { hwnd, start_rect, start_mouse, category }
    }
}


pub enum WindowInteractionType {
    Drag,
    //DragSnap // or should it just check if it's tiled or not?
    Resize(WindowEdge),
    //ResizeRetainAspect,
}


#[derive(Clone, Copy)]
pub enum WindowEdge {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

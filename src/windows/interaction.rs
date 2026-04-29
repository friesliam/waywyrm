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
    pub init_width: i32,
    pub init_height: i32,
    pub grab_offset_x: i32,
    pub grab_offset_y: i32,
    pub category: WindowInteractionType,
}

impl WindowInteraction {
    /// Constructs a new ```WindowInteraction``` instance.
    #[inline]
    pub fn new(hwnd: HWND, mouse: POINT, rect: RECT, category: WindowInteractionType) -> Self {
        let init_width = rect.right - rect.left;
        let init_height = rect.bottom - rect.top;
        let grab_offset_x = mouse.x - rect.left;
        let grab_offset_y = mouse.y - rect.top;
        Self { hwnd, init_width, init_height, grab_offset_x, grab_offset_y, category }
    }
}


pub enum WindowInteractionType {
    Drag,
    //DragSnap // or should it just check if it's tiled or not?
    //Resize,
    //ResizeRetainAspect,
}

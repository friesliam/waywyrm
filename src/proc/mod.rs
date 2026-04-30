use crate::{
    ActionsID,
    ControlFlow,
    Message,
    actions,
    Action,
    WindowInteraction,
    WindowInteractionType,
    WindowEdge,
};
use windows::Win32::{
    Foundation::{
        HWND,
        LPARAM,
        POINT,
        RECT,
        WPARAM,
    },
    UI::WindowsAndMessaging::{
        GetCursorPos,
        GetForegroundWindow,
        GetWindowRect,
        PostMessageW,
        //SWP_NOZORDER, // retains z-order on window interactions
        SWP_NOSIZE,
        SET_WINDOW_POS_FLAGS,
        SetWindowPos,
        WM_CLOSE,
    },
};


pub struct Processor {
    //windows: Windows,
    window_interaction: Option<WindowInteraction>,
    mouse: POINT,
}

impl Processor {
    pub fn new() -> Self {
        //let windows = Windows::new();
        let window_interaction = None;
        let mouse = mouse_pos();
        Self { /*windows,*/ window_interaction, mouse }
    }

    pub fn message(&mut self, msg: Message) -> ControlFlow {
        match msg {
            Message::MouseMoved { point } => self.on_mouse_move(point),
            Message::RunActions { id } => self.run_actions(id),
            _ => ControlFlow::Continue,
        }
    }

    fn run_actions(&mut self, id: ActionsID) -> ControlFlow {
        let actions = actions::get_unchecked(id);
        let mut control_flow = ControlFlow::Continue;
        for action in actions {
            match action {
                Action::EnterDragWindowMode => self.enter_window_drag_mode(),
                Action::ExitDragWindowMode => self.exit_window_interaction_mode(),
                Action::EnterResizeWindowMode => self.enter_window_resize_mode(),
                Action::ExitResizeWindowMode => self.exit_window_interaction_mode(),
                Action::CloseFocusedWindow => self.close_focused_window(),
                Action::Exit => control_flow = ControlFlow::Exit,
                _ => { }
            }
        }
        control_flow
    }

    fn close_focused_window(&self) {
        let hwnd = focused_window();
        let _ = unsafe { PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)) };
    }

    fn enter_window_drag_mode(&mut self) {
        if self.window_interaction.is_some() { // could maybe remove this depending on how repeat events are handled in the hook or in messages. do mouse events even retrigger if held?
            return;
        }
        const CATEGORY: WindowInteractionType = WindowInteractionType::Drag;
        let hwnd = focused_window();
        let rect = rect(hwnd);
        let interaction = WindowInteraction::new(hwnd, self.mouse, rect, CATEGORY);
        self.window_interaction = Some(interaction);
    }

    fn enter_window_resize_mode(&mut self) {
        let hwnd = focused_window();
        let rect = rect(hwnd);
        let edge = edge(rect, self.mouse);
        let category = WindowInteractionType::Resize(edge);
        let interaction = WindowInteraction::new(hwnd, self.mouse, rect, category);
        self.window_interaction = Some(interaction);
    }

    #[inline]
    fn exit_window_interaction_mode(&mut self) {
        self.window_interaction = None;
    }

    #[inline]
    fn on_mouse_move(&mut self, _point: POINT) -> ControlFlow {
        // the point parameter is too old by the time this fires or some similar problem, when using that point, certain windows lag behind.
        // polling the point here fixes that.
        // maybe passing the point is useless, but the callback still needs to exist.
        let point = mouse_pos();

        if let Some(interaction) = &mut self.window_interaction {
            let mut rect = interaction.start_rect;
            let mut uflags = SET_WINDOW_POS_FLAGS(0);

            match interaction.category {
                WindowInteractionType::Drag => {
                    let dx = point.x - interaction.start_mouse.x;
                    let dy = point.y - interaction.start_mouse.y;
                    rect.left += dx;
                    rect.top += dy;
                    uflags = SWP_NOSIZE;
                },
                WindowInteractionType::Resize(edge) => {
                    let dx = point.x - interaction.start_mouse.x;
                    let dy = point.y - interaction.start_mouse.y;
                    const MIN_WIDTH: i32 = 400;
                    const MIN_HEIGHT: i32 = 200;
                    match edge {
                        WindowEdge::TopLeft => {
                            rect.left += dx;
                            rect.top += dy;
                        },
                        WindowEdge::TopRight => {
                            rect.right += dx;
                            rect.top += dy;
                        },
                        WindowEdge::BottomLeft => {
                            rect.left += dx;
                            rect.bottom += dy;
                        },
                        WindowEdge::BottomRight => {
                            rect.right += dx;
                            rect.bottom += dy;
                        }
                    }
                    let width = rect.right - rect.left;
                    let height = rect.bottom - rect.top;
                    if width < MIN_WIDTH {
                        match edge {
                            WindowEdge::TopLeft | WindowEdge::BottomLeft => {
                                rect.left = rect.right - MIN_WIDTH;
                            }
                            _ => {
                                rect.right = rect.left + MIN_WIDTH;
                            }
                        }
                    }
                    if height < MIN_HEIGHT {
                        match edge {
                            WindowEdge::TopLeft | WindowEdge::TopRight => {
                                rect.top = rect.bottom - MIN_HEIGHT;
                            }
                            _ => {
                                rect.bottom = rect.top + MIN_HEIGHT;
                            }
                        }
                    }
                },
            }

            let _ = unsafe { SetWindowPos(
                interaction.hwnd,
                None,
                rect.left, rect.top,
                rect.right - rect.left, rect.bottom - rect.top,
                uflags) };
        }
        self.mouse.x = point.x;
        self.mouse.y = point.y;
        ControlFlow::Continue
    }
}


/// Returns the handler to the currently focused window
#[inline]
fn focused_window() -> HWND {
    unsafe { GetForegroundWindow() }
}

/// Returns the current mouse position.
#[inline]
fn mouse_pos() -> POINT {
    let mut point = POINT::default();
    let _ = unsafe { GetCursorPos(&mut point as *mut POINT) };
    point
}

/// Returns the bounds of a window.
#[inline]
fn rect(hwnd: HWND) -> RECT {
    let mut rect = RECT::default();
    let _ = unsafe { GetWindowRect(hwnd, &mut rect as *mut RECT) };
    rect
}

#[inline]
fn edge(rect: RECT, mouse: POINT) -> WindowEdge {
    let midx = (rect.right + rect.left) / 2;
    let midy = (rect.bottom + rect.top) / 2;
    match (mouse.y < midy, mouse.x < midx) {
        (true, true) => WindowEdge::TopLeft,
        (true, false) => WindowEdge::TopRight,
        (false, true) => WindowEdge::BottomLeft,
        (false, false) => WindowEdge::BottomRight,
    }
}

// let hwnd = WindowFromPoint(point);
// GetAncestor(hwnd, ..)

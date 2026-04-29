use crate::{
    ActionsID,
    ControlFlow,
    Message,
    actions,
    Action,
    WindowInteraction,
    WindowInteractionType,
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
                Action::EnterDragWindowMode => self.enter_drag_window_mode(),
                Action::ExitDragWindowMode => self.exit_drag_window_mode(),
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

    fn enter_drag_window_mode(&mut self) {
        if self.window_interaction.is_some() { // could maybe remove this depending on how repeat events are handled in the hook or in messages. do mouse events even retrigger if held?
            return;
        }
        const CATEGORY: WindowInteractionType = WindowInteractionType::Drag;
        let hwnd = focused_window();
        let rect = rect(hwnd);
        let interaction = WindowInteraction::new(hwnd, self.mouse, rect, CATEGORY);
        self.window_interaction = Some(interaction);
        println!("drag mode entered");
    }

    fn exit_drag_window_mode(&mut self) {
        self.window_interaction = None;
        println!("drag mode exited");
    }

    #[inline]
    fn on_mouse_move(&mut self, _point: POINT) -> ControlFlow {
        // the parameter point is too old by the time this fires or some similar problem, when using that point, certain windows lag behind.
        // polling the point here fixes that.
        // maybe passing the point is useless, but the callback still needs to exist.
        let point = mouse_pos();

        if let Some(interaction) = &mut self.window_interaction {
            match interaction.category {
                WindowInteractionType::Drag => {
                    let x = point.x - interaction.grab_offset_x;
                    let y = point.y - interaction.grab_offset_y;
                    let _ = unsafe { SetWindowPos(
                        interaction.hwnd,
                        None,
                        x, y, 0, 0,
                        SWP_NOSIZE) };
                },
                _ => { }
            }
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



// let hwnd = WindowFromPoint(point);
// GetAncestor(hwnd, ..)

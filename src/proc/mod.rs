use crate::{
    ActionsID,
    ControlFlow,
    Message,
    actions,
    Action,
};
use windows::Win32::{
    Foundation::{
        WPARAM,
        LPARAM,
    },
    UI::WindowsAndMessaging::{
        GetForegroundWindow,
        PostMessageW,
        WM_CLOSE,
    },
};


pub struct Processor {

}

impl Processor {
    pub fn new() -> Self {
        Self { }
    }

    pub fn message(&mut self, msg: Message) -> ControlFlow {
        match msg {
            Message::RunActions { id } => self.run_actions(id),
            _ => ControlFlow::Continue,
        }
    }

    fn run_actions(&mut self, id: ActionsID) -> ControlFlow {
        let actions = actions::get_unchecked(id);
        let mut control_flow = ControlFlow::Continue;
        for action in actions {
            match action {
                Action::CloseFocusedWindow => self.close_focused_window(),
                Action::Exit => control_flow = ControlFlow::Exit,
                _ => { }
            }
        }
        control_flow
    }

    fn close_focused_window(&self) {
        unsafe {
            let hwnd = GetForegroundWindow();
            let _ = PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0));
        }
    }
}

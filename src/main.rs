mod keybindings;
mod hooks;
mod messaging;
mod actions;
mod proc;
mod windows;

use crate::{
    keybindings::{
        Key,
        ModMask,
    },
    messaging::{
        Message,
    },
    actions::{
        ActionsID,
        Action,
    },
    proc::{
        Processor,
    },
    windows::{
        WindowInteraction,
        WindowInteractionType,
        WindowEdge,
    },
};


/// Defines the control flow of the message receiving loop.
pub enum ControlFlow {
    Continue,
    Exit,
}


fn main() {
    let mut proc = Processor::new();
    let rx = messaging::receiver();
    hooks::launch();

    loop {
        match rx.recv() {
            Ok(msg) => match proc.message(msg) {
                ControlFlow::Continue => { },
                ControlFlow::Exit => {
                    println!("Exit signal received...");
                    break;
                },
            },
            Err(_err) => break,
        }
    }

    hooks::destroy();
}

mod message;

pub use self::{
    message::Message,
};
use std::{
    sync::OnceLock,
};
use crossbeam_channel::{
    Sender,
    Receiver,
    unbounded,
};


/// Stores the ```Sender<Message>``` that is used to send messages from the hook thread to the main thread.
static TX: OnceLock<Sender<Message>> = OnceLock::new();


/// Initializes the sender an receiver, returning the receiver.
pub fn receiver() -> Receiver<Message> {
    let (tx, rx) = unbounded();
    TX.get_or_init(|| tx);
    rx
}


/// Sends a message ```msg``` from the hook thread to the main thread.
/// ```TX``` must be initialized before calling this, meaning ```receiver``` must have been called.
#[inline]
pub fn send(msg: Message) {
    let _ = TX.get()
        .unwrap()
        .try_send(msg);
}

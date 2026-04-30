use std::{
    cell::UnsafeCell,
    path::PathBuf,
};


/// A mapping of ```ActionsID``` values to ```Action``` instances.
/// This variable is only accessed in the main thread.
static ACTIONS_MAP: GlobalActionsMap = GlobalActionsMap(UnsafeCell::new(ActionsMap::empty()));


/// A wrapper for ```ActionsMap``` allowing it to be used in a cell within a static.
#[repr(transparent)]
struct GlobalActionsMap(UnsafeCell<ActionsMap>);

unsafe impl Sync for GlobalActionsMap { }


/// Inserts a new ```Action``` to ```ACTIONS_MAP``` and returns its corresponding ```ActionID```.
#[inline]
pub fn insert(actions: Vec<Action>) -> ActionsID {
    let ptr = ACTIONS_MAP.0.get();
    unsafe { (*ptr).insert(actions) }
}

#[inline]
pub fn get_unchecked(id: ActionsID) -> &'static [Action] {
    let ptr = ACTIONS_MAP.0.get();
    unsafe { (*ptr).get_unchecked(id) }
}


#[derive(Clone, Copy)]
pub struct ActionsID {
    // 65536 maximum keybindings
    idx: u16,
    // 256 maximum actions per keybinding
    len: u8,
}

impl ActionsID {
    fn new(idx: u16, len: u8) -> Self {
        Self { idx, len }
    }
}

pub enum Action {
    None,
    EnterDragWindowMode,
    ExitDragWindowMode,
    EnterResizeWindowMode,
    ExitResizeWindowMode,
    CloseFocusedWindow,
    RunScript(PathBuf),
    SwitchSubMap(u8),
    Exit,
}


pub struct ActionsMap {
    actions: Vec<Action>,
}

impl ActionsMap {
    pub const fn empty() -> Self {
        let actions = Vec::new();
        Self { actions }
    }

    pub fn clear(&mut self) {
        self.actions = Vec::new();
    }

    #[inline]
    pub fn insert(&mut self, actions: Vec<Action>) -> ActionsID {
        let idx = self.actions.len() as u16;
        let len = actions.len() as u8;
        self.actions.extend(actions);
        ActionsID::new(idx, len)
    }

    #[inline]
    pub fn get_unchecked(&self, id: ActionsID) -> &[Action] {
        let idx0 = id.idx as usize;
        let idx1 = idx0 + id.len as usize;
        &self.actions[idx0..idx1]
    }
}

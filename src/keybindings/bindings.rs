use crate::{
    ActionsID,
    Key,
    ModMask,
    actions,
    Action,
};
use std::{
    sync::{
        LazyLock,
        Arc,
        atomic::{
            AtomicU8,
            Ordering,
        },
    },
    array,
};
use arc_swap::ArcSwap;


/// Defines global information about every keybind for each submap.
/// This is frequently accessed on the keyboard hook thread and updated from the main thread on a configuration reload.
static KEYBINDINGS: LazyLock<ArcSwap<Keybindings>> = LazyLock::new(||
    ArcSwap::new(Arc::new(Keybindings::load())) );

/// The index of the currently active submap.
/// Using an ```AtomicU8``` allows for a maximum of 256 submaps.
static ACTIVE_SUBMAP: AtomicU8 = AtomicU8::new(0);


/// Optionally returns a ```Keybinding``` given a key and modmask.
#[inline]
pub fn get(key: Key, modmask: ModMask) -> Option<Keybinding> {
    let keybindings = KEYBINDINGS.load();
    let submap = keybindings.get_current_submap();
    submap.get(key, modmask)
}


/// Stores each submap of keybindings.
pub struct Keybindings {
    submaps: Vec<SubMap>,
}

impl Keybindings {
    pub fn load() -> Self {
        test_keybindings_struct()
    }

    /// Returns a reference to the active submap.
    /// This assumes that ```ACTIVE_SUBMAP``` is a valid index at the time this function is called.
    /// If ```ACTIVE_SUBMAP``` is not a valid index, then a reference to the last submap element is returned.
    #[inline]
    pub fn get_current_submap(&self) -> &SubMap {
        let idx = active_submap_idx();
        let idx = idx.min(self.submaps.len() as u8 - 1); // submaps.len() cannot be 0.
        unsafe { self.submaps.get_unchecked(idx as usize) }
    }
}


/// Describes information about a keybind.
/// The trigger key is not contained in this struct as it is used match this struct in its ```SubMap``` storage.
#[derive(Clone, Copy)]
pub struct Keybinding {
    modmask: ModMask,
    pub actions_id_p: ActionsID,
    pub actions_id_r: ActionsID,
    pub inhibit_p: bool,
    pub inhibit_r: bool,
}


/// Defines a set of keybindings.
pub struct SubMap {
    bindings: [Vec<Keybinding>; 256],
}

impl SubMap {
    fn empty() -> Self {
        let bindings = array::from_fn(|_| Vec::new());
        Self { bindings }
    }

    /// Optionally returns a ```Keybinding``` instance for some key and modmask.
    #[inline]
    pub fn get(&self, key: Key, modmask: ModMask) -> Option<Keybinding> {
        let bindings = &self.bindings[key.as_usize()];
        bindings
            .iter()
            .find(|b| b.modmask == modmask)
            .copied()
    }
}


/// Returns the id (index) of the active submap.
#[inline]
fn active_submap_idx() -> u8 {
    ACTIVE_SUBMAP.load(Ordering::Relaxed)
}




fn test_keybindings_struct() -> Keybindings {
    let mut submap = SubMap::empty();

    // SUPER = inhibitor
    submap.bindings[0x5B].push(Keybinding {
        modmask: ModMask::from_keys(&[]),
        actions_id_p: actions::insert(vec![Action::None]),
        actions_id_r: actions::insert(vec![Action::None, Action::ExitDragWindowMode]), // also stops window dragging when lifted
        inhibit_p: true,
        inhibit_r: true,
    });

    // SUPER + C = Close focused window
    submap.bindings[0x43].push(Keybinding {
        modmask: ModMask::from_keys(&[Key::new(0x5B)]),
        actions_id_p: actions::insert(vec![Action::CloseFocusedWindow]),
        actions_id_r: actions::insert(vec![Action::None]),
        inhibit_p: true,
        inhibit_r: true,
    });

    // SUPER + ESC = Exit
    submap.bindings[0x1B].push(Keybinding {
        modmask: ModMask::from_keys(&[Key::new(0x5B)]),
        actions_id_p: actions::insert(vec![Action::Exit]),
        actions_id_r: actions::insert(vec![Action::None]),
        inhibit_p: true,
        inhibit_r: true,
    });

    // SUPER + LMOUSE = drag window
    submap.bindings[0x01].push(Keybinding {
        modmask: ModMask::from_keys(&[Key::new(0x5B)]),
        actions_id_p: actions::insert(vec![Action::EnterDragWindowMode]),
        actions_id_r: actions::insert(vec![Action::ExitDragWindowMode]),
        inhibit_p: true,
        inhibit_r: true,
    });

    // SUPER + RMOUSE = resize window
    submap.bindings[0x02].push(Keybinding {
        modmask: ModMask::from_keys(&[Key::new(0x5B)]),
        actions_id_p: actions::insert(vec![Action::EnterResizeWindowMode]),
        actions_id_r: actions::insert(vec![Action::ExitResizeWindowMode]),
        inhibit_p: true,
        inhibit_r: true,
    });

    let submaps = vec![submap];
    Keybindings { submaps }
}

use crate::user_config::Scratchpad;
use penrose::extensions::hooks::{
    NamedScratchPad, ToggleNamedScratchPad, manage::FloatingCentered,
};
use penrose::x::{Atom, Prop, Query, XConn};
use penrose::x11rb::RustConn;
use penrose::{Result, Xid};

/// Windows with this text as either half of WM_CLASS. Penrose's `ClassName`
/// only looks at the class, but `xterm -name` sets the instance, and changing
/// xterm's class would lose the user's `XTerm*` resources.
struct ClassOrInstance(String);

impl<X: XConn> Query<X> for ClassOrInstance {
    fn run(&self, id: Xid, x: &X) -> Result<bool> {
        Ok(matches!(
            x.get_prop(id, Atom::WmClass.as_ref())?,
            Some(Prop::UTF8String(strs)) if strs.contains(&self.0)
        ))
    }
}

/// The terminal that `toggle_scratchpad` shows and hides, from `[scratchpad]`.
pub fn create_terminal_scratchpad(
    scratchpad: &Scratchpad,
) -> (NamedScratchPad<RustConn>, ToggleNamedScratchPad) {
    NamedScratchPad::new(
        "terminal",
        scratchpad.command.clone(),
        ClassOrInstance(scratchpad.class.clone()),
        FloatingCentered::new(0.8, 0.8),
        true,
    )
}

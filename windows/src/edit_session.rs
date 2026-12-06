//! Closure-backed `ITfEditSession`.

use std::cell::RefCell;

use windows::core::{implement, Result};
use windows::Win32::UI::TextServices::{ITfEditSession, ITfEditSession_Impl};

type SessionFn = Box<dyn FnOnce(u32) -> Result<()>>;

#[implement(ITfEditSession)]
pub struct EditSession {
    callback: RefCell<Option<SessionFn>>,
}

impl EditSession {
    pub fn create(callback: impl FnOnce(u32) -> Result<()> + 'static) -> ITfEditSession {
        EditSession {
            callback: RefCell::new(Some(Box::new(callback))),
        }
        .into()
    }
}

impl ITfEditSession_Impl for EditSession_Impl {
    fn DoEditSession(&self, ec: u32) -> Result<()> {
        let callback = self.callback.borrow_mut().take();
        match callback {
            Some(f) => f(ec),
            None => Ok(()),
        }
    }
}

//! Virtual desktops: which one a window is on.
//!
//! Windows keeps the desktops themselves behind interfaces it does not document, so nothing here
//! switches desktops or moves a window between them: the system's own view does that, through
//! Win+Tab or the button in Start. What is here is the one documented question worth asking, which
//! is whether a window is on the desktop the user is looking at.
use std::cell::RefCell;
use windows::core::*;
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL};
use windows::Win32::UI::Shell::IVirtualDesktopManager;

/// `{AA509086-5CA9-4C25-8F95-589D3C07B48A}`, which the interface does not carry with it.
const CLSID_VIRTUAL_DESKTOP_MANAGER: GUID = GUID::from_u128(0xAA509086_5CA9_4C25_8F95_589D3C07B48A);

thread_local! {
    /// Made once for each thread that asks; `None` inside when the system will not give one.
    static MANAGER: RefCell<Option<Option<IVirtualDesktopManager>>> = const { RefCell::new(None) };
}

fn ask<R>(f: impl FnOnce(&IVirtualDesktopManager) -> R) -> Option<R> {
    MANAGER.with(|m| {
        let mut slot = m.borrow_mut();
        let manager = slot.get_or_insert_with(|| unsafe { CoCreateInstance(&CLSID_VIRTUAL_DESKTOP_MANAGER, None, CLSCTX_ALL).ok() });
        manager.as_ref().map(f)
    })
}

/// Whether this window is on the desktop the user is looking at. A window that cannot be asked counts
/// as being here: nothing may vanish from the bar because an answer was missing.
pub fn here(h: isize) -> bool {
    ask(|m| unsafe { m.IsWindowOnCurrentVirtualDesktop(HWND(h as _)) }.map(|here| here.as_bool()).unwrap_or(true)).unwrap_or(true)
}

//! Not part of Bevy: added for Opnix Zone (see `README.md` in this folder).
//!
//! One window for several [`App`]s, one after the other. Bevy opens the window system once per
//! process and closes its window with the app. Here, an app that ends after [`follow_with`]
//! leaves its window and the event loop to the app that comes next, so the player never sees
//! a window close or open.

use crate::{accessibility::WinitActionRequestHandler, WinitUserEvent};
use accesskit_winit::Adapter;
use bevy_a11y::AccessibilityRequested;
use bevy_app::{App, AppExit};
use bevy_window::{CursorOptions, Window, WindowWrapper};
use core::cell::RefCell;
use std::sync::{Arc, Mutex};
use winit::event_loop::{EventLoopProxy, OwnedDisplayHandle};

type Next = Box<dyn FnOnce() + Send>;

static NEXT: Mutex<Option<Next>> = Mutex::new(None);

/// When the running app exits, `next` is called and the app it runs takes over the window.
/// `next` builds an [`App`] with `WinitPlugin` and calls `run` on it, as `main` would; that
/// `run` returns at once, and the app starts when `next` has returned.
pub fn follow_with(next: impl FnOnce() + Send + 'static) {
    *NEXT.lock().unwrap_or_else(|e| e.into_inner()) = Some(Box::new(next));
}

/// Whether the window is to be kept when the app exits.
pub(crate) fn expected() -> bool {
    NEXT.lock().unwrap_or_else(|e| e.into_inner()).is_some()
}

pub(crate) fn take_next() -> Option<Next> {
    NEXT.lock().unwrap_or_else(|e| e.into_inner()).take()
}

/// A window between two apps, and how the last one left it.
pub(crate) struct Kept {
    pub winit_window: WindowWrapper<winit::window::Window>,
    pub window: Window,
    pub cursor: CursorOptions,
    pub adapter: Option<Adapter>,
    pub handler: Option<Arc<Mutex<WinitActionRequestHandler>>>,
    pub accessibility_requested: Option<AccessibilityRequested>,
}

#[derive(Default)]
struct Relay {
    handles: Option<(EventLoopProxy<WinitUserEvent>, OwnedDisplayHandle)>,
    app: Option<App>,
    kept: Option<Kept>,
}

thread_local! {
    static RELAY: RefCell<Relay> = RefCell::default();
}

/// The event loop has started; there can be no second one.
pub(crate) fn started(proxy: EventLoopProxy<WinitUserEvent>, display: OwnedDisplayHandle) {
    RELAY.with_borrow_mut(|r| r.handles = Some((proxy, display)));
}

pub(crate) fn running() -> Option<(EventLoopProxy<WinitUserEvent>, OwnedDisplayHandle)> {
    RELAY.with_borrow(|r| r.handles.clone())
}

/// The runner of every app but the first: the running loop picks it up.
pub(crate) fn hand_over(app: App) -> AppExit {
    RELAY.with_borrow_mut(|r| r.app = Some(app));
    AppExit::Success
}

pub(crate) fn take_app() -> Option<App> {
    RELAY.with_borrow_mut(|r| r.app.take())
}

pub(crate) fn keep(kept: Kept) {
    RELAY.with_borrow_mut(|r| r.kept = Some(kept));
}

pub(crate) fn take_kept() -> Option<Kept> {
    RELAY.with_borrow_mut(|r| r.kept.take())
}

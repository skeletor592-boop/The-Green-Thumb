//! The icon that is built into a Windows program, on its window and in the taskbar as well.

use bevy::{ecs::system::NonSendMarker, prelude::*, window::PrimaryWindow, winit::WINIT_WINDOWS};
use winit::{
    dpi::PhysicalSize,
    platform::windows::{IconExtWindows, WindowExtWindows},
    window::Icon,
};

/// The number `winresource` gives the icon of a program.
const BUILT_IN: u16 = 1;
/// Points across, in the title and in the taskbar.
const SMALL: u32 = 32;
const LARGE: u32 = 64;

/// Once there is a window. A program without an icon goes on without.
pub fn put_on(window: Query<Entity, Added<PrimaryWindow>>, mut waiting: Local<Option<Entity>>, _main_thread: NonSendMarker) {
    if let Ok(window) = window.single() {
        *waiting = Some(window);
    }
    let Some(entity) = *waiting else { return };
    WINIT_WINDOWS.with_borrow(|windows| {
        let Some(window) = windows.get_window(entity) else { return };
        let icon = |across| Icon::from_resource(BUILT_IN, Some(PhysicalSize::new(across, across))).ok();
        if let Some(small) = icon(SMALL) {
            window.set_window_icon(Some(small));
            window.set_taskbar_icon(icon(LARGE));
        }
        *waiting = None;
    });
}

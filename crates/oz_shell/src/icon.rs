//! The icon that is built into a Windows program, on its window and in the taskbar as well.
//!
//! Windows asks the window for it, and a window that is busy (loading, making shaders) does not answer. So it is
//! in three places: on the window before that is seen (`vendor/bevy_winit`), on the window's class, which can be
//! read without an answer, and on the window once more when it is there.

use bevy::{ecs::system::NonSendMarker, prelude::*, window::PrimaryWindow, winit::WINIT_WINDOWS};
use std::ffi::c_void;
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

#[link(name = "user32")]
unsafe extern "system" {
    fn LoadImageW(program: *mut c_void, name: *const u16, kind: u32, wide: i32, high: i32, how: u32) -> *mut c_void;
    fn SetClassLongPtrW(window: *mut c_void, what: i32, to: isize) -> usize;
}
#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetModuleHandleW(name: *const u16) -> *mut c_void;
}
#[link(name = "shell32")]
unsafe extern "system" {
    fn SetCurrentProcessExplicitAppUserModelID(name: *const u16) -> i32;
}

/// Gives the program a name of its own in the taskbar, before it has a window. Without one Windows goes by where
/// the file is, and shows what it remembers of any earlier file there, also one that had no icon.
pub fn named(title: &str) {
    let plain: String = title.chars().filter(char::is_ascii_alphanumeric).collect();
    let wide: Vec<u16> = format!("OpnixZone.{plain}").encode_utf16().chain([0]).collect();
    // SAFETY: the text ends with a zero and outlives the call. If it fails all is as it was.
    unsafe { SetCurrentProcessExplicitAppUserModelID(wide.as_ptr()) };
}

/// For every window of the same kind as this one.
fn put_on_class(window: *mut c_void) {
    const AN_ICON: u32 = 1;
    /// Windows keeps it for as long as the program runs.
    const SHARED: u32 = 0x8000;
    const CLASS_LARGE: i32 = -14;
    const CLASS_SMALL: i32 = -34;
    for (place, across) in [(CLASS_LARGE, LARGE), (CLASS_SMALL, SMALL)] {
        // SAFETY: a number in place of a name is how Windows is asked for what is built in, the window is there
        // and belongs to this thread, and a shared icon is never taken away from under its class.
        unsafe {
            let icon = LoadImageW(GetModuleHandleW(std::ptr::null()), BUILT_IN as usize as *const u16, AN_ICON, across as i32, across as i32, SHARED);
            if !icon.is_null() {
                SetClassLongPtrW(window, place, icon as isize);
            }
        }
    }
}

/// Once there is a window. A program without an icon goes on without.
pub fn put_on(window: Query<Entity, Added<PrimaryWindow>>, mut waiting: Local<Option<Entity>>, _main_thread: NonSendMarker) {
    if let Ok(window) = window.single() {
        *waiting = Some(window);
    }
    let Some(entity) = *waiting else { return };
    WINIT_WINDOWS.with_borrow(|windows| {
        let Some(window) = windows.get_window(entity) else { return };
        // (On Windows the number of a window is its handle.)
        put_on_class(u64::from(window.id()) as usize as *mut c_void);
        let icon = |across| Icon::from_resource(BUILT_IN, Some(PhysicalSize::new(across, across))).ok();
        if let Some(small) = icon(SMALL) {
            window.set_window_icon(Some(small));
            window.set_taskbar_icon(icon(LARGE));
        } else {
            warn!("no icon is built into this program");
        }
        *waiting = None;
    });
}

use std::path::Path;
use std::process::Command;


use eframe::Frame;
#[cfg(target_os = "windows")]
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

pub fn reveal(path: &Path) {
    if cfg!(target_os = "windows") {
        let _ = Command::new("explorer")
            .arg(format!("/select,{}", path.display()))
            .spawn();
    } else if cfg!(target_os = "macos") {
        let _ = Command::new("open")
            .args(["-R", &path.display().to_string()])
            .spawn();
    } else {
        if let Some(parent) = path.parent() {
            let _ = Command::new("xdg-open")
                .arg(parent.display().to_string())
                .spawn();
        }
    }
}

#[cfg(target_os = "windows")]
fn hwnd(frame: &Frame) -> Option<isize> {
    let handle = frame.window_handle().ok()?;
    match handle.as_raw() {
        RawWindowHandle::Win32(handle) => Some(handle.hwnd.get() as isize),
        _ => None,
    }
}

#[cfg(not(target_os = "windows"))]
fn hwnd(_frame: &Frame) -> Option<isize> {
    None
}

#[cfg(target_os = "windows")]
mod native {
    use core::ffi::c_void;

    #[link(name = "kernel32")]
    extern "system" {
        fn LoadLibraryW(name: *const u16) -> *mut c_void;
        fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void;
    }

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    unsafe fn load(module: &str, name: &str) -> *mut c_void {
        let module_ptr = LoadLibraryW(wide(module).as_ptr());
        if module_ptr.is_null() {
            return core::ptr::null_mut();
        }
        let name = format!("{name}\0");
        GetProcAddress(module_ptr, name.as_ptr())
    }

    type DwmSetWindowAttributeFn =
        unsafe extern "system" fn(isize, u32, *const c_void, u32) -> i32;

    const DWMWA_USE_IMMERSIVE_DARK_MODE: u32 = 20;
    const DWMWA_WINDOW_CORNER_PREFERENCE: u32 = 33;
    const DWMWCP_ROUND: i32 = 2;

    pub fn apply_window_effects(hwnd: isize) {
        unsafe {
            let dwm = load("dwmapi.dll", "DwmSetWindowAttribute");
            if !dwm.is_null() {
                let set_attr: DwmSetWindowAttributeFn = std::mem::transmute(dwm);
                let dark: i32 = 1;
                set_attr(
                    hwnd,
                    DWMWA_USE_IMMERSIVE_DARK_MODE,
                    &dark as *const i32 as *const c_void,
                    std::mem::size_of::<i32>() as u32,
                );
                set_attr(
                    hwnd,
                    DWMWA_WINDOW_CORNER_PREFERENCE,
                    &DWMWCP_ROUND as *const i32 as *const c_void,
                    std::mem::size_of::<i32>() as u32,
                );
            }

        }
    }
}

#[cfg(target_os = "windows")]
pub fn apply_native_window_effects(frame: &Frame) {
    if let Some(hwnd) = hwnd(frame) {
        native::apply_window_effects(hwnd);
    }
}

#[cfg(not(target_os = "windows"))]
pub fn apply_native_window_effects(_frame: &Frame) {}

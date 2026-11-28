//! Windows görev çubuğunun yerini bulur ve aktif görev kartını onun
//! üstünde tutar. Diğer sistemlerde hiçbir şey yapmaz.

/// Görev çubuğunun dikdörtgeni ve bildirim alanının (saat, tepsi simgeleri)
/// sol kenarı. Hepsi fiziksel piksel.
#[derive(Debug, Clone, Copy)]
pub struct Bar {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
    pub tray_left: i32,
}

#[cfg(windows)]
mod win {
    #[repr(C)]
    #[derive(Default)]
    pub struct Rect {
        pub l: i32,
        pub t: i32,
        pub r: i32,
        pub b: i32,
    }

    #[link(name = "user32")]
    unsafe extern "system" {
        pub fn FindWindowW(class: *const u16, name: *const u16) -> isize;
        pub fn FindWindowExW(parent: isize, after: isize, class: *const u16, name: *const u16) -> isize;
        pub fn GetWindowRect(hwnd: isize, rect: *mut Rect) -> i32;
        pub fn SetWindowPos(hwnd: isize, after: isize, x: i32, y: i32, w: i32, h: i32, flags: u32) -> i32;
    }

    pub fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(Some(0)).collect()
    }
}

#[cfg(windows)]
pub fn find() -> Option<Bar> {
    use win::*;
    unsafe {
        let bar = FindWindowW(wide("Shell_TrayWnd").as_ptr(), std::ptr::null());
        if bar == 0 {
            return None;
        }
        let mut r = Rect::default();
        if GetWindowRect(bar, &mut r) == 0 {
            return None;
        }
        let tray = FindWindowExW(bar, 0, wide("TrayNotifyWnd").as_ptr(), std::ptr::null());
        let mut t = Rect::default();
        let tray_left = if tray != 0 && GetWindowRect(tray, &mut t) != 0 { t.l } else { r.r };
        Some(Bar { left: r.l, top: r.t, right: r.r, bottom: r.b, tray_left })
    }
}

#[cfg(not(windows))]
pub fn find() -> Option<Bar> {
    None
}

/// Görev çubuğuna tıklanınca çubuk kartın üstüne çıkıyor; kartı yeniden
/// en üste alır (odak çalmadan).
#[cfg(windows)]
pub fn raise(w: &tauri::WebviewWindow) {
    const HWND_TOPMOST: isize = -1;
    const SWP_NOSIZE: u32 = 0x0001;
    const SWP_NOMOVE: u32 = 0x0002;
    const SWP_NOACTIVATE: u32 = 0x0010;
    if let Ok(h) = w.hwnd() {
        unsafe {
            win::SetWindowPos(h.0 as isize, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOSIZE | SWP_NOMOVE | SWP_NOACTIVATE);
        }
    }
}

#[cfg(not(windows))]
pub fn raise(_w: &tauri::WebviewWindow) {}

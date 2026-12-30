// SPDX-License-Identifier: GPL-2.0-only
//! The Oblikovati brand mark as the window's taskbar, Alt-Tab and title-bar icon.
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, WPARAM},
    UI::{HiDpi::GetSystemMetricsForDpi, WindowsAndMessaging::*},
};

/// Rendered by `tools/icons/render_app_icon.py` from the brand mark.
const ICONS: [(i32, &[u8]); 7] = [
    (16, include_bytes!("../../assets/oblikovati-icon-16.png")),
    (24, include_bytes!("../../assets/oblikovati-icon-24.png")),
    (32, include_bytes!("../../assets/oblikovati-icon-32.png")),
    (48, include_bytes!("../../assets/oblikovati-icon-48.png")),
    (64, include_bytes!("../../assets/oblikovati-icon-64.png")),
    (128, include_bytes!("../../assets/oblikovati-icon-128.png")),
    (256, include_bytes!("../../assets/oblikovati-icon-256.png")),
];

/// The smallest embedded size that is not below the request, or the largest one.
fn choose(requested: i32) -> (i32, &'static [u8]) {
    ICONS
        .iter()
        .find(|(size, _)| *size >= requested)
        .or(ICONS.last())
        .map(|(size, bytes)| (*size, *bytes))
        .expect("icon sizes are embedded")
}

/// Give the window its large (taskbar, Alt-Tab) and small (title bar) icons for this DPI.
/// The icon handles stay valid for the life of the process, as the window class uses them.
pub(super) fn apply(hwnd: HWND, dpi: u32) {
    for (kind, metric) in [(ICON_BIG, SM_CXICON), (ICON_SMALL, SM_CXSMICON)] {
        // SAFETY: both parameters are numbers, and the call only reads a value of the system.
        let (size, bytes) = choose(unsafe { GetSystemMetricsForDpi(metric, dpi) });
        if let Some(icon) = create_icon(size, bytes) {
            // SAFETY: `hwnd` is the live window created by the caller.
            unsafe { SendMessageW(hwnd, WM_SETICON, kind as WPARAM, icon as LPARAM) };
        }
    }
}

fn create_icon(size: i32, bytes: &[u8]) -> Option<HICON> {
    let length = u32::try_from(bytes.len()).ok()?;
    // SAFETY: `bytes` is a static PNG stream; the call copies it into a new icon.
    let icon = unsafe {
        CreateIconFromResourceEx(
            bytes.as_ptr(),
            length,
            1,
            0x0003_0000,
            size,
            size,
            LR_DEFAULTCOLOR,
        )
    };
    (!icon.is_null()).then_some(icon)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_embedded_icon_is_a_png_of_its_declared_size() {
        for (size, bytes) in ICONS {
            assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n", "{size}px is not a PNG");
            let width = u32::from_be_bytes(bytes[16..20].try_into().unwrap());
            let height = u32::from_be_bytes(bytes[20..24].try_into().unwrap());
            assert_eq!([width, height], [size as u32; 2]);
        }
    }
    #[test]
    fn the_closest_size_not_below_the_request_is_chosen() {
        assert_eq!(choose(16).0, 16);
        assert_eq!(choose(20).0, 24);
        assert_eq!(choose(32).0, 32);
        assert_eq!(choose(40).0, 48);
        assert_eq!(choose(512).0, 256);
    }
}

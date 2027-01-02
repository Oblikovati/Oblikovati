// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use windows_sys::Win32::Graphics::Gdi::*;

pub(super) struct WindowFrame {
    info: BITMAPINFO,
    bgra: Vec<u8>,
}

impl WindowFrame {
    pub(super) fn from_rgba(extent: [u32; 2], rgba: &[u8]) -> Result<Self, String> {
        let [width, height] = valid_extent(extent)?;
        let expected = (width as usize)
            .checked_mul(height as usize)
            .and_then(|area| area.checked_mul(4));
        if expected != Some(rgba.len()) {
            return Err(format!(
                "viewport frame {} bytes: expected RGBA for {extent:?}",
                rgba.len()
            ));
        }
        Ok(Self {
            info: top_down_bitmap_info(width, height),
            bgra: rgba_to_bgra(rgba),
        })
    }
}

fn rgba_to_bgra(rgba: &[u8]) -> Vec<u8> {
    let mut bgra = rgba.to_vec();
    bgra.as_chunks_mut::<4>()
        .0
        .iter_mut()
        .for_each(|p| p.swap(0, 2));
    bgra
}

fn top_down_bitmap_info(width: i32, height: i32) -> BITMAPINFO {
    let mut info = BITMAPINFO::default();
    info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
    info.bmiHeader.biWidth = width;
    info.bmiHeader.biHeight = -height;
    info.bmiHeader.biPlanes = 1;
    info.bmiHeader.biBitCount = 32;
    info
}

pub(super) fn paint(hwnd: HWND, frame: Option<&WindowFrame>) {
    let mut paint = PAINTSTRUCT::default();
    // BeginPaint validates the update region. The DIB buffer lives through EndPaint.
    // SAFETY: `hwnd` is the window that gets `WM_PAINT`, and `paint` is live and writable. The DIB
    // buffer lives through `EndPaint`, which releases `dc`.
    unsafe {
        let dc = BeginPaint(hwnd, &mut paint);
        match frame {
            Some(frame) => paint_dib_frame(dc, client_size(hwnd), frame),
            None => {
                FillRect(dc, &paint.rcPaint, GetStockObject(BLACK_BRUSH));
            }
        }
        EndPaint(hwnd, &paint);
    }
}

/// # Safety
/// `hwnd` must be a live window.
unsafe fn client_size(hwnd: HWND) -> [i32; 2] {
    let mut client = RECT::default();
    // SAFETY: the caller gives a live window, and `client` is a live, writable `RECT`.
    unsafe { GetClientRect(hwnd, &mut client) };
    [client.right, client.bottom]
}

/// # Safety
/// `dc` must be a device context that stays valid during the call.
unsafe fn paint_dib_frame(dc: HDC, [w, h]: [i32; 2], f: &WindowFrame) {
    // SAFETY: the caller gives a valid `dc`, and `from_rgba` made the live pixels for the header.
    unsafe {
        StretchDIBits(
            dc,
            0,
            0,
            w,
            h,
            0,
            0,
            f.info.bmiHeader.biWidth,
            -f.info.bmiHeader.biHeight,
            f.bgra.as_ptr().cast(),
            &f.info,
            DIB_RGB_COLORS,
            SRCCOPY,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dib_preserves_top_down_rows_and_converts_rgba_to_bgra() {
        let frame = WindowFrame::from_rgba([1, 2], &[12, 34, 56, 255, 10, 20, 30, 255]).unwrap();
        assert_eq!(frame.info.bmiHeader.biHeight, -2);
        assert_eq!(frame.bgra, [56, 34, 12, 255, 30, 20, 10, 255]);
        assert!(WindowFrame::from_rgba([1, 2], &[0; 4]).is_err());
    }
}

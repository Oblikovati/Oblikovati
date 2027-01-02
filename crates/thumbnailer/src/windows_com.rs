// SPDX-License-Identifier: GPL-2.0-only
//! Audited Windows Explorer COM shell extension (`IInitializeWithStream` + `IThumbnailProvider`, #4288).
#![cfg(windows)]
#![allow(unsafe_code)]

use crate::render::{PixelFormat, scale_picture};
use oblikovati_storage::{SavedPicture, extract_preview_picture_reader};
use std::{
    ffi::c_void,
    io::{self, BufReader, Read},
    panic::{AssertUnwindSafe, catch_unwind},
    sync::{
        Mutex, MutexGuard,
        atomic::{AtomicUsize, Ordering},
    },
};
use windows::{
    Win32::{
        Foundation::{
            CLASS_E_CLASSNOTAVAILABLE, E_FAIL, E_INVALIDARG, E_NOINTERFACE, S_FALSE, S_OK,
        },
        Graphics::Gdi::{
            BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateDIBSection, DIB_RGB_COLORS, HBITMAP,
        },
        System::Com::{IClassFactory, IClassFactory_Impl, IStream, STREAM_SEEK_SET},
        UI::Shell::{
            IThumbnailProvider, IThumbnailProvider_Impl,
            PropertiesSystem::{IInitializeWithStream, IInitializeWithStream_Impl},
            WTS_ALPHATYPE, WTSAT_ARGB, WTSAT_UNKNOWN,
        },
    },
    core::{BOOL, GUID, HRESULT, IUnknown, Interface, Ref, implement},
};

/// Stable CLSID for `oblikovati_thumbnail_provider.dll` (`{B7E2D4C1-4A9F-4C6B-9E12-8F3A2C5D6E01}`).
pub const THUMBNAIL_PROVIDER_CLSID: GUID = GUID::from_u128(0xb7e2d4c1_4a9f_4c6b_9e12_8f3a2c5d6e01);

/// Standard Shell thumbnail extraction failure HRESULT (`WTS_E_FAILEDEXTRACTION`).
pub const WTS_E_FAILEDEXTRACTION: HRESULT = HRESULT(0x8004_B200_u32 as i32);

const MAX_STREAM_READ: usize = 16 * 1024 * 1024;
static LIVE_OBJECTS: AtomicUsize = AtomicUsize::new(0);

fn guard_com_result<F>(f: F) -> windows_core::Result<()>
where
    F: FnOnce() -> windows_core::Result<()>,
{
    catch_unwind(AssertUnwindSafe(f)).unwrap_or_else(|_| Err(E_FAIL.into()))
}

/// Reads a stream of the caller. It stays on the thread that supplied the stream.
struct ComStreamReader<'a> {
    stream: &'a IStream,
    total_read: usize,
}

impl Read for ComStreamReader<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.total_read >= MAX_STREAM_READ || buf.is_empty() {
            return Ok(0);
        }
        let max_chunk = buf
            .len()
            .min(MAX_STREAM_READ - self.total_read)
            .min(u32::MAX as usize);
        let n = read_stream_chunk(self.stream, &mut buf[..max_chunk])?;
        self.total_read += n;
        Ok(n)
    }
}

fn read_stream_chunk(stream: &IStream, buf: &mut [u8]) -> io::Result<usize> {
    let mut bytes_read = 0u32;
    // SAFETY: `buf` is writable for its full length, and `bytes_read` lives through the call.
    let hr = unsafe {
        stream.Read(
            buf.as_mut_ptr() as *mut c_void,
            buf.len() as u32,
            Some(&mut bytes_read),
        )
    };
    if hr.is_err() {
        return Err(io::Error::other(format!("IStream::Read failed: {hr:?}")));
    }
    Ok(bytes_read as usize)
}

/// What `Initialize` found in the document.
enum DocumentPreview {
    Unread,
    Absent,
    Picture(SavedPicture),
}

/// The provider keeps the picture and not the stream: a stream is valid only in the apartment that
/// supplied it, but each thread can use the picture.
#[implement(IInitializeWithStream, IThumbnailProvider)]
struct OblikovatiThumbnailProvider {
    preview: Mutex<DocumentPreview>,
}

const _: () = {
    const fn for_each_thread<T: Send + Sync>() {}
    for_each_thread::<OblikovatiThumbnailProvider>();
};

impl OblikovatiThumbnailProvider {
    fn new() -> Self {
        LIVE_OBJECTS.fetch_add(1, Ordering::SeqCst);
        Self {
            preview: Mutex::new(DocumentPreview::Unread),
        }
    }

    fn init_stream(&self, pstream: Ref<'_, IStream>) -> windows_core::Result<()> {
        let Some(stream) = pstream.as_ref() else {
            return Err(E_INVALIDARG.into());
        };
        let found = read_preview(stream)?;
        *self.lock_preview()? = found.map_or(DocumentPreview::Absent, DocumentPreview::Picture);
        Ok(())
    }

    fn lock_preview(&self) -> windows_core::Result<MutexGuard<'_, DocumentPreview>> {
        let preview = self.preview.lock();
        preview.map_err(|_| windows_core::Error::from(E_FAIL))
    }

    fn render_thumbnail(
        &self,
        cx: u32,
        phbmp: *mut HBITMAP,
        pdwalpha: *mut WTS_ALPHATYPE,
    ) -> windows_core::Result<()> {
        zero_thumbnail_outputs(phbmp, pdwalpha);
        if phbmp.is_null() || pdwalpha.is_null() {
            return Err(E_INVALIDARG.into());
        }
        let hbmp = self.render_preview_dib(cx)?;
        // SAFETY: both outputs are not null (checked above); the COM caller makes them writable.
        unsafe {
            *phbmp = hbmp;
            *pdwalpha = WTSAT_ARGB;
        }
        Ok(())
    }

    fn render_preview_dib(&self, cx: u32) -> windows_core::Result<HBITMAP> {
        let preview = self.lock_preview()?;
        let picture = match &*preview {
            DocumentPreview::Picture(picture) => picture,
            DocumentPreview::Absent => return Err(WTS_E_FAILEDEXTRACTION.into()),
            DocumentPreview::Unread => return Err(E_FAIL.into()),
        };
        let thumb = scale_picture(picture, cx.clamp(1, 2048), PixelFormat::TopDownBgra8)
            .map_err(|_| windows_core::Error::from(E_FAIL))?;
        create_top_down_dib(thumb.width, thumb.height, &thumb.pixels)
    }
}

/// Read the stream from its start until the preview picture.
fn read_preview(stream: &IStream) -> windows_core::Result<Option<SavedPicture>> {
    let failed = || windows_core::Error::from(E_FAIL);
    // SAFETY: `stream` is a live COM interface, and the new position is not requested.
    unsafe { stream.Seek(0, STREAM_SEEK_SET, None) }.map_err(|_| failed())?;
    let reader = BufReader::new(ComStreamReader {
        stream,
        total_read: 0,
    });
    extract_preview_picture_reader(reader).map_err(|_| failed())
}

fn zero_thumbnail_outputs(phbmp: *mut HBITMAP, pdwalpha: *mut WTS_ALPHATYPE) {
    if !phbmp.is_null() {
        // SAFETY: the pointer is not null; the COM caller makes it writable.
        unsafe { *phbmp = HBITMAP::default() };
    }
    if !pdwalpha.is_null() {
        // SAFETY: the pointer is not null; the COM caller makes it writable.
        unsafe { *pdwalpha = WTSAT_UNKNOWN };
    }
}

impl Drop for OblikovatiThumbnailProvider {
    fn drop(&mut self) {
        LIVE_OBJECTS.fetch_sub(1, Ordering::SeqCst);
    }
}

impl IInitializeWithStream_Impl for OblikovatiThumbnailProvider_Impl {
    fn Initialize(&self, pstream: Ref<'_, IStream>, _grfmode: u32) -> windows_core::Result<()> {
        guard_com_result(|| self.init_stream(pstream))
    }
}

impl IThumbnailProvider_Impl for OblikovatiThumbnailProvider_Impl {
    fn GetThumbnail(
        &self,
        cx: u32,
        phbmp: *mut HBITMAP,
        pdwalpha: *mut WTS_ALPHATYPE,
    ) -> windows_core::Result<()> {
        guard_com_result(|| self.render_thumbnail(cx, phbmp, pdwalpha))
    }
}

fn top_down_bitmap_info(width: u32, height: u32) -> BITMAPINFO {
    BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width as i32,
            biHeight: -(height as i32),
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    }
}

fn create_top_down_dib(width: u32, height: u32, bgra: &[u8]) -> windows_core::Result<HBITMAP> {
    let bmi = top_down_bitmap_info(width, height);
    let mut bits: *mut c_void = std::ptr::null_mut();
    // SAFETY: `bmi` and `bits` live through the call, and no file section is given.
    let hbmp = unsafe { CreateDIBSection(None, &bmi, DIB_RGB_COLORS, &mut bits, None, 0)? };
    if bits.is_null() {
        return Err(E_FAIL.into());
    }
    // SAFETY: `bits` is not null and has `width * height * 4` bytes, the length of the scaled
    // 32-bit picture in `bgra`; the new section does not overlap it.
    unsafe {
        std::ptr::copy_nonoverlapping(bgra.as_ptr(), bits as *mut u8, bgra.len());
    }
    Ok(hbmp)
}

#[implement(IClassFactory)]
struct ThumbnailClassFactory(());

impl ThumbnailClassFactory {
    fn new() -> Self {
        LIVE_OBJECTS.fetch_add(1, Ordering::SeqCst);
        Self(())
    }
}

impl Drop for ThumbnailClassFactory {
    fn drop(&mut self) {
        LIVE_OBJECTS.fetch_sub(1, Ordering::SeqCst);
    }
}

impl IClassFactory_Impl for ThumbnailClassFactory_Impl {
    fn CreateInstance(
        &self,
        punkouter: Ref<'_, IUnknown>,
        riid: *const GUID,
        ppvobject: *mut *mut c_void,
    ) -> windows_core::Result<()> {
        guard_com_result(|| {
            if !ppvobject.is_null() {
                // SAFETY: the pointer is not null; the COM caller makes it writable.
                unsafe { *ppvobject = std::ptr::null_mut() };
            }
            if punkouter.is_some() || riid.is_null() || ppvobject.is_null() {
                return Err(E_INVALIDARG.into());
            }
            let instance: IUnknown = OblikovatiThumbnailProvider::new().into();
            // SAFETY: both pointers are not null (checked above) and obey the COM contract.
            unsafe { instance.query(riid, ppvobject).ok() }
        })
    }

    fn LockServer(&self, flock: BOOL) -> windows_core::Result<()> {
        guard_com_result(|| {
            update_server_lock(flock.as_bool());
            Ok(())
        })
    }
}

fn update_server_lock(lock: bool) {
    if lock {
        LIVE_OBJECTS.fetch_add(1, Ordering::SeqCst);
        return;
    }
    let _ = LIVE_OBJECTS.try_update(Ordering::SeqCst, Ordering::SeqCst, |n| n.checked_sub(1));
}

/// Standard COM DLL class object entrypoint.
///
/// # Safety
/// Pointers must follow the Windows COM `DllGetClassObject` contract.
#[unsafe(no_mangle)]
pub unsafe extern "system" fn DllGetClassObject(
    rclsid: *const GUID,
    riid: *const GUID,
    ppv: *mut *mut c_void,
) -> HRESULT {
    // SAFETY: the caller obligations of `DllGetClassObject` pass on unchanged.
    catch_unwind(AssertUnwindSafe(|| unsafe {
        get_class_object_inner(rclsid, riid, ppv)
    }))
    .unwrap_or(E_FAIL)
}

unsafe fn get_class_object_inner(
    rclsid: *const GUID,
    riid: *const GUID,
    ppv: *mut *mut c_void,
) -> HRESULT {
    if !ppv.is_null() {
        // SAFETY: the pointer is not null; the COM caller makes it writable.
        unsafe { *ppv = std::ptr::null_mut() };
    }
    if rclsid.is_null() || riid.is_null() || ppv.is_null() {
        return E_INVALIDARG;
    }
    // SAFETY: `rclsid` is not null (checked above) and points to a readable GUID.
    if unsafe { *rclsid } != THUMBNAIL_PROVIDER_CLSID {
        return CLASS_E_CLASSNOTAVAILABLE;
    }
    // SAFETY: both pointers are not null (checked above) and obey the COM contract.
    unsafe { query_class_factory(riid, ppv) }
}

unsafe fn query_class_factory(riid: *const GUID, ppv: *mut *mut c_void) -> HRESULT {
    let factory: IUnknown = ThumbnailClassFactory::new().into();
    // SAFETY: the caller gives pointers that are not null and obey the COM contract.
    let hr = unsafe { factory.query(riid, ppv) };
    if hr.is_ok() { S_OK } else { E_NOINTERFACE }
}

/// Standard COM DLL unloadability query.
#[unsafe(no_mangle)]
pub extern "system" fn DllCanUnloadNow() -> HRESULT {
    if LIVE_OBJECTS.load(Ordering::SeqCst) == 0 {
        S_OK
    } else {
        S_FALSE
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use windows::Win32::{
        Graphics::Gdi::DeleteObject, System::Com::IAgileObject, UI::Shell::SHCreateMemStream,
    };

    fn create_factory() -> IClassFactory {
        let mut raw: *mut c_void = std::ptr::null_mut();
        let hr =
            unsafe { DllGetClassObject(&THUMBNAIL_PROVIDER_CLSID, &IClassFactory::IID, &mut raw) };
        assert_eq!(hr, S_OK);
        assert!(!raw.is_null());
        unsafe { IClassFactory::from_raw(raw) }
    }

    fn create_provider(factory: &IClassFactory) -> (IInitializeWithStream, IThumbnailProvider) {
        let init: IInitializeWithStream = unsafe { factory.CreateInstance(None) }.unwrap();
        let provider: IThumbnailProvider = init.cast().unwrap();
        (init, provider)
    }

    fn mem_stream(bytes: &[u8]) -> IStream {
        unsafe { SHCreateMemStream(Some(bytes)) }.expect("SHCreateMemStream")
    }

    #[test]
    fn com_thumbnail_lifecycle_renders_preview_and_tracks_unloadability() {
        let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../test-utilities/fixtures/empty-planar-sketch-right.opd");
        let bytes = std::fs::read(fixture).unwrap();
        let factory = create_factory();
        assert_eq!(DllCanUnloadNow(), S_FALSE);

        let (init, provider) = create_provider(&factory);
        // No apartment owns the provider, thus COM can call it from each thread.
        assert!(init.cast::<IAgileObject>().is_ok());
        let stream = mem_stream(&bytes);
        // Leave the stream at a non-zero offset to verify that Initialize rewinds to 0.
        unsafe { stream.Seek(16, STREAM_SEEK_SET, None) }.unwrap();
        unsafe { init.Initialize(&stream, 0) }.unwrap();
        // The provider has the picture, thus it does not read the changed stream again.
        let other = vec![b' '; bytes.len()];
        unsafe { stream.Seek(0, STREAM_SEEK_SET, None) }.unwrap();
        let length = u32::try_from(other.len()).unwrap();
        unsafe { stream.Write(other.as_ptr().cast(), length, None) }.unwrap();
        drop(stream);

        let mut hbmp = HBITMAP::default();
        let mut alpha = WTSAT_UNKNOWN;
        unsafe { provider.GetThumbnail(256, &mut hbmp, &mut alpha) }.unwrap();
        assert!(!hbmp.is_invalid());
        assert_eq!(alpha, WTSAT_ARGB);
        assert!(unsafe { DeleteObject(hbmp.into()) }.as_bool());

        drop((init, provider));
        assert_eq!(DllCanUnloadNow(), S_FALSE);
        drop(factory);
        assert_eq!(DllCanUnloadNow(), S_OK);
    }

    #[test]
    fn com_provider_returns_failed_extraction_and_zeroed_outputs_without_preview() {
        let factory = create_factory();
        let (init, provider) = create_provider(&factory);
        let stream = mem_stream(b"schemaVersion: 3\ndocumentType: 1\nmodel: {}\n");
        unsafe { init.Initialize(&stream, 0) }.unwrap();

        let mut hbmp = HBITMAP(std::ptr::dangling_mut::<c_void>());
        let mut alpha = WTSAT_ARGB;
        let err = unsafe { provider.GetThumbnail(128, &mut hbmp, &mut alpha) }.unwrap_err();
        assert_eq!(err.code(), WTS_E_FAILEDEXTRACTION);
        assert_eq!(hbmp, HBITMAP::default());
        assert_eq!(alpha, WTSAT_UNKNOWN);

        drop((init, provider, factory));
        assert_eq!(DllCanUnloadNow(), S_OK);
    }
}

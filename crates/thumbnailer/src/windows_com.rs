// SPDX-License-Identifier: GPL-2.0-only
//! Audited Windows Explorer COM shell extension (`IInitializeWithStream` + `IThumbnailProvider`, #4288).
#![cfg(windows)]
#![allow(unsafe_code)]

use crate::render::{PixelFormat, render_reader};
use std::{
    ffi::c_void,
    io::{self, BufReader, Read},
    panic::{AssertUnwindSafe, catch_unwind},
    sync::{
        Mutex,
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

struct ComStreamReader {
    stream: IStream,
    total_read: usize,
}

impl Read for ComStreamReader {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.total_read >= MAX_STREAM_READ || buf.is_empty() {
            return Ok(0);
        }
        let max_chunk = buf
            .len()
            .min(MAX_STREAM_READ - self.total_read)
            .min(u32::MAX as usize);
        let mut bytes_read = 0u32;
        let hr = unsafe {
            self.stream.Read(
                buf.as_mut_ptr() as *mut c_void,
                max_chunk as u32,
                Some(&mut bytes_read),
            )
        };
        if hr.is_err() {
            return Err(io::Error::other(format!("IStream::Read failed: {hr:?}")));
        }
        let n = bytes_read as usize;
        self.total_read += n;
        Ok(n)
    }
}

/// A stream of the caller. It is valid only in the apartment that supplied it.
#[derive(Clone)]
struct ApartmentStream(IStream);

// SAFETY: The provider is not agile, thus COM marshals each call and each release from a different
// apartment to the apartment of this stream. The threads of one apartment can share the pointer.
unsafe impl Send for ApartmentStream {}

#[implement(IInitializeWithStream, IThumbnailProvider, Agile = false)]
struct OblikovatiThumbnailProvider {
    stream: Mutex<Option<ApartmentStream>>,
}

impl OblikovatiThumbnailProvider {
    fn new() -> Self {
        LIVE_OBJECTS.fetch_add(1, Ordering::SeqCst);
        Self {
            stream: Mutex::new(None),
        }
    }

    fn init_stream(&self, pstream: Ref<'_, IStream>) -> windows_core::Result<()> {
        let Some(stream) = pstream.as_ref() else {
            return Err(E_INVALIDARG.into());
        };
        let mut guard = self
            .stream
            .lock()
            .map_err(|_| windows_core::Error::from(E_FAIL))?;
        *guard = Some(ApartmentStream(stream.clone()));
        Ok(())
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
        let hbmp = self.render_stream_dib(cx)?;
        unsafe {
            *phbmp = hbmp;
            *pdwalpha = WTSAT_ARGB;
        }
        Ok(())
    }

    fn render_stream_dib(&self, cx: u32) -> windows_core::Result<HBITMAP> {
        let reader = BufReader::new(ComStreamReader {
            stream: self.rewound_stream()?,
            total_read: 0,
        });
        let thumb = match render_reader(reader, cx.clamp(1, 2048), PixelFormat::TopDownBgra8) {
            Ok(Some(t)) => t,
            Ok(None) => return Err(WTS_E_FAILEDEXTRACTION.into()),
            Err(_) => return Err(E_FAIL.into()),
        };
        create_top_down_dib(thumb.width, thumb.height, &thumb.pixels)
    }

    fn rewound_stream(&self) -> windows_core::Result<IStream> {
        let ApartmentStream(stream) = self
            .stream
            .lock()
            .map_err(|_| windows_core::Error::from(E_FAIL))?
            .clone()
            .ok_or_else(|| windows_core::Error::from(E_FAIL))?;
        unsafe { stream.Seek(0, STREAM_SEEK_SET, None) }
            .map_err(|_| windows_core::Error::from(E_FAIL))?;
        Ok(stream)
    }
}

fn zero_thumbnail_outputs(phbmp: *mut HBITMAP, pdwalpha: *mut WTS_ALPHATYPE) {
    if !phbmp.is_null() {
        unsafe { *phbmp = HBITMAP::default() };
    }
    if !pdwalpha.is_null() {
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

fn create_top_down_dib(width: u32, height: u32, bgra: &[u8]) -> windows_core::Result<HBITMAP> {
    let bmi = BITMAPINFO {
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
    };
    let mut bits: *mut c_void = std::ptr::null_mut();
    let hbmp = unsafe { CreateDIBSection(None, &bmi, DIB_RGB_COLORS, &mut bits, None, 0)? };
    if bits.is_null() {
        return Err(E_FAIL.into());
    }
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
                unsafe { *ppvobject = std::ptr::null_mut() };
            }
            if punkouter.is_some() || riid.is_null() || ppvobject.is_null() {
                return Err(E_INVALIDARG.into());
            }
            let instance: IUnknown = OblikovatiThumbnailProvider::new().into();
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
    catch_unwind(AssertUnwindSafe(|| {
        if !ppv.is_null() {
            unsafe { *ppv = std::ptr::null_mut() };
        }
        if rclsid.is_null() || riid.is_null() || ppv.is_null() {
            return E_INVALIDARG;
        }
        if unsafe { *rclsid } != THUMBNAIL_PROVIDER_CLSID {
            return CLASS_E_CLASSNOTAVAILABLE;
        }
        let factory: IUnknown = ThumbnailClassFactory::new().into();
        let hr = unsafe { factory.query(riid, ppv) };
        if hr.is_ok() { S_OK } else { E_NOINTERFACE }
    }))
    .unwrap_or(E_FAIL)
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
        assert!(init.cast::<IAgileObject>().is_err());
        let stream = mem_stream(&bytes);
        // Leave the stream at a non-zero offset to verify GetThumbnail rewinds to 0.
        unsafe { stream.Seek(16, STREAM_SEEK_SET, None) }.unwrap();
        unsafe { init.Initialize(&stream, 0) }.unwrap();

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

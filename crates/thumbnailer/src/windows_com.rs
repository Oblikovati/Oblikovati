// SPDX-License-Identifier: GPL-2.0-only
//! Audited Windows Explorer COM shell extension (`IInitializeWithStream` + `IThumbnailProvider`, #4288).
#![cfg(windows)]
#![allow(unsafe_code)]

use crate::render::{PixelFormat, render_reader};
use std::{
    ffi::c_void,
    io::{self, BufReader, Read},
    panic::catch_unwind,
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
        System::Com::{IClassFactory, IClassFactory_Impl, IStream},
        UI::Shell::{
            IThumbnailProvider, IThumbnailProvider_Impl,
            PropertiesSystem::{IInitializeWithStream, IInitializeWithStream_Impl},
            WTS_ALPHATYPE, WTSAT_ARGB,
        },
    },
    core::{BOOL, GUID, HRESULT, IUnknown, Interface, Ref, implement},
};

/// Stable CLSID for `oblikovati_thumbnail_provider.dll` (`{B7E2D4C1-4A9F-4C6B-9E12-8F3A2C5D6E01}`).
pub const THUMBNAIL_PROVIDER_CLSID: GUID = GUID::from_u128(0xb7e2d4c1_4a9f_4c6b_9e12_8f3a2c5d6e01);

const MAX_STREAM_READ: usize = 16 * 1024 * 1024;
static LIVE_OBJECTS: AtomicUsize = AtomicUsize::new(0);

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

#[implement(IInitializeWithStream, IThumbnailProvider)]
struct OblikovatiThumbnailProvider {
    stream: Mutex<Option<IStream>>,
}

impl OblikovatiThumbnailProvider {
    fn new() -> Self {
        LIVE_OBJECTS.fetch_add(1, Ordering::SeqCst);
        Self {
            stream: Mutex::new(None),
        }
    }
}

impl Drop for OblikovatiThumbnailProvider {
    fn drop(&mut self) {
        LIVE_OBJECTS.fetch_sub(1, Ordering::SeqCst);
    }
}

impl IInitializeWithStream_Impl for OblikovatiThumbnailProvider_Impl {
    fn Initialize(&self, pstream: Ref<'_, IStream>, _grfmode: u32) -> windows_core::Result<()> {
        let Some(stream) = pstream.as_ref() else {
            return Err(E_INVALIDARG.into());
        };
        let mut guard = self
            .stream
            .lock()
            .map_err(|_| windows_core::Error::from(E_FAIL))?;
        *guard = Some(stream.clone());
        Ok(())
    }
}

impl IThumbnailProvider_Impl for OblikovatiThumbnailProvider_Impl {
    fn GetThumbnail(
        &self,
        cx: u32,
        phbmp: *mut HBITMAP,
        pdwalpha: *mut WTS_ALPHATYPE,
    ) -> windows_core::Result<()> {
        if phbmp.is_null() || pdwalpha.is_null() {
            return Err(E_INVALIDARG.into());
        }
        let stream = self
            .stream
            .lock()
            .map_err(|_| windows_core::Error::from(E_FAIL))?
            .clone()
            .ok_or_else(|| windows_core::Error::from(E_FAIL))?;
        let reader = BufReader::new(ComStreamReader {
            stream,
            total_read: 0,
        });
        let thumb = match render_reader(reader, cx.clamp(1, 2048), PixelFormat::TopDownBgra8) {
            Ok(Some(t)) => t,
            Ok(None) => return Err(S_FALSE.into()),
            Err(_) => return Err(E_FAIL.into()),
        };
        let hbmp = create_top_down_dib(thumb.width, thumb.height, &thumb.pixels)?;
        unsafe {
            *phbmp = hbmp;
            *pdwalpha = WTSAT_ARGB;
        }
        Ok(())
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
struct ThumbnailClassFactory;

impl IClassFactory_Impl for ThumbnailClassFactory_Impl {
    fn CreateInstance(
        &self,
        punkouter: Ref<'_, IUnknown>,
        riid: *const GUID,
        ppvobject: *mut *mut c_void,
    ) -> windows_core::Result<()> {
        if punkouter.is_some() || riid.is_null() || ppvobject.is_null() {
            return Err(E_INVALIDARG.into());
        }
        let instance: IUnknown = OblikovatiThumbnailProvider::new().into();
        unsafe { instance.query(riid, ppvobject).ok() }
    }

    fn LockServer(&self, flock: BOOL) -> windows_core::Result<()> {
        if flock.as_bool() {
            LIVE_OBJECTS.fetch_add(1, Ordering::SeqCst);
        } else {
            LIVE_OBJECTS.fetch_sub(1, Ordering::SeqCst);
        }
        Ok(())
    }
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
    catch_unwind(|| {
        if rclsid.is_null() || riid.is_null() || ppv.is_null() {
            return E_INVALIDARG;
        }
        if unsafe { *rclsid } != THUMBNAIL_PROVIDER_CLSID {
            return CLASS_E_CLASSNOTAVAILABLE;
        }
        let factory: IUnknown = ThumbnailClassFactory.into();
        let hr = unsafe { factory.query(riid, ppv) };
        if hr.is_ok() { S_OK } else { E_NOINTERFACE }
    })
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

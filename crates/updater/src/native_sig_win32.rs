// SPDX-License-Identifier: GPL-2.0-only
//! Audited Windows Win32 `WinVerifyTrust` Layer-2 Authenticode verification (`ADR-0049`).
#![cfg(windows)]
#![allow(unsafe_code)]

use crate::{
    error::UpdaterError,
    native_sig::{NativeSignaturePolicy, matches_exact_thumbprint, normalize_expected_cn},
};
use std::{ffi::c_void, os::windows::ffi::OsStrExt, path::Path, ptr};
use windows::{
    Win32::{
        Foundation::{HANDLE, HWND, INVALID_HANDLE_VALUE},
        Security::{
            Cryptography::{
                CERT_CONTEXT, CERT_NAME_ATTR_TYPE, CERT_SHA1_HASH_PROP_ID,
                CertGetCertificateContextProperty, CertGetNameStringW, szOID_COMMON_NAME,
            },
            WinTrust::{
                CRYPT_PROVIDER_SGNR, WINTRUST_ACTION_GENERIC_VERIFY_V2, WINTRUST_DATA,
                WINTRUST_DATA_0, WINTRUST_FILE_INFO, WTD_CHOICE_FILE, WTD_REVOKE_WHOLECHAIN,
                WTD_STATEACTION_CLOSE, WTD_STATEACTION_VERIFY, WTD_UI_NONE,
                WTHelperGetProvCertFromChain, WTHelperGetProvSignerFromChain,
                WTHelperProvDataFromStateData, WinVerifyTrust,
            },
        },
    },
    core::PCWSTR,
};

struct WinTrustGuard {
    data: WINTRUST_DATA,
    action: windows::core::GUID,
}

impl Drop for WinTrustGuard {
    fn drop(&mut self) {
        self.data.dwStateAction = WTD_STATEACTION_CLOSE;
        unsafe {
            let _ = WinVerifyTrust(
                HWND(INVALID_HANDLE_VALUE.0),
                &mut self.action,
                (&raw mut self.data).cast::<c_void>(),
            );
        }
    }
}

/// Verify Authenticode trust, RFC-3161 timestamp, and exact publisher CN/thumbprint via `WinVerifyTrust`.
pub(crate) fn verify_file_authenticode(
    path: &Path,
    policy: &NativeSignaturePolicy,
) -> Result<(), UpdaterError> {
    let wide = encode_wide(path);
    let mut file_info = build_file_info(&wide);
    let mut guard = WinTrustGuard {
        data: build_trust_data(&mut file_info),
        action: WINTRUST_ACTION_GENERIC_VERIFY_V2,
    };
    run_win_verify_trust(path, &mut guard)?;
    verify_signer_chain(guard.data.hWVTStateData, policy)
}

fn run_win_verify_trust(path: &Path, guard: &mut WinTrustGuard) -> Result<(), UpdaterError> {
    let status = unsafe {
        WinVerifyTrust(
            HWND(INVALID_HANDLE_VALUE.0),
            &mut guard.action,
            (&raw mut guard.data).cast::<c_void>(),
        )
    };
    if status != 0 {
        return Err(UpdaterError::NativeSignature(format!(
            "WinVerifyTrust rejected {} (status 0x{:08x})",
            path.display(),
            status as u32
        )));
    }
    Ok(())
}

fn encode_wide(path: &Path) -> Vec<u16> {
    path.as_os_str().encode_wide().chain(Some(0)).collect()
}

fn build_file_info(wide: &[u16]) -> WINTRUST_FILE_INFO {
    WINTRUST_FILE_INFO {
        cbStruct: size_of::<WINTRUST_FILE_INFO>() as u32,
        pcwszFilePath: PCWSTR(wide.as_ptr()),
        hFile: HANDLE::default(),
        pgKnownSubject: ptr::null_mut(),
    }
}

fn build_trust_data(file_info: &mut WINTRUST_FILE_INFO) -> WINTRUST_DATA {
    WINTRUST_DATA {
        cbStruct: size_of::<WINTRUST_DATA>() as u32,
        dwUIChoice: WTD_UI_NONE,
        fdwRevocationChecks: WTD_REVOKE_WHOLECHAIN,
        dwUnionChoice: WTD_CHOICE_FILE,
        Anonymous: WINTRUST_DATA_0 { pFile: file_info },
        dwStateAction: WTD_STATEACTION_VERIFY,
        ..Default::default()
    }
}

fn verify_signer_chain(
    state_data: HANDLE,
    policy: &NativeSignaturePolicy,
) -> Result<(), UpdaterError> {
    let signer = extract_primary_signer(state_data)?;
    if unsafe { (*signer).csCounterSigners } == 0 {
        return Err(UpdaterError::NativeSignature(
            "Authenticode signature lacks RFC-3161 countersignature timestamp".into(),
        ));
    }
    let prov_cert = unsafe { WTHelperGetProvCertFromChain(signer, 0) };
    let cert_ptr = if prov_cert.is_null() {
        ptr::null()
    } else {
        unsafe { (*prov_cert).pCert }
    };
    verify_leaf_cert(cert_ptr, policy)
}

fn extract_primary_signer(state_data: HANDLE) -> Result<*mut CRYPT_PROVIDER_SGNR, UpdaterError> {
    let prov = unsafe { WTHelperProvDataFromStateData(state_data) };
    if prov.is_null() {
        return Err(UpdaterError::NativeSignature(
            "WinVerifyTrust provider data unavailable".into(),
        ));
    }
    let signer = unsafe { WTHelperGetProvSignerFromChain(prov, 0, false, 0) };
    if signer.is_null() {
        return Err(UpdaterError::NativeSignature(
            "Authenticode signer chain is empty".into(),
        ));
    }
    Ok(signer)
}

fn verify_leaf_cert(
    cert: *const CERT_CONTEXT,
    policy: &NativeSignaturePolicy,
) -> Result<(), UpdaterError> {
    if cert.is_null() {
        return Err(UpdaterError::NativeSignature(
            "Authenticode leaf signer certificate missing".into(),
        ));
    }
    verify_leaf_cn(cert, &policy.windows_publisher_subject)?;
    if let Some(expected_fp) = policy.windows_cert_thumbprint.as_deref() {
        verify_cert_thumbprint(cert, expected_fp)?;
    }
    Ok(())
}

fn verify_leaf_cn(cert: *const CERT_CONTEXT, publisher: &str) -> Result<(), UpdaterError> {
    let actual_cn = extract_common_name(cert)?;
    let expected_cn = normalize_expected_cn(publisher);
    if expected_cn.is_empty() || actual_cn != expected_cn {
        return Err(UpdaterError::NativeSignature(format!(
            "Authenticode publisher CN {actual_cn:?}: expected {expected_cn:?}"
        )));
    }
    Ok(())
}

fn extract_common_name(cert: *const CERT_CONTEXT) -> Result<String, UpdaterError> {
    let oid = szOID_COMMON_NAME.as_ptr().cast::<c_void>();
    let len = unsafe { CertGetNameStringW(cert, CERT_NAME_ATTR_TYPE, 0, Some(oid), None) };
    if len <= 1 {
        return Err(UpdaterError::NativeSignature(
            "Authenticode certificate missing CN attribute".into(),
        ));
    }
    let mut buf = vec![0u16; len as usize];
    let written =
        unsafe { CertGetNameStringW(cert, CERT_NAME_ATTR_TYPE, 0, Some(oid), Some(&mut buf)) };
    if written <= 1 {
        return Err(UpdaterError::NativeSignature(
            "failed to read Authenticode CN attribute".into(),
        ));
    }
    Ok(String::from_utf16_lossy(&buf[..(written as usize - 1)]))
}

fn verify_cert_thumbprint(
    cert: *const CERT_CONTEXT,
    expected_fp: &str,
) -> Result<(), UpdaterError> {
    let normalized_len = expected_fp
        .chars()
        .filter(|c| c.is_ascii_hexdigit())
        .count();
    let actual_hex = if normalized_len == 64 {
        cert_sha256_hex(cert)?
    } else {
        cert_sha1_hex(cert)?
    };
    if !matches_exact_thumbprint(&actual_hex, expected_fp) {
        return Err(UpdaterError::NativeSignature(format!(
            "Authenticode cert thumbprint {actual_hex}: expected {expected_fp}"
        )));
    }
    Ok(())
}

fn cert_sha256_hex(cert: *const CERT_CONTEXT) -> Result<String, UpdaterError> {
    let (ptr, len) = unsafe { ((*cert).pbCertEncoded, (*cert).cbCertEncoded as usize) };
    if ptr.is_null() || len == 0 {
        return Err(UpdaterError::NativeSignature(
            "Authenticode DER certificate bytes missing".into(),
        ));
    }
    let der = unsafe { std::slice::from_raw_parts(ptr, len) };
    Ok(crate::digest_text::sha256_hex(der))
}

fn cert_sha1_hex(cert: *const CERT_CONTEXT) -> Result<String, UpdaterError> {
    let mut buf = [0u8; 20];
    let mut size = buf.len() as u32;
    let res = unsafe {
        CertGetCertificateContextProperty(
            cert,
            CERT_SHA1_HASH_PROP_ID,
            Some(buf.as_mut_ptr().cast::<c_void>()),
            &mut size,
        )
    };
    if res.is_err() || size as usize != buf.len() {
        return Err(UpdaterError::NativeSignature(
            "failed to read Authenticode SHA-1 certificate thumbprint".into(),
        ));
    }
    Ok(crate::digest_text::lower_hex(&buf))
}

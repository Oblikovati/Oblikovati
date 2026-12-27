// SPDX-License-Identifier: GPL-2.0-only
//! WebAssembly and WebGPU browser platform target for Oblikovati.

mod commands;
mod display_scale;
mod navigation;
mod panic_report;
mod sample;
#[cfg(any(target_os = "linux", target_os = "windows", target_arch = "wasm32"))]
mod session;
#[cfg(target_arch = "wasm32")]
mod wasm_api;
#[cfg(target_arch = "wasm32")]
mod wasm_files;

pub use commands::{
    WebCameraSnapshot, WebCommand, WebDocumentSummary, WebFeatureSummary, WebParameterSummary,
    WebStateSnapshot, WebTheme, WebViewOrientation,
};
pub use display_scale::{WebDisplayMetrics, compute_display_metrics, normalize_device_pixel_ratio};
pub use navigation::{WebNavigationController, oriented_camera};
pub use panic_report::{format_panic_hook_info, format_panic_message};
pub use sample::{empty_part_bytes, sample_prism_bytes};
#[cfg(any(target_os = "linux", target_os = "windows", target_arch = "wasm32"))]
pub use session::WebSession;
#[cfg(target_arch = "wasm32")]
pub use wasm_api::WebCadRuntime;

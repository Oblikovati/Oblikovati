// SPDX-License-Identifier: GPL-2.0-only
//! The files of the page: import, export, and the exchange with permanent browser storage.
use crate::wasm_api::WebCadRuntime;
use js_sys::{Array, Function, Object, Reflect, Uint8Array};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
impl WebCadRuntime {
    /// Put a file in the document store with its folders, without opening it; returns its path.
    /// Example (JS): `const path = cad.add_file("rig/parts/post.opd", bytes, false);`.
    pub fn add_file(
        &mut self,
        relative: &str,
        bytes: Vec<u8>,
        replace: bool,
    ) -> Result<String, JsValue> {
        self.host.add_file(relative, bytes, replace).map_err(to_js)
    }

    /// Put back a file from permanent storage before the first document opens.
    /// Example (JS): `cad.restore_file(row.path, new Uint8Array(row.bytes));`.
    pub fn restore_file(&mut self, path: &str, bytes: Vec<u8>) -> Result<(), JsValue> {
        self.host.restore_file(path, bytes).map_err(to_js)
    }

    /// Open a file of the document store. Example (JS): `cad.open_file("/web/rig/top.oad");`.
    pub fn open_file(&mut self, path: &str) -> Result<i32, JsValue> {
        self.host.open_file(path).map_err(to_js)?;
        self.tick()
    }

    /// Remove a file from the document store. Example (JS): `cad.remove_file("/web/Part1.opd");`.
    pub fn remove_file(&mut self, path: &str) -> Result<(), JsValue> {
        self.host.remove_file(path).map_err(to_js)
    }

    /// True if a document has changes without a save.
    /// Example (JS): `if (cad.has_unsaved_documents()) askFirst();`.
    pub fn has_unsaved_documents(&self) -> bool {
        self.host.has_unsaved_documents()
    }

    /// The contents of a file, or `undefined`. Example (JS): `cad.file("/web/Part1.opd")`.
    pub fn file(&self, path: &str) -> Option<Uint8Array> {
        self.host.read_file(path, |bytes| Uint8Array::from(bytes))
    }

    /// Each file as `{ path, size }`. Example (JS): `for (const { path } of cad.files()) {}`.
    pub fn files(&self) -> Array {
        let row = |(path, size): (std::path::PathBuf, u64)| {
            record(&path.to_string_lossy(), "size", &JsValue::from(size as f64))
        };
        self.host.files().into_iter().map(row).collect()
    }

    /// Call `keep(path, bytes)` for each file that changed since the last call; a removed file has
    /// `null`. A change stays marked if `keep` throws.
    /// Example (JS): `cad.keep_changes((path, bytes) => store.save(path, bytes));`.
    pub fn keep_changes(&self, keep: &Function) -> Result<(), JsValue> {
        self.host.keep_changes(|path, bytes| {
            let bytes = bytes.map_or(JsValue::NULL, |bytes| Uint8Array::from(bytes).into());
            keep.call2(&JsValue::NULL, &path.into(), &bytes).map(drop)
        })
    }
}

fn record(path: &str, name: &str, value: &JsValue) -> JsValue {
    let record = Object::new();
    // A new plain object accepts each property.
    let _ = Reflect::set(&record, &"path".into(), &path.into());
    let _ = Reflect::set(&record, &name.into(), value);
    record.into()
}

fn to_js(cause: String) -> JsValue {
    JsValue::from_str(&cause)
}

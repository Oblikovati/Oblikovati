// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for `styles.*` (color styles and style libraries).

use crate::host::{decode_wire_arguments as decode, encode_wire_reply as encode};
use oblikovati_api::{
    Error,
    types::{AUTOMATIC_COLOR_SOURCE, Color, LIBRARY_STYLE_LOCATION, LOCAL_STYLE_LOCATION},
    wire::{
        ColorStyleView, ColorStylesResult, GetStyleArgs, ImportStyleLibraryArgs, OKResult,
        StyleLibrariesResult, StyleLibraryInfo,
    },
};
use std::collections::BTreeMap;
use std::path::Path;

pub(crate) struct StylesState {
    styles: BTreeMap<String, ColorStyleView>,
    libraries: Vec<StyleLibraryInfo>,
}

impl Default for StylesState {
    fn default() -> Self {
        let mut styles = BTreeMap::new();
        let default_style = ColorStyleView {
            name: "Default".into(),
            diffuse: color_rgb(180, 180, 180),
            ambient: color_rgb(60, 60, 60),
            specular: color_rgb(220, 220, 220),
            emissive: color_rgb(0, 0, 0),
            shininess: 0.4,
            opacity: 1.0,
            location: LIBRARY_STYLE_LOCATION,
        };
        styles.insert(default_style.name.clone(), default_style);
        Self {
            styles,
            libraries: vec![StyleLibraryInfo {
                name: "Standard".into(),
                path: "builtin://standard.styxml".into(),
                order: 0,
            }],
        }
    }
}

fn color_rgb(r: u8, g: u8, b: u8) -> Color {
    Color {
        r,
        g,
        b,
        opacity: 1.0,
        source: AUTOMATIC_COLOR_SOURCE,
    }
}

impl StylesState {
    pub(crate) fn list(&self) -> Result<Vec<u8>, Error> {
        encode(&ColorStylesResult {
            styles: Some(self.styles.values().cloned().collect()),
        })
    }

    pub(crate) fn get(&self, method: &str, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: GetStyleArgs = decode(method, request)?;
        let style = self
            .styles
            .get(&args.name)
            .ok_or_else(|| Error(format!("styles.get: no color style named {:?}", args.name)))?;
        encode(style)
    }

    pub(crate) fn set(&mut self, method: &str, request: &[u8]) -> Result<Vec<u8>, Error> {
        let mut style: ColorStyleView = decode(method, request)?;
        let name = style.name.trim().to_string();
        if name.is_empty() {
            return Err(Error("styles.set: style name must not be empty".into()));
        }
        if !style.shininess.is_finite() || !style.opacity.is_finite() {
            return Err(Error(
                "styles.set: shininess and opacity must be finite".into(),
            ));
        }
        style.name = name.clone();
        if style.location.0 == 0 {
            style.location = LOCAL_STYLE_LOCATION;
        }
        self.styles.insert(name, style.clone());
        encode(&style)
    }

    pub(crate) fn delete(&mut self, method: &str, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: GetStyleArgs = decode(method, request)?;
        if self.styles.remove(&args.name).is_none() {
            return Err(Error(format!(
                "styles.delete: no color style named {:?}",
                args.name
            )));
        }
        encode(&OKResult { ok: true })
    }

    pub(crate) fn list_libraries(&self) -> Result<Vec<u8>, Error> {
        encode(&StyleLibrariesResult {
            libraries: Some(self.libraries.clone()),
        })
    }

    pub(crate) fn import_library(
        &mut self,
        method: &str,
        request: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let args: ImportStyleLibraryArgs = decode(method, request)?;
        let path = args.path.trim();
        if path.is_empty() {
            return Err(Error("styles.importLibrary: path must not be empty".into()));
        }
        if !self.libraries.iter().any(|lib| lib.path == path) {
            let name = Path::new(path)
                .file_stem()
                .and_then(|s| s.to_str())
                .filter(|s| !s.is_empty())
                .unwrap_or(path)
                .to_string();
            let order = i64::try_from(self.libraries.len()).unwrap_or(i64::MAX);
            self.libraries.push(StyleLibraryInfo {
                name,
                path: path.to_string(),
                order,
            });
        }
        self.list_libraries()
    }
}

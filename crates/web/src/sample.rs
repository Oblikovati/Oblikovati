// SPDX-License-Identifier: GPL-2.0-only
//! Built-in parametric sample part and empty part packages for browser sessions.

const WEB_SAMPLE_VERSION: &str = "0.1.0-web";

/// Create valid empty Part `.opd` bytes for the browser's New Part action.
/// Example: `let bytes = empty_part_bytes("Part2")?;`.
pub fn empty_part_bytes(name: &str) -> Result<Vec<u8>, String> {
    oblikovati_workspace::Workspace::empty_part_bytes(name, WEB_SAMPLE_VERSION)
        .map_err(|e| e.to_string())
}

/// Build fully constrained parametric rectangular prism Part `.opd` bytes for WebGPU display.
/// Example: `let bytes = sample_prism_bytes("SampleBlock")?;`.
pub fn sample_prism_bytes(name: &str) -> Result<Vec<u8>, String> {
    oblikovati_workspace::Workspace::sample_prism_bytes(name, WEB_SAMPLE_VERSION)
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_and_empty_packages_encode_cleanly() {
        let empty = empty_part_bytes("Part1").unwrap();
        assert!(!empty.is_empty());
        let sample = sample_prism_bytes("SampleBlock").unwrap();
        assert!(!sample.is_empty());
    }
}

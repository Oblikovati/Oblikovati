// SPDX-License-Identifier: GPL-2.0-only
use oblikovati_api::Error;
pub(crate) fn hex_bytes(text: &str) -> Result<Vec<u8>, Error> {
    if text.is_empty()
        || !text.len().is_multiple_of(2)
        || !text.bytes().all(|byte| byte.is_ascii_hexdigit())
    {
        return Err(Error(format!(
            "reference key {text:?}: expected nonempty hexadecimal byte pairs"
        )));
    }
    (0..text.len())
        .step_by(2)
        .map(|index| {
            u8::from_str_radix(&text[index..index + 2], 16).map_err(|cause| {
                Error(format!(
                    "reference key {text:?}: expected hexadecimal bytes: {cause}"
                ))
            })
        })
        .collect()
}

pub(crate) fn hex_encode(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(&mut out, "{byte:02x}");
    }
    out
}

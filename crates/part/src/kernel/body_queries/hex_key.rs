// SPDX-License-Identifier: GPL-2.0-only
//! Reference keys as the lowercase hexadecimal text of the API.

/// Bytes that one comparison of [`shared_start`] reads.
const BLOCK: usize = 16;

/// Encode raw reference key bytes as lowercase hexadecimal text.
/// Example: `hex_key(&[0x0f, 0xa0])` is `"0fa0"`.
pub(crate) fn hex_key(bytes: &[u8]) -> String {
    let mut text = String::with_capacity(bytes.len() * 2);
    push_digits(bytes, &mut text);
    text
}

/// Encode each key as [`hex_key`] does. The keys of one mesh differ only near their end, and a mesh
/// can have millions of them, thus a key takes the text of the one before it for the equal start.
/// Example: `hex_keys(&[vec![1, 2], vec![1, 3]])` is `["0102", "0103"]`.
pub(crate) fn hex_keys(keys: &[Vec<u8>]) -> Vec<String> {
    let mut texts: Vec<String> = Vec::with_capacity(keys.len());
    let mut before: &[u8] = &[];
    for key in keys {
        let same = shared_start(before, key);
        let mut text = String::with_capacity(key.len() * 2);
        text.push_str(texts.last().map_or("", |text| &text[..same * 2]));
        push_digits(&key[same..], &mut text);
        texts.push(text);
        before = key;
    }
    texts
}

/// The length of the equal start, in complete blocks.
fn shared_start(before: &[u8], key: &[u8]) -> usize {
    let blocks = |bytes| <[u8]>::as_chunks::<BLOCK>(bytes).0.iter();
    let blocks = blocks(before).zip(blocks(key));
    blocks.take_while(|(old, new)| old == new).count() * BLOCK
}

fn push_digits(bytes: &[u8], text: &mut String) {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut digits = vec![0; bytes.len() * 2];
    for (pair, byte) in digits.as_chunks_mut::<2>().0.iter_mut().zip(bytes) {
        *pair = [byte >> 4, byte & 0x0f].map(|half| HEX[usize::from(half)]);
    }
    text.push_str(std::str::from_utf8(&digits).expect("hexadecimal digits are ASCII"));
}

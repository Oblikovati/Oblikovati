// SPDX-License-Identifier: GPL-2.0-only
use crate::{ScriptProgram, ScriptReport};
use serde::{Deserialize, Serialize};
use std::io::{BufRead, Read, Write};
pub(crate) const MAX_FRAME: usize = 32 << 20;

/// Compact serde representation for UTF-8 JSON payloads (`arguments` and `Reply` bodies) so
/// `serde_json` does not expand `Vec<u8>` into a ~3.75x decimal integer array (CAR-10, #4260).
mod payload_bytes {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    #[derive(Serialize, Deserialize)]
    #[serde(untagged)]
    enum WirePayload<'a> {
        Text(&'a str),
        Bytes(&'a [u8]),
    }

    #[derive(Deserialize)]
    #[serde(untagged)]
    enum OwnedWirePayload {
        Text(String),
        Bytes(Vec<u8>),
    }

    pub(crate) fn serialize<S: Serializer>(bytes: &[u8], serializer: S) -> Result<S::Ok, S::Error> {
        match std::str::from_utf8(bytes) {
            Ok(text) => WirePayload::Text(text).serialize(serializer),
            Err(_) => WirePayload::Bytes(bytes).serialize(serializer),
        }
    }

    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Vec<u8>, D::Error> {
        match OwnedWirePayload::deserialize(deserializer)? {
            OwnedWirePayload::Text(text) => Ok(text.into_bytes()),
            OwnedWirePayload::Bytes(bytes) => Ok(bytes),
        }
    }
}

mod reply_outcome {
    use super::payload_bytes;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    #[derive(Serialize, Deserialize)]
    enum WireOutcome {
        Ok(#[serde(with = "payload_bytes")] Vec<u8>),
        Err(String),
    }

    pub(crate) fn serialize<S: Serializer>(
        outcome: &Result<Vec<u8>, String>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        #[derive(Serialize)]
        enum WireOutcomeRef<'a> {
            Ok(#[serde(with = "payload_bytes")] &'a [u8]),
            Err(&'a str),
        }
        match outcome {
            Ok(bytes) => WireOutcomeRef::Ok(bytes).serialize(serializer),
            Err(err) => WireOutcomeRef::Err(err).serialize(serializer),
        }
    }

    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Result<Vec<u8>, String>, D::Error> {
        match WireOutcome::deserialize(deserializer)? {
            WireOutcome::Ok(bytes) => Ok(Ok(bytes)),
            WireOutcome::Err(err) => Ok(Err(err)),
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub(crate) enum ParentFrame {
    Start {
        program: ScriptProgram,
    },
    Reply {
        #[serde(with = "reply_outcome")]
        outcome: Result<Vec<u8>, String>,
    },
}
#[derive(Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub(crate) enum WorkerFrame {
    Call {
        method: String,
        #[serde(with = "payload_bytes")]
        arguments: Vec<u8>,
    },
    Print {
        line: String,
    },
    Finished {
        outcome: Result<ScriptReport, String>,
    },
}
pub(crate) fn write_frame<T: Serialize>(writer: &mut impl Write, frame: &T) -> Result<(), String> {
    let encoded = serde_json::to_vec(frame)
        .map_err(|error| format!("worker frame: expected serializable JSON: {error}"))?;
    if encoded.len() >= MAX_FRAME {
        return Err(format!(
            "worker frame {} bytes: expected less than {MAX_FRAME}",
            encoded.len()
        ));
    }
    writer
        .write_all(&encoded)
        .and_then(|()| writer.write_all(b"\n"))
        .and_then(|()| writer.flush())
        .map_err(|error| format!("worker pipe: expected writable frame: {error}"))
}
pub(crate) fn read_frame<T: serde::de::DeserializeOwned>(
    reader: &mut impl BufRead,
) -> Result<Option<T>, String> {
    let mut encoded = Vec::new();
    let length = reader
        .by_ref()
        .take((MAX_FRAME + 1) as u64)
        .read_until(b'\n', &mut encoded)
        .map_err(|error| format!("worker pipe: expected a readable frame: {error}"))?;
    if length == 0 {
        return Ok(None);
    }
    if length > MAX_FRAME || encoded.last() != Some(&b'\n') {
        return Err(format!(
            "worker frame {length} bytes: expected newline within {MAX_FRAME}"
        ));
    }
    decode_frame(&encoded).map(Some)
}
fn decode_frame<T: serde::de::DeserializeOwned>(encoded: &[u8]) -> Result<T, String> {
    serde_json::from_slice(encoded).map_err(|error| {
        format!(
            "worker frame {:?}: expected canonical protocol JSON: {error}",
            String::from_utf8_lossy(encoded)
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn large_json_reply_does_not_bloat_into_byte_array_car10() {
        // Simulate a ~2.6 MB FacetSetResult JSON payload (which previously bloated to ~9.7 MB
        // when Vec<u8> was serialized as a JSON integer array, overflowing the 8 MiB MAX_FRAME).
        let mut payload = String::from(r#"{"vertexCount":18000,"vertexCoordinates":["#);
        for i in 0..54_000 {
            if i > 0 {
                payload.push(',');
            }
            payload.push_str("1234.56789012345");
        }
        payload.push_str("]}");
        let raw_bytes = payload.into_bytes();
        let raw_len = raw_bytes.len();
        assert!(raw_len > 900_000, "expected large payload, got {raw_len}");

        let mut wire = Vec::new();
        write_frame(
            &mut wire,
            &ParentFrame::Reply {
                outcome: Ok(raw_bytes.clone()),
            },
        )
        .expect("large JSON reply should fit well within MAX_FRAME");

        // Compact UTF-8 string encoding adds at most ~1% overhead (vs ~275% for byte arrays).
        assert!(
            wire.len() < raw_len + raw_len / 20 + 256,
            "wire frame {} bytes bloated vs raw {} bytes",
            wire.len(),
            raw_len
        );

        let mut reader = Cursor::new(wire);
        let decoded: ParentFrame = read_frame(&mut reader).unwrap().unwrap();
        match decoded {
            ParentFrame::Reply { outcome: Ok(bytes) } => assert_eq!(bytes, raw_bytes),
            _ => panic!("expected ParentFrame::Reply(Ok)"),
        }
    }
}

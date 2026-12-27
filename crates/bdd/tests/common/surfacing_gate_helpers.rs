// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box launch, JSON wire, and live window PNG capture helpers for Advanced Surfacing
//! gate tests (#4304).

use oblikovati_api::wire::{CaptureWindowArgs, METHOD_DOCUMENTS_CREATE};
use oblikovati_bdd::{AppProcess, LaunchMode};
use serde_json::{Value, json};
use std::{fs, path::Path};

pub(crate) struct GateCapturePng {
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) rgba: Vec<u8>,
}

pub(crate) fn spawn_surfacing_gate_app() -> AppProcess {
    AppProcess::spawn_with_env(
        LaunchMode::from_env(),
        &[],
        &[("OBLIKOVATI_DISABLE_AUTO_UPDATE", "1")],
    )
    .expect("spawn oblikovati for surfacing gate")
}

pub(crate) fn wire_json(proc: &AppProcess, method: &str, args: Value) -> Value {
    let raw = proc
        .call_wire(method, args.to_string().as_bytes())
        .unwrap_or_else(|e| panic!("wire {method} failed: {e}"));
    serde_json::from_slice(&raw).expect("valid JSON wire reply")
}

pub(crate) fn create_part_document(proc: &AppProcess, name: &str) {
    let _ = wire_json(
        proc,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": name }),
    );
}

pub(crate) fn capture_gate_window(proc: &AppProcess, dir: &Path, name: &str) -> GateCapturePng {
    let path = dir.join(format!("{name}.png"));
    let reply = proc
        .client()
        .view()
        .capture_window(&CaptureWindowArgs {
            path: path.to_string_lossy().into_owned(),
        })
        .unwrap_or_else(|e| panic!("viewport.captureWindow({name}) failed: {e}"));
    assert!(
        reply.width >= 640 && reply.height >= 400,
        "{name}: unexpected capture extent {}x{}",
        reply.width,
        reply.height
    );
    decode_gate_png(&path)
}

fn decode_gate_png(path: &Path) -> GateCapturePng {
    let file = fs::File::open(path).expect("open captured gate PNG");
    let mut reader = png::Decoder::new(std::io::BufReader::new(file))
        .read_info()
        .expect("decode gate PNG");
    let mut buf = vec![0u8; reader.output_buffer_size().expect("PNG size")];
    let info = reader.next_frame(&mut buf).expect("read gate PNG frame");
    buf.truncate(info.buffer_size());
    GateCapturePng {
        width: info.width,
        height: info.height,
        rgba: buf,
    }
}

pub(crate) fn count_differing_pixels(a: &GateCapturePng, b: &GateCapturePng) -> usize {
    assert_eq!((a.width, a.height), (b.width, b.height));
    a.rgba
        .as_chunks::<4>()
        .0
        .iter()
        .zip(b.rgba.as_chunks::<4>().0)
        .filter(|(pa, pb)| pa[..3] != pb[..3])
        .count()
}

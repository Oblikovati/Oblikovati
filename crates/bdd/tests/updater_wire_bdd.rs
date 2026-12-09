// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Tier-3 BDD test for `application.*Update*` wire methods against a live native
//! `oblikovati` window and an in-process Ed25519-signed mock HTTP feed (`#4315`).
#![allow(unused_crate_dependencies)]
#![cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]

use base64::{Engine, engine::general_purpose::STANDARD as BASE64};
use ed25519_dalek::{Signer, SigningKey};
use oblikovati_api::{
    types::{
        UPDATE_CHANNEL_NIGHTLY, UPDATE_CHANNEL_STABLE, UPDATE_PHASE_IDLE,
        UPDATE_PHASE_READY_TO_APPLY, UPDATE_PHASE_UPDATE_AVAILABLE,
    },
    wire::SetUpdateChannelArgs,
};
use oblikovati_bdd::{AppProcess, LaunchMode};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tempfile::TempDir;

struct MockFeed {
    manifest_url: String,
    sig_url: String,
    pubkey_hex: String,
    payload: Vec<u8>,
    stop: Arc<AtomicBool>,
    handle: Option<thread::JoinHandle<()>>,
}

impl Drop for MockFeed {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

fn ephemeral_signing_key() -> SigningKey {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let mut hasher = Sha256::new();
    hasher.update(std::process::id().to_le_bytes());
    hasher.update(nanos.to_le_bytes());
    let digest: [u8; 32] = hasher.finalize().into();
    SigningKey::from_bytes(&digest)
}

fn start_mock_feed(target_version: &str) -> MockFeed {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback feed");
    let addr = listener.local_addr().expect("feed addr");
    listener.set_nonblocking(true).expect("nonblocking");

    let payload = b"oblikovati-bdd-mock-update-payload-v0.0017000.99.0".to_vec();
    let sha = format!("{:x}", Sha256::digest(&payload));
    let key = ephemeral_signing_key();
    let pubkey_hex: String = key
        .verifying_key()
        .as_bytes()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let payload_url = format!("http://{addr}/oblikovati-next.bin");
    let manifest = serde_json::json!({
        "format": 1,
        "channel": "stable",
        "product_version": target_version,
        "published_at_unix": 1_796_700_000u64,
        "application_commit": "a".repeat(40),
        "minimum_from_version": "0.0000000.0.0",
        "api": {
            "repository": "Oblikovati/Oblikovati.API",
            "version": "0.170.0",
            "revision": "b".repeat(40)
        },
        "kernel": {
            "repository": "Oblikovati/Martensite",
            "version": "0.18.2",
            "revision": "c".repeat(40)
        },
        "release_notes_sha256": "d".repeat(64),
        "artifacts": [{
            "platform": std::env::consts::OS,
            "arch": std::env::consts::ARCH,
            "install_kind": "standalone",
            "url": payload_url,
            "size_bytes": payload.len() as u64,
            "sha256": sha
        }]
    })
    .to_string();
    let sig = BASE64.encode(key.sign(manifest.as_bytes()).to_bytes());

    let mut routes = BTreeMap::new();
    routes.insert("/update-manifest.json".to_owned(), manifest.into_bytes());
    routes.insert("/update-manifest.json.sig".to_owned(), sig.into_bytes());
    routes.insert("/oblikovati-next.bin".to_owned(), payload.clone());

    let stop = Arc::new(AtomicBool::new(false));
    let stop_flag = Arc::clone(&stop);
    let handle = thread::spawn(move || serve_loop(listener, routes, stop_flag));
    MockFeed {
        manifest_url: format!("http://{addr}/update-manifest.json"),
        sig_url: format!("http://{addr}/update-manifest.json.sig"),
        pubkey_hex,
        payload,
        stop,
        handle: Some(handle),
    }
}

fn serve_loop(listener: TcpListener, routes: BTreeMap<String, Vec<u8>>, stop: Arc<AtomicBool>) {
    while !stop.load(Ordering::SeqCst) {
        match listener.accept() {
            Ok((mut stream, _)) => serve_one(&mut stream, &routes),
            Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(10));
            }
            Err(_) => break,
        }
    }
}

fn serve_one(stream: &mut TcpStream, routes: &BTreeMap<String, Vec<u8>>) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
    let mut buf = [0u8; 4096];
    let n = stream.read(&mut buf).unwrap_or(0);
    let req = String::from_utf8_lossy(&buf[..n]);
    let path = req
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .unwrap_or("/");
    let Some(body) = routes.get(path) else {
        let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n");
        return;
    };
    let header = format!(
        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(header.as_bytes());
    let _ = stream.write_all(body);
    let _ = stream.flush();
}

#[test]
fn live_window_checks_and_stages_signed_update_via_v0170_wire_api() {
    let feed = start_mock_feed("0.0017000.99.0");
    let staging = TempDir::new().expect("staging tempdir");
    let staging_str = staging.path().to_string_lossy().into_owned();
    let proc = AppProcess::spawn_with_env(
        LaunchMode::from_env(),
        &[],
        &[
            ("OBLIKOVATI_UPDATE_MANIFEST_URL", &feed.manifest_url),
            ("OBLIKOVATI_UPDATE_SIG_URL", &feed.sig_url),
            ("OBLIKOVATI_UPDATE_PUBKEY", &feed.pubkey_hex),
            ("OBLIKOVATI_UPDATE_STAGING_DIR", &staging_str),
        ],
    )
    .expect("spawn live oblikovati window");
    let client = proc.client();

    let status = client
        .application()
        .update_status()
        .expect("application.updateStatus");
    assert_eq!(status.status.channel, UPDATE_CHANNEL_STABLE);
    assert_eq!(status.status.phase, UPDATE_PHASE_IDLE);

    let nightly = client
        .application()
        .set_update_channel(&SetUpdateChannelArgs {
            channel: UPDATE_CHANNEL_NIGHTLY,
        })
        .expect("switch to nightly");
    assert_eq!(nightly.status.channel, UPDATE_CHANNEL_NIGHTLY);
    let stable = client
        .application()
        .set_update_channel(&SetUpdateChannelArgs {
            channel: UPDATE_CHANNEL_STABLE,
        })
        .expect("switch back to stable");
    assert_eq!(stable.status.channel, UPDATE_CHANNEL_STABLE);

    let checked = client
        .application()
        .check_updates()
        .expect("application.checkUpdates");
    assert_eq!(
        checked.status.phase, UPDATE_PHASE_UPDATE_AVAILABLE,
        "unexpected check status: {:?}",
        checked.status
    );
    let avail = checked
        .status
        .available
        .as_deref()
        .expect("available update metadata");
    assert_eq!(avail.product_version, "0.0017000.99.0");

    let staged = client
        .application()
        .download_update()
        .expect("application.downloadUpdate");
    assert_eq!(
        staged.status.phase, UPDATE_PHASE_READY_TO_APPLY,
        "unexpected download status: {:?}",
        staged.status
    );
    assert!(
        !staged.status.staged_path.is_empty(),
        "expected non-empty staged_path"
    );
    let staged_bytes = fs::read(Path::new(&staged.status.staged_path)).expect("read staged file");
    assert_eq!(staged_bytes, feed.payload);
}

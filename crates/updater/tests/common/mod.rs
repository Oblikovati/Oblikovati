// SPDX-License-Identifier: GPL-2.0-only
//! Named hermetic fakes for `oblikovati-updater` integration tests.
#![allow(dead_code)]

use base64::{Engine, engine::general_purpose::STANDARD as BASE64};
use ed25519_dalek::{Signer, SigningKey};
use oblikovati_updater::{
    Clock, CommandExecutor, CommandOutput, FileSystem, HttpTransport, InstallOrigin,
    NativeSignaturePolicy, NativeSignatureVerifier, PinnedDep, PinnedKeys, RangeChunk,
    UpdateArtifact, UpdateChannel, UpdateManifest, UpdaterError,
};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, VecDeque},
    path::{Path, PathBuf},
    sync::Mutex,
};

pub const PRIMARY_SEED: [u8; 32] = [0x11; 32];
pub const SECONDARY_SEED: [u8; 32] = [0x22; 32];
pub const UNKNOWN_SEED: [u8; 32] = [0x33; 32];

pub fn pubkey_hex(seed: &[u8; 32]) -> String {
    lower_hex(SigningKey::from_bytes(seed).verifying_key().as_bytes())
}

fn lower_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn sign_bytes(bytes: &[u8], seed: &[u8; 32]) -> String {
    let sig = SigningKey::from_bytes(seed).sign(bytes);
    BASE64.encode(sig.to_bytes())
}

pub fn sha256_hex(data: &[u8]) -> String {
    lower_hex(&Sha256::digest(data))
}

pub fn default_keys() -> PinnedKeys {
    PinnedKeys {
        primary_hex: pubkey_hex(&PRIMARY_SEED),
        secondary_hex: Some(pubkey_hex(&SECONDARY_SEED)),
    }
}

pub fn default_native_policy() -> NativeSignaturePolicy {
    NativeSignaturePolicy {
        windows_publisher_subject: "CN=Oblikovati Project".into(),
        windows_cert_thumbprint: None,
        macos_team_id: "OBKTEAM123".into(),
        macos_bundle_id: "org.oblikovati.app".into(),
    }
}

pub fn sample_manifest(version: &str, channel: UpdateChannel, payload: &[u8]) -> UpdateManifest {
    UpdateManifest {
        format: 1,
        channel,
        product_version: version.into(),
        published_at_unix: 1_796_700_000,
        application_commit: "a".repeat(40),
        minimum_from_version: Some("0.0016900.1.0".into()),
        api: PinnedDep {
            repository: "Oblikovati/Oblikovati.API".into(),
            version: "0.169.0".into(),
            revision: "b".repeat(40),
        },
        kernel: PinnedDep {
            repository: "Oblikovati/Martensite".into(),
            version: "0.18.2".into(),
            revision: "c".repeat(40),
        },
        release_notes_sha256: "d".repeat(64),
        artifacts: vec![UpdateArtifact {
            platform: "linux".into(),
            arch: "x86_64".into(),
            install_kind: "appimage".into(),
            url: "https://downloads.oblikovati.org/oblikovati.AppImage".into(),
            size_bytes: payload.len() as u64,
            sha256: sha256_hex(payload),
            product_version: None,
        }],
    }
}

#[derive(Default)]
pub struct FakeFileSystem {
    pub files: Mutex<BTreeMap<PathBuf, Vec<u8>>>,
    pub dirs: Mutex<BTreeMap<PathBuf, Vec<PathBuf>>>,
    pub env: Mutex<BTreeMap<String, String>>,
}

impl FakeFileSystem {
    pub fn put_file(&self, path: impl Into<PathBuf>, data: &[u8]) {
        self.files
            .lock()
            .unwrap()
            .insert(path.into(), data.to_vec());
    }

    pub fn set_dir(&self, path: impl Into<PathBuf>, entries: Vec<PathBuf>) {
        self.dirs.lock().unwrap().insert(path.into(), entries);
    }

    pub fn set_env(&self, key: &str, val: &str) {
        self.env.lock().unwrap().insert(key.into(), val.into());
    }
}

impl FileSystem for FakeFileSystem {
    fn exists(&self, path: &Path) -> bool {
        self.files.lock().unwrap().contains_key(path)
            || self.dirs.lock().unwrap().contains_key(path)
    }

    fn read(&self, path: &Path) -> Result<Vec<u8>, UpdaterError> {
        self.files
            .lock()
            .unwrap()
            .get(path)
            .cloned()
            .ok_or_else(|| UpdaterError::Io(format!("missing {}", path.display())))
    }

    fn write(&self, path: &Path, data: &[u8]) -> Result<(), UpdaterError> {
        self.files
            .lock()
            .unwrap()
            .insert(path.to_path_buf(), data.to_vec());
        Ok(())
    }

    fn append(&self, path: &Path, data: &[u8]) -> Result<(), UpdaterError> {
        self.files
            .lock()
            .unwrap()
            .entry(path.to_path_buf())
            .or_default()
            .extend_from_slice(data);
        Ok(())
    }

    fn file_len(&self, path: &Path) -> Result<u64, UpdaterError> {
        Ok(self.read(path)?.len() as u64)
    }

    fn rename(&self, from: &Path, to: &Path) -> Result<(), UpdaterError> {
        let data =
            self.files.lock().unwrap().remove(from).ok_or_else(|| {
                UpdaterError::Io(format!("rename source missing {}", from.display()))
            })?;
        self.files.lock().unwrap().insert(to.to_path_buf(), data);
        Ok(())
    }

    fn copy(&self, from: &Path, to: &Path) -> Result<(), UpdaterError> {
        let data = self.read(from)?;
        self.write(to, &data)
    }

    fn remove_path(&self, path: &Path) -> Result<(), UpdaterError> {
        self.files.lock().unwrap().remove(path);
        Ok(())
    }

    fn create_dir_all(&self, _path: &Path) -> Result<(), UpdaterError> {
        Ok(())
    }

    fn list_dir(&self, path: &Path) -> Result<Vec<PathBuf>, UpdaterError> {
        self.dirs
            .lock()
            .unwrap()
            .get(path)
            .cloned()
            .ok_or_else(|| UpdaterError::Io(format!("missing dir {}", path.display())))
    }

    fn env_var(&self, key: &str) -> Option<String> {
        self.env.lock().unwrap().get(key).cloned()
    }
}

#[derive(Default)]
pub struct FakeHttpTransport {
    pub bodies: Mutex<BTreeMap<String, Vec<u8>>>,
    pub support_range: bool,
}

impl FakeHttpTransport {
    pub fn put(&self, url: &str, body: Vec<u8>) {
        self.bodies.lock().unwrap().insert(url.into(), body);
    }
}

impl HttpTransport for FakeHttpTransport {
    fn get_bytes(&self, url: &str) -> Result<Vec<u8>, UpdaterError> {
        self.bodies
            .lock()
            .unwrap()
            .get(url)
            .cloned()
            .ok_or_else(|| UpdaterError::Network(format!("404 {url}")))
    }

    fn get_range(&self, url: &str, offset: u64) -> Result<RangeChunk, UpdaterError> {
        let data = self.get_bytes(url)?;
        let total = Some(data.len() as u64);
        if self.support_range && offset > 0 && (offset as usize) <= data.len() {
            return Ok(RangeChunk {
                bytes: data[offset as usize..].to_vec(),
                total_size: total,
                resumed: true,
            });
        }
        Ok(RangeChunk {
            bytes: data,
            total_size: total,
            resumed: false,
        })
    }
}

pub struct FakeClock(pub u64);

impl Clock for FakeClock {
    fn now_unix(&self) -> u64 {
        self.0
    }
}

#[derive(Default)]
pub struct FakeCommandExecutor {
    pub replies: Mutex<VecDeque<Result<CommandOutput, UpdaterError>>>,
    pub calls: Mutex<Vec<String>>,
}

impl FakeCommandExecutor {
    pub fn push_ok(&self, status: i32, stdout: &str, stderr: &str) {
        self.replies.lock().unwrap().push_back(Ok(CommandOutput {
            status,
            stdout: stdout.into(),
            stderr: stderr.into(),
        }));
    }
}

impl CommandExecutor for FakeCommandExecutor {
    fn run(&self, program: &str, args: &[&str]) -> Result<CommandOutput, UpdaterError> {
        self.calls
            .lock()
            .unwrap()
            .push(format!("{program} {}", args.join(" ")));
        self.replies.lock().unwrap().pop_front().unwrap_or_else(|| {
            Ok(CommandOutput {
                status: 1,
                stdout: String::new(),
                stderr: "not found".into(),
            })
        })
    }
}

pub struct FakeSignatureVerifier {
    pub allow: bool,
}

impl NativeSignatureVerifier for FakeSignatureVerifier {
    fn verify(
        &self,
        _origin: InstallOrigin,
        _staged_path: &Path,
        _policy: &NativeSignaturePolicy,
    ) -> Result<(), UpdaterError> {
        if self.allow {
            Ok(())
        } else {
            Err(UpdaterError::NativeSignature(
                "injected signature failure".into(),
            ))
        }
    }
}

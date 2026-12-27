// SPDX-License-Identifier: GPL-2.0-only
//! Hermetic test fakes for exercising real `RuntimeUpdater` wiring inside `DesktopRuntime`.

use crate::runtime::RuntimeUpdater;
use oblikovati_cli::{
    resolve_native_sig_policy,
    updater::{
        Clock, CommandExecutor, CommandOutput, FileSystem, HttpTransport, OriginProbe, PinnedKeys,
        RangeChunk, UpdateChannel, UpdateServiceConfig, UpdaterError,
    },
};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

const TEST_PUBKEY_HEX: &str = "d04ab232742bb4ab3a1368bd4615e4e6d0224ab71a016baf8520a332c9778737";
const TEST_MANIFEST_SIG: &str =
    "nwUE7R2reZVpVATs5GfHf6nx95srxdpzqzjkYtvZCthPVJmfRlhXaJV8KpH5jFBQbCbuAxO4Xg9znegvriOYAg==";
const TEST_MANIFEST_JSON: &str = r#"{"format":1,"channel":"stable","product_version":"0.0016900.2.0","published_at_unix":1796700000,"application_commit":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","minimum_from_version":"0.0016900.1.0","api":{"repository":"Oblikovati/Oblikovati.API","version":"0.169.0","revision":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"},"kernel":{"repository":"Oblikovati/Martensite","version":"0.18.2","revision":"cccccccccccccccccccccccccccccccccccccccc"},"release_notes_sha256":"dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd","artifacts":[{"platform":"linux","arch":"x86_64","install_kind":"appimage","url":"https://downloads.oblikovati.org/oblikovati.AppImage","size_bytes":20,"sha256":"07e2cb7e09607c1e93ab73306e353cd279096ae1d5a08909f2b22e972e0b39c3"}]}"#;

#[derive(Default)]
struct InMemoryFs {
    files: Mutex<BTreeMap<PathBuf, Vec<u8>>>,
    env: Mutex<BTreeMap<String, String>>,
}

impl FileSystem for InMemoryFs {
    fn exists(&self, p: &Path) -> bool {
        self.files.lock().unwrap().contains_key(p)
    }

    fn read(&self, p: &Path) -> Result<Vec<u8>, UpdaterError> {
        self.files
            .lock()
            .unwrap()
            .get(p)
            .cloned()
            .ok_or_else(|| UpdaterError::Io(format!("missing {}", p.display())))
    }

    fn write(&self, p: &Path, d: &[u8]) -> Result<(), UpdaterError> {
        self.files
            .lock()
            .unwrap()
            .insert(p.to_path_buf(), d.to_vec());
        Ok(())
    }

    fn append(&self, p: &Path, d: &[u8]) -> Result<(), UpdaterError> {
        self.files
            .lock()
            .unwrap()
            .entry(p.to_path_buf())
            .or_default()
            .extend_from_slice(d);
        Ok(())
    }

    fn file_len(&self, p: &Path) -> Result<u64, UpdaterError> {
        Ok(self.read(p)?.len() as u64)
    }

    fn rename(&self, a: &Path, b: &Path) -> Result<(), UpdaterError> {
        let d = self
            .files
            .lock()
            .unwrap()
            .remove(a)
            .ok_or_else(|| UpdaterError::Io("missing".into()))?;
        self.files.lock().unwrap().insert(b.to_path_buf(), d);
        Ok(())
    }

    fn copy(&self, a: &Path, b: &Path) -> Result<(), UpdaterError> {
        let d = self.read(a)?;
        self.write(b, &d)
    }

    fn remove_path(&self, p: &Path) -> Result<(), UpdaterError> {
        self.files.lock().unwrap().remove(p);
        Ok(())
    }

    fn create_dir_all(&self, _: &Path) -> Result<(), UpdaterError> {
        Ok(())
    }

    fn list_dir(&self, _: &Path) -> Result<Vec<PathBuf>, UpdaterError> {
        Ok(Vec::new())
    }

    fn env_var(&self, k: &str) -> Option<String> {
        self.env.lock().unwrap().get(k).cloned()
    }
}

struct FakeFeedHttp;

impl HttpTransport for FakeFeedHttp {
    fn get_bytes(&self, url: &str) -> Result<Vec<u8>, UpdaterError> {
        match url {
            "https://downloads.oblikovati.org/releases/stable/update-manifest.json" => {
                Ok(TEST_MANIFEST_JSON.as_bytes().to_vec())
            }
            "https://downloads.oblikovati.org/releases/stable/update-manifest.json.sig" => {
                Ok(TEST_MANIFEST_SIG.as_bytes().to_vec())
            }
            "https://downloads.oblikovati.org/oblikovati.AppImage" => {
                Ok(b"verified-appimage-v2".to_vec())
            }
            other => Err(UpdaterError::Network(format!("404 {other}"))),
        }
    }

    fn get_range(&self, url: &str, _: u64) -> Result<RangeChunk, UpdaterError> {
        let bytes = self.get_bytes(url)?;
        Ok(RangeChunk {
            total_size: Some(bytes.len() as u64),
            bytes,
            resumed: false,
        })
    }
}

struct FakeRuntimeClock;

impl Clock for FakeRuntimeClock {
    fn now_unix(&self) -> u64 {
        1_796_700_100
    }
}

struct FakeRuntimeCmd(Arc<Mutex<Vec<String>>>);

impl CommandExecutor for FakeRuntimeCmd {
    fn run(&self, prog: &str, args: &[&str]) -> Result<CommandOutput, UpdaterError> {
        self.0
            .lock()
            .unwrap()
            .push(format!("{prog} {}", args.join(" ")));
        Ok(CommandOutput {
            status: 0,
            stdout: "0.0016900.2.0\n".into(),
            stderr: String::new(),
        })
    }
}

pub(crate) fn build_test_updater(
    deb_origin: bool,
    calls: Arc<Mutex<Vec<String>>>,
) -> RuntimeUpdater {
    let fs = build_test_fs(deb_origin);
    RuntimeUpdater::with_ports(
        build_test_updater_config(),
        Box::new(fs),
        Box::new(FakeFeedHttp),
        Box::new(FakeRuntimeClock),
        Box::new(FakeRuntimeCmd(calls)),
        None,
    )
}

fn build_test_fs(deb_origin: bool) -> InMemoryFs {
    let fs = InMemoryFs::default();
    if deb_origin {
        fs.files.lock().unwrap().insert(
            PathBuf::from("/var/lib/dpkg/info/oblikovati.list"),
            b"/usr/bin/oblikovati\n".to_vec(),
        );
    } else {
        fs.env
            .lock()
            .unwrap()
            .insert("APPIMAGE".into(), "/opt/oblikovati.AppImage".into());
        fs.files
            .lock()
            .unwrap()
            .insert(PathBuf::from("/opt/oblikovati.AppImage"), b"v1".to_vec());
    }
    fs
}

fn build_test_updater_config() -> UpdateServiceConfig {
    let app = PathBuf::from("/opt/oblikovati.AppImage");
    UpdateServiceConfig {
        current_version: "0.0016900.1.0".into(),
        channel: UpdateChannel::Stable,
        manifest_url: UpdateChannel::Stable.default_manifest_url().into(),
        signature_url: UpdateChannel::Stable.default_signature_url().into(),
        min_published_at_unix: 1_796_600_000,
        pinned_keys: PinnedKeys {
            primary_hex: TEST_PUBKEY_HEX.into(),
            secondary_hex: None,
        },
        native_sig_policy: resolve_native_sig_policy(UpdateChannel::Stable),
        probe: OriginProbe {
            target_os: "linux".into(),
            exe_path: app.clone(),
            channel: UpdateChannel::Stable,
        },
        target_platform: "linux".into(),
        target_arch: "x86_64".into(),
        staging_dir: PathBuf::from("/tmp/stage"),
        active_path: app.clone(),
        backup_path: PathBuf::from("/opt/oblikovati.AppImage.bak"),
        cli_verify_path: app,
    }
}

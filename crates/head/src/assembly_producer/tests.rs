// SPDX-License-Identifier: GPL-2.0-only
use super::*;

struct FailingExecutable;
impl Read for FailingExecutable {
    fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
        Err(std::io::Error::other("unavailable executable"))
    }
}

struct InterruptedExecutable {
    interrupted: bool,
    content: &'static [u8],
}
impl Read for InterruptedExecutable {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        if !self.interrupted {
            self.interrupted = true;
            return Err(std::io::ErrorKind::Interrupted.into());
        }
        self.content.read(buffer)
    }
}

#[test]
fn producer_digest_changes_when_executable_changes() {
    let first = digest_reader(&b"first binary"[..]).unwrap();
    assert_eq!(first, digest_reader(&b"first binary"[..]).unwrap());
    assert_ne!(first, digest_reader(&b"second binary"[..]).unwrap());
    // The published value of FIPS 180-4: a new version of the package must not change the key.
    assert_eq!(
        digest_reader(&b"abc"[..]).unwrap(),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    let interrupted = InterruptedExecutable {
        interrupted: false,
        content: b"binary",
    };
    assert_eq!(
        digest_reader(interrupted).unwrap(),
        digest_reader(&b"binary"[..]).unwrap()
    );
}

#[test]
fn producer_digest_refuses_missing_or_empty_executable() {
    assert!(
        digest_reader(FailingExecutable)
            .unwrap_err()
            .contains("unavailable executable")
    );
    assert!(
        digest_reader(&b""[..])
            .unwrap_err()
            .contains("nonempty executable")
    );
}

#[test]
fn unsupported_platform_diagnostic_names_the_platform_and_reason() {
    for platform in ["windows", "macos"] {
        let error = unsupported_platform_error(platform);
        assert!(error.contains(platform), "{error}");
        assert!(
            error.contains("verified running executable handle"),
            "{error}"
        );
    }
}

#[test]
#[cfg(target_os = "linux")]
fn current_process_has_a_usable_producer_digest() {
    assert_eq!(current_executable_digest().unwrap().len(), 64);
}

#[test]
#[cfg(not(target_os = "linux"))]
fn unverifiable_running_image_is_refused() {
    let error = current_executable_digest().unwrap_err();
    assert!(
        error.contains("verified running executable handle"),
        "{error}"
    );
}

#[test]
#[ignore = "invoked by live_executable_rename_and_replacement_keeps_original_running_image_digest"]
#[cfg(target_os = "linux")]
fn helper_emit_producer_digest_after_stdin_signal() {
    use std::io::{BufRead, Write};
    let mut stdout = std::io::stdout().lock();
    writeln!(stdout, "PRODUCER_READY").unwrap();
    stdout.flush().unwrap();
    let mut line = String::new();
    std::io::stdin().lock().read_line(&mut line).unwrap();
    let digest = current_executable_digest().unwrap();
    writeln!(stdout, "PRODUCER_DIGEST={digest}").unwrap();
    stdout.flush().unwrap();
}

#[test]
#[cfg(target_os = "linux")]
fn live_executable_rename_and_replacement_keeps_original_running_image_digest() {
    use std::io::{BufRead, BufReader, Write};
    use std::process::{Command, Stdio};

    let dir = tempfile::tempdir().unwrap();
    let original_exe = std::env::current_exe().unwrap();
    let staged_exe = dir.path().join("oblikovati-producer-race-test");
    std::fs::copy(&original_exe, &staged_exe).unwrap();
    let expected_digest = digest_reader(std::fs::File::open(&staged_exe).unwrap()).unwrap();

    let mut child = Command::new(&staged_exe)
        .args([
            "--exact",
            "assembly_producer::tests::helper_emit_producer_digest_after_stdin_signal",
            "--ignored",
            "--nocapture",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();

    let mut reader = BufReader::new(child.stdout.take().unwrap());
    let mut line = String::new();
    loop {
        line.clear();
        assert!(
            reader.read_line(&mut line).unwrap() > 0,
            "child exited early"
        );
        if line.trim() == "PRODUCER_READY" {
            break;
        }
    }

    // Rename the running binary aside and replace its original path with different bytes (#3964).
    let moved_exe = dir.path().join("oblikovati-producer-race-test.moved");
    std::fs::rename(&staged_exe, &moved_exe).unwrap();
    std::fs::write(&staged_exe, b"TAMPERED_REPLACEMENT_IMAGE_BYTES").unwrap();
    let tampered_digest = digest_reader(std::fs::File::open(&staged_exe).unwrap()).unwrap();
    assert_ne!(tampered_digest, expected_digest);

    let mut stdin = child.stdin.take().unwrap();
    writeln!(stdin, "GO").unwrap();
    drop(stdin);

    let mut observed = None;
    loop {
        line.clear();
        if reader.read_line(&mut line).unwrap() == 0 {
            break;
        }
        if let Some(digest) = line.trim().strip_prefix("PRODUCER_DIGEST=") {
            observed = Some(digest.to_owned());
        }
    }
    assert!(child.wait().unwrap().success());
    assert_eq!(observed.as_deref(), Some(expected_digest.as_str()));
}

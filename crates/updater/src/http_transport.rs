// SPDX-License-Identifier: GPL-2.0-only
//! Production HTTP/HTTPS transport (`SystemHttpTransport`) with zero extra crate dependencies.

use crate::{
    error::UpdaterError,
    manifest::is_allowed_update_url,
    ports::{HttpTransport, RangeChunk},
};
use std::{
    io::{Read, Write},
    net::{SocketAddr, TcpStream},
    process::Command,
    time::Duration,
};

const HTTP_IO_TIMEOUT: Duration = Duration::from_secs(30);

/// Default OS HTTP/HTTPS transport (`TcpStream` for loopback HTTP, `curl` TLS 1.2+ for HTTPS).
#[derive(Clone, Copy, Debug, Default)]
pub struct SystemHttpTransport;

impl HttpTransport for SystemHttpTransport {
    fn get_bytes(&self, url: &str) -> Result<Vec<u8>, UpdaterError> {
        ensure_allowed_url(url)?;
        if url.starts_with("https://") {
            return curl_get_bytes(url);
        }
        loopback_http_get(url, 0).map(|chunk| chunk.bytes)
    }

    fn get_range(&self, url: &str, offset: u64) -> Result<RangeChunk, UpdaterError> {
        ensure_allowed_url(url)?;
        if url.starts_with("https://") {
            return curl_get_range(url, offset);
        }
        loopback_http_get(url, offset)
    }
}

fn ensure_allowed_url(url: &str) -> Result<(), UpdaterError> {
    if is_allowed_update_url(url) {
        return Ok(());
    }
    Err(UpdaterError::PolicyViolation(format!(
        "url {url:?}: expected https:// or loopback http://"
    )))
}

const CURL_HTTPS_BASE_ARGS: &[&str] = &[
    "--fail",
    "--silent",
    "--show-error",
    "--location",
    "--proto",
    "=https",
    "--tlsv1.2",
];

fn curl_get_bytes(url: &str) -> Result<Vec<u8>, UpdaterError> {
    let out = Command::new("curl")
        .args(CURL_HTTPS_BASE_ARGS)
        .args(["--", url])
        .output()
        .map_err(|e| UpdaterError::Network(format!("spawn curl: {e}")))?;
    if !out.status.success() {
        return Err(UpdaterError::Network(format!(
            "curl HTTPS GET {url:?} failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    Ok(out.stdout)
}

fn curl_get_range(url: &str, offset: u64) -> Result<RangeChunk, UpdaterError> {
    if offset == 0 {
        let bytes = curl_get_bytes(url)?;
        let len = bytes.len() as u64;
        return Ok(RangeChunk {
            bytes,
            total_size: Some(len),
            resumed: false,
        });
    }
    let range_hdr = format!("Range: bytes={offset}-");
    let out = run_curl_range_command(url, &range_hdr)?;
    parse_curl_range_stdout(url, offset, out)
}

fn run_curl_range_command(url: &str, range_hdr: &str) -> Result<Vec<u8>, UpdaterError> {
    let out = Command::new("curl")
        .args(CURL_HTTPS_BASE_ARGS)
        .args(["-H", range_hdr, "-w", "%{http_code}", "--", url])
        .output()
        .map_err(|e| UpdaterError::Network(format!("spawn curl: {e}")))?;
    if !out.status.success() {
        return Err(UpdaterError::Network(format!(
            "curl HTTPS Range GET {url:?} failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    Ok(out.stdout)
}

pub(crate) fn parse_curl_range_stdout(
    url: &str,
    offset: u64,
    mut stdout: Vec<u8>,
) -> Result<RangeChunk, UpdaterError> {
    let status = strip_curl_status_trailer(url, &mut stdout)?;
    let resumed = status == 206;
    let total_size = Some(if resumed {
        offset.saturating_add(stdout.len() as u64)
    } else {
        stdout.len() as u64
    });
    Ok(RangeChunk {
        bytes: stdout,
        total_size,
        resumed,
    })
}

fn strip_curl_status_trailer(url: &str, stdout: &mut Vec<u8>) -> Result<u16, UpdaterError> {
    if stdout.len() < 3 {
        return Err(UpdaterError::Network(format!(
            "curl HTTPS Range GET {url:?}: missing status trailer"
        )));
    }
    let code_bytes = stdout.split_off(stdout.len() - 3);
    let code_str = std::str::from_utf8(&code_bytes)
        .map_err(|_| UpdaterError::Network(format!("curl {url:?}: invalid status trailer")))?;
    code_str
        .parse()
        .map_err(|_| UpdaterError::Network(format!("curl {url:?}: bad status {code_str:?}")))
}

fn loopback_http_get(url: &str, offset: u64) -> Result<RangeChunk, UpdaterError> {
    let (addr, host_hdr, path) = parse_loopback_http_url(url)?;
    let mut stream = connect_loopback(&addr)?;
    send_http_request(&mut stream, &host_hdr, &path, offset)?;
    let raw = read_http_response(&mut stream)?;
    parse_http_response(url, offset, &raw)
}

pub(crate) fn parse_loopback_http_url(url: &str) -> Result<(String, String, String), UpdaterError> {
    let rest = url
        .strip_prefix("http://")
        .ok_or_else(|| UpdaterError::Network(format!("url {url:?}: expected http://")))?;
    let (authority, path) = match rest.find('/') {
        Some(idx) => (&rest[..idx], &rest[idx..]),
        None => (rest, "/"),
    };
    let addr = normalize_loopback_addr(authority)?;
    Ok((addr, authority.to_owned(), path.to_owned()))
}

fn normalize_loopback_addr(authority: &str) -> Result<String, UpdaterError> {
    if authority == "127.0.0.1" {
        return Ok("127.0.0.1:80".into());
    }
    if authority == "[::1]" {
        return Ok("[::1]:80".into());
    }
    if authority.starts_with("127.0.0.1:") || authority.starts_with("[::1]:") {
        return Ok(authority.to_owned());
    }
    Err(UpdaterError::PolicyViolation(format!(
        "authority {authority:?}: expected 127.0.0.1 or [::1]"
    )))
}

pub(crate) fn connect_loopback(addr: &str) -> Result<TcpStream, UpdaterError> {
    let sock_addr: SocketAddr = addr
        .parse()
        .map_err(|e| UpdaterError::Network(format!("parse loopback {addr:?}: {e}")))?;
    let stream = TcpStream::connect_timeout(&sock_addr, HTTP_IO_TIMEOUT)
        .map_err(|e| UpdaterError::Network(format!("connect {addr}: {e}")))?;
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_nodelay(true);
    let _ = stream.set_read_timeout(Some(HTTP_IO_TIMEOUT));
    let _ = stream.set_write_timeout(Some(HTTP_IO_TIMEOUT));
    Ok(stream)
}

fn send_http_request(
    stream: &mut TcpStream,
    host: &str,
    path: &str,
    offset: u64,
) -> Result<(), UpdaterError> {
    let mut req = format!("GET {path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n");
    if offset > 0 {
        req.push_str(&format!("Range: bytes={offset}-\r\n"));
    }
    req.push_str("\r\n");
    stream
        .write_all(req.as_bytes())
        .map_err(|e| UpdaterError::Network(format!("write HTTP request: {e}")))
}

fn read_http_response(stream: &mut TcpStream) -> Result<Vec<u8>, UpdaterError> {
    let mut buf = Vec::new();
    stream
        .read_to_end(&mut buf)
        .map_err(|e| UpdaterError::Network(format!("read HTTP response: {e}")))?;
    Ok(buf)
}

pub(crate) fn parse_http_response(
    url: &str,
    offset: u64,
    raw: &[u8],
) -> Result<RangeChunk, UpdaterError> {
    let (headers_text, body) = split_http_response(url, raw)?;
    let status = parse_status_code(url, headers_text)?;
    let (content_len, range_total) = parse_size_headers(headers_text)?;
    validate_body_len(url, body.len(), content_len)?;
    let total_size = range_total.or(content_len).or(Some(body.len() as u64));
    Ok(RangeChunk {
        bytes: body,
        total_size,
        resumed: status == 206 && offset > 0,
    })
}

fn split_http_response<'a>(url: &str, raw: &'a [u8]) -> Result<(&'a str, Vec<u8>), UpdaterError> {
    let split = find_header_end(raw)
        .ok_or_else(|| UpdaterError::Network(format!("HTTP {url:?}: missing header terminator")))?;
    let headers_text = std::str::from_utf8(&raw[..split])
        .map_err(|_| UpdaterError::Network(format!("HTTP {url:?}: non-UTF8 response headers")))?;
    Ok((headers_text, raw[split + 4..].to_vec()))
}

fn find_header_end(raw: &[u8]) -> Option<usize> {
    raw.windows(4).position(|w| w == b"\r\n\r\n")
}

fn parse_status_code(url: &str, headers: &str) -> Result<u16, UpdaterError> {
    let line = headers
        .lines()
        .next()
        .ok_or_else(|| UpdaterError::Network(format!("HTTP {url:?}: empty response")))?;
    let code_str = line
        .split_whitespace()
        .nth(1)
        .ok_or_else(|| UpdaterError::Network(format!("HTTP {url:?}: malformed status {line:?}")))?;
    let code: u16 = code_str.parse().map_err(|_| {
        UpdaterError::Network(format!("HTTP {url:?}: invalid status code {code_str:?}"))
    })?;
    if code != 200 && code != 206 {
        return Err(UpdaterError::Network(format!(
            "HTTP {url:?}: unexpected status {code}"
        )));
    }
    Ok(code)
}

fn parse_size_headers(headers: &str) -> Result<(Option<u64>, Option<u64>), UpdaterError> {
    let (mut content_len, mut range_total) = (None, None);
    for line in headers.lines().skip(1) {
        let Some((name, val)) = line.split_once(':') else {
            continue;
        };
        let key = name.trim().to_ascii_lowercase();
        let trimmed = val.trim();
        if key == "content-length" {
            content_len = Some(parse_u64_header("Content-Length", trimmed)?);
        } else if key == "content-range" {
            range_total = parse_content_range_total(trimmed);
        }
    }
    Ok((content_len, range_total))
}

fn parse_u64_header(name: &str, val: &str) -> Result<u64, UpdaterError> {
    val.parse::<u64>()
        .map_err(|_| UpdaterError::Network(format!("invalid {name} header {val:?}")))
}

fn parse_content_range_total(val: &str) -> Option<u64> {
    let (_, total) = val.rsplit_once('/')?;
    total.trim().parse::<u64>().ok()
}

fn validate_body_len(url: &str, actual: usize, expected: Option<u64>) -> Result<(), UpdaterError> {
    if let Some(len) = expected
        && actual as u64 != len
    {
        return Err(UpdaterError::Network(format!(
            "HTTP {url:?}: truncated body ({actual} of {len} bytes)"
        )));
    }
    Ok(())
}

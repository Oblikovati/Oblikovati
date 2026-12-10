// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for `SystemHttpTransport` loopback URL parsing, HTTP response validation, and curl trailers.

use super::http_transport::{
    connect_loopback, parse_curl_range_stdout, parse_http_response, parse_loopback_http_url,
};

#[test]
fn parses_loopback_urls_and_curl_range_trailers_and_http_errors() {
    let (addr, host, path) = parse_loopback_http_url("http://127.0.0.1/a/b").unwrap();
    assert_eq!(
        (addr.as_str(), host.as_str(), path.as_str()),
        ("127.0.0.1:80", "127.0.0.1", "/a/b")
    );
    let (addr6, _, _) = parse_loopback_http_url("http://[::1]/m.json").unwrap();
    assert_eq!(addr6, "[::1]:80");
    let (addr6p, _, p6) = parse_loopback_http_url("http://[::1]:9090").unwrap();
    assert_eq!((addr6p.as_str(), p6.as_str()), ("[::1]:9090", "/"));
    assert!(parse_loopback_http_url("http://127.0.0.1.evil.test/x").is_err());

    let r206 = parse_curl_range_stdout("https://x", 10, b"payload206".to_vec()).unwrap();
    assert!(r206.resumed && r206.bytes == b"payload" && r206.total_size == Some(17));
    let r200 = parse_curl_range_stdout("https://x", 10, b"fullbody200".to_vec()).unwrap();
    assert!(!r200.resumed && r200.bytes == b"fullbody" && r200.total_size == Some(8));
    assert!(parse_curl_range_stdout("https://x", 10, b"20".to_vec()).is_err());
    assert!(parse_curl_range_stdout("https://x", 10, b"abcxyz".to_vec()).is_err());

    let ok200 = parse_http_response(
        "http://127.0.0.1/f",
        5,
        b"HTTP/1.1 200 OK\r\nContent-Length: 4\r\n\r\nabcd",
    )
    .unwrap();
    assert!(!ok200.resumed && ok200.bytes == b"abcd");
    assert!(parse_http_response("http://127.0.0.1/f", 0, b"no-headers").is_err());
    assert!(parse_http_response("http://127.0.0.1/f", 0, b"HTTP/1.1 500 Err\r\n\r\n").is_err());
    assert!(
        parse_http_response(
            "http://127.0.0.1/f",
            0,
            b"HTTP/1.1 200 OK\r\nContent-Length: 10\r\n\r\nshort",
        )
        .is_err()
    );
    assert!(
        parse_http_response(
            "http://127.0.0.1/f",
            0,
            b"HTTP/1.1 200 OK\r\nContent-Length: bad\r\n\r\n",
        )
        .is_err()
    );
    assert!(connect_loopback("not-a-socket-addr").is_err());
}

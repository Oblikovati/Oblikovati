// SPDX-License-Identifier: GPL-2.0-only
//! A client of `--automation-listen` on the real window.
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Write},
    net::TcpStream,
    process::{Child, Command, Stdio},
};

/// The running application; it stops with the test.
struct Window {
    process: Child,
    lines: BufReader<TcpStream>,
}

impl Drop for Window {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}

impl Window {
    fn open() -> Self {
        let mut process = Command::new(env!("CARGO_BIN_EXE_oblikovati"))
            .args(["--automation-listen", "127.0.0.1:0"])
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut first = String::new();
        let output = process.stdout.take().unwrap();
        BufReader::new(output).read_line(&mut first).unwrap();
        let address = first.trim().strip_prefix("OBK_AUTOMATION_ADDR=").unwrap();
        let lines = BufReader::new(TcpStream::connect(address).unwrap());
        Self { process, lines }
    }

    fn call(&mut self, method: &str, params: Value) -> Result<Value, String> {
        let request = json!({"id": 7, "method": method, "params": params});
        writeln!(self.lines.get_mut(), "{request}").unwrap();
        let mut line = String::new();
        self.lines.read_line(&mut line).unwrap();
        let mut reply: Value = serde_json::from_str(&line).unwrap();
        match reply["error"].as_str() {
            Some(cause) => Err(cause.to_owned()),
            None => Ok(reply["ok"].take()),
        }
    }
}

/// Two captures of one program must show the state at their own time (#4308).
#[test]
fn a_program_captures_each_change_of_the_window() {
    let folder = tempfile::tempdir().unwrap();
    let [empty, block] = ["empty.png", "block.png"].map(|name| folder.path().join(name));
    let source = format!(
        r#"
        oblikovati.call("documents.create", {{type = "part", name = "Captured"}})
        oblikovati.call("viewport.capture", {{path = {empty:?}}})
        oblikovati.call("brep.createPrimitive", {{kind = "block", min = {{0,0,0}}, max = {{4,4,4}}}})
        oblikovati.call("viewport.capture", {{path = {block:?}}})
        print(#oblikovati.call("addins.list", {{}}).addIns)
        "#
    );
    let mut window = Window::open();
    let reply = window.call("scripts.run", json!({"source": source, "wallMs": 60000}));
    let reply = reply.unwrap();
    assert!(reply["error"].is_null(), "{reply}");
    assert_ne!(std::fs::read(empty).unwrap(), std::fs::read(block).unwrap());
}

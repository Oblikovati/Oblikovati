// SPDX-License-Identifier: GPL-2.0-only
//! The graphics of a client of the automation server go away with its connection (#4389).

use super::{DesktopRuntime, dummy_capture};
use crate::runtime::wire_server::{AutomationTcpServer, WireResponse, dispatch_wire_request};
use oblikovati_api::wire::{
    METHOD_CLIENT_GRAPHICS_LIST, METHOD_CLIENT_GRAPHICS_SET, METHOD_DOCUMENTS_CREATE,
};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Write},
    net::TcpStream,
    time::{Duration, Instant},
};

const LIMIT: Duration = Duration::from_secs(10);

struct ServedDesktop {
    desktop: DesktopRuntime<MemoryDocumentFiles>,
    server: AutomationTcpServer,
}

impl ServedDesktop {
    fn connect(&self) -> TcpStream {
        TcpStream::connect(self.server.local_addr()).unwrap()
    }

    /// Send one request and serve it as the frame loop does.
    fn ask(&mut self, client: &mut TcpStream, method: &str, params: Value) -> Value {
        let request = json!({"id": 1, "method": method, "params": params});
        writeln!(client, "{request}").unwrap();
        let end = Instant::now() + LIMIT;
        let pending = loop {
            if let Some(pending) = self.server.drain_pending().pop() {
                break pending;
            }
            assert!(Instant::now() < end, "no request arrived for {method}");
            std::thread::sleep(Duration::from_millis(2));
        };
        let reply = dispatch_wire_request(&mut self.desktop, &pending.request, &mut dummy_capture);
        self.server.finish(pending, reply, &[]);
        let mut line = String::new();
        BufReader::new(client).read_line(&mut line).unwrap();
        let reply: WireResponse = serde_json::from_str(&line).unwrap();
        reply.ok.unwrap_or_else(|| panic!("{method}: {line}"))
    }

    fn groups(&mut self, client: &mut TcpStream) -> Vec<Value> {
        let listed = self.ask(client, METHOD_CLIENT_GRAPHICS_LIST, json!({}));
        let groups = listed["groups"].as_array().unwrap().iter();
        groups.map(|group| group["clientId"].clone()).collect()
    }
}

#[test]
fn a_closed_connection_takes_only_its_own_graphics_away() {
    let _lease = crate::test_context::acquire();
    let mut served = ServedDesktop {
        desktop: DesktopRuntime::new(MemoryDocumentFiles::default(), "0.1.0").unwrap(),
        server: AutomationTcpServer::bind("127.0.0.1:0").unwrap(),
    };
    let (mut gone, mut stays) = (served.connect(), served.connect());
    let part = json!({"type": "part", "name": "Study"});
    served.ask(&mut stays, METHOD_DOCUMENTS_CREATE, part);
    let group = |name: &str| json!({"clientId": name, "nodes": []});
    served.ask(&mut gone, METHOD_CLIENT_GRAPHICS_SET, group("fea"));
    served.ask(&mut stays, METHOD_CLIENT_GRAPHICS_SET, group("cam"));
    assert!(served.server.take_left_graphics().is_empty());
    drop(gone);
    let end = Instant::now() + LIMIT;
    let left = loop {
        let left = served.server.take_left_graphics();
        if !left.is_empty() {
            break left;
        }
        assert!(Instant::now() < end, "the server did not see the end");
        std::thread::sleep(Duration::from_millis(2));
    };
    served.desktop.workspace_mut().forget_client_graphics(&left);
    assert_eq!(served.groups(&mut stays), ["cam"]);
}

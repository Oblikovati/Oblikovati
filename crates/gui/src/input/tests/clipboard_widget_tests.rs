// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::GuiClipboard;
use oblikovati_viewport::{
    NativeClipboardEndpoint, NativeClipboardOptions, ViewportClipboard, ViewportWake,
};
use rustix::event::{PollFd, PollFlags, Timespec, poll};
use std::{
    io::{BufRead, BufReader},
    process::{Child, Command, Stdio},
    rc::Rc,
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

struct PrivateX11Display {
    child: Child,
    display: String,
}

impl PrivateX11Display {
    fn open() -> Self {
        let program = std::env::var_os("OBLIKOVATI_XVFB_BINARY").unwrap_or_else(|| "Xvfb".into());
        let mut child = Command::new(&program)
            .args([
                "-displayfd",
                "1",
                "-screen",
                "0",
                "640x480x24",
                "-nolisten",
                "tcp",
                "-noreset",
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("expected Xvfb or OBLIKOVATI_XVFB_BINARY");
        let output = child.stdout.take().expect("expected Xvfb stdout pipe");
        let timeout = Timespec::try_from(Duration::from_secs(3)).unwrap();
        let mut fds = [PollFd::new(&output, PollFlags::IN)];
        poll(&mut fds, Some(&timeout)).expect("expected ready Xvfb pipe");
        assert!(fds[0].revents().contains(PollFlags::IN));
        let mut line = String::new();
        BufReader::new(output).read_line(&mut line).unwrap();
        let number: u32 = line.trim().parse().expect("expected Xvfb display number");
        Self {
            child,
            display: format!(":{number}"),
        }
    }
}

impl Drop for PrivateX11Display {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
enum WidgetPeerCommand {
    Read(mpsc::SyncSender<Result<Option<String>, String>>),
    Stop,
}
struct NativeWidgetClipboardPeer {
    commands: mpsc::Sender<WidgetPeerCommand>,
    wake: ViewportWake,
    thread: Option<thread::JoinHandle<()>>,
}
impl NativeWidgetClipboardPeer {
    fn open(display: String, text: String) -> Self {
        let (commands, received) = mpsc::channel();
        let (ready, startup) = mpsc::sync_channel(1);
        let wake = ViewportWake::new().unwrap();
        let owner_wake = wake.clone();
        let thread =
            thread::spawn(move || run_widget_peer(display, text, received, owner_wake, ready));
        startup.recv_timeout(Duration::from_secs(2)).unwrap();
        Self {
            commands,
            wake,
            thread: Some(thread),
        }
    }
    fn read_from_widget(&self, owner: &NativeClipboardEndpoint) -> Option<String> {
        let (reply, received) = mpsc::sync_channel(1);
        self.commands.send(WidgetPeerCommand::Read(reply)).unwrap();
        self.wake.wake().unwrap();
        let deadline = Instant::now() + Duration::from_secs(2);
        let wake = ViewportWake::new().unwrap();
        loop {
            assert!(
                Instant::now() < deadline,
                "widget clipboard: expected complete peer read before deadline"
            );
            owner.service_pending(32).unwrap();
            if let Ok(reply) = received.try_recv() {
                return reply.unwrap();
            }
            owner
                .wait_events(&wake, Some(Duration::from_millis(10)))
                .unwrap();
        }
    }
}
impl Drop for NativeWidgetClipboardPeer {
    fn drop(&mut self) {
        self.commands.send(WidgetPeerCommand::Stop).unwrap();
        self.wake.wake().unwrap();
        self.thread.take().unwrap().join().unwrap();
    }
}
fn widget_clipboard_options() -> NativeClipboardOptions {
    NativeClipboardOptions {
        byte_limit: 4096,
        target_limit: 64,
        chunk_limit: 64,
        transfer_limit: 16,
        transfer_timeout: Duration::from_secs(1),
    }
}
fn run_widget_peer(
    display: String,
    text: String,
    commands: mpsc::Receiver<WidgetPeerCommand>,
    wake: ViewportWake,
    ready: mpsc::SyncSender<()>,
) {
    let endpoint =
        NativeClipboardEndpoint::connect(Some(&display), widget_clipboard_options()).unwrap();
    endpoint.publish_text(&text).unwrap();
    ready.send(()).unwrap();
    loop {
        match commands.try_recv() {
            Ok(WidgetPeerCommand::Read(reply)) => {
                reply.send(endpoint.read_text()).unwrap();
                continue;
            }
            Ok(WidgetPeerCommand::Stop) | Err(mpsc::TryRecvError::Disconnected) => return,
            Err(mpsc::TryRecvError::Empty) => {}
        }
        endpoint.service_pending(32).unwrap();
        endpoint.wait_events(&wake, None).unwrap();
    }
}
fn widget_shortcut(context: &mut Context, text: &mut String, key: GuiKey) {
    hold_widget_shortcut(context, text, key);
    let released = [
        GuiInputEvent::Key {
            key,
            pressed: false,
        },
        GuiInputEvent::Modifiers(Default::default()),
    ];
    widget_frame(context, &released, text, false);
    widget_frame(context, &[], text, false);
}
fn hold_widget_shortcut(context: &mut Context, text: &mut String, key: GuiKey) {
    // ImGui 1.89.2 routes shortcuts for the next frame; native Control presses precede letter presses.
    let modifiers = GuiModifiers {
        control: true,
        ..Default::default()
    };
    widget_frame(context, &[GuiInputEvent::Modifiers(modifiers)], text, false);
    widget_frame(
        context,
        &[GuiInputEvent::Key { key, pressed: true }],
        text,
        false,
    );
}
#[test]
fn real_text_widget_pastes_copies_and_cuts_native_unicode_without_touching_the_desktop_clipboard() {
    let server = PrivateX11Display::open();
    let peer = NativeWidgetClipboardPeer::open(server.display.clone(), "é🙂".into());
    let endpoint = Rc::new(
        NativeClipboardEndpoint::connect(Some(&server.display), widget_clipboard_options())
            .unwrap(),
    );
    let clipboard = GuiClipboard::new(endpoint.clone(), 4096).unwrap();
    let mut context = input_probe_context();
    context.set_clipboard_backend(clipboard.clone());
    let mut text = String::new();
    focus_text_probe(&mut context, &mut text);
    widget_shortcut(&mut context, &mut text, GuiKey::V);
    assert_eq!(text, "é🙂");
    verify_widget_copy_cut_and_paste(&mut context, &mut text, &peer, &endpoint);
    assert_eq!(clipboard.issue(), None);
}
fn verify_widget_copy_cut_and_paste(
    context: &mut Context,
    text: &mut String,
    peer: &NativeWidgetClipboardPeer,
    endpoint: &NativeClipboardEndpoint,
) {
    widget_shortcut(context, text, GuiKey::A);
    widget_shortcut(context, text, GuiKey::C);
    assert_eq!(peer.read_from_widget(endpoint).as_deref(), Some("é🙂"));
    widget_shortcut(context, text, GuiKey::X);
    assert_eq!(text, "");
    assert_eq!(peer.read_from_widget(endpoint).as_deref(), Some("é🙂"));
    widget_shortcut(context, text, GuiKey::V);
    assert_eq!(text, "é🙂");
}

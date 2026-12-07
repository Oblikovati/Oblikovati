// SPDX-License-Identifier: GPL-2.0-only
use super::{TitlePublication, Window};
use crate::x11::{NativeWindow, NativeX11};
use martensite_tkservice::aspect::AspectWindow;
use x11rb::{
    connection::Connection,
    protocol::{Event, xproto::*},
    rust_connection::RustConnection,
    wrapper::ConnectionExt as _,
};

#[test]
fn failed_title_dispatch_does_not_qualify_the_replacement_title_or_target() {
    let cache = TitlePublication::default();
    cache.store(17, "Before", || Ok(())).unwrap();
    let retry = cache.store(17, "After", || Err("write refused".into()));
    assert_eq!(retry, Err("write refused".into()));
    assert!(cache.contains(17, "Before"));
    assert!(!cache.contains(17, "After"));
    assert!(!cache.contains(18, "Before"));
    cache.store(17, "After", || Ok(())).unwrap();
    assert!(cache.contains(17, "After"));
}

#[test]
fn x11_automatic_title_publishes_once_per_window_and_explicit_write_repairs() {
    let first = native_window();
    let second = native_window();
    let (observer, _) = x11rb::connect(None).unwrap();
    let a = watch(&observer, &first);
    let b = watch(&observer, &second);
    assert_ne!(a, b);
    expect_writes(&observer, &first, "Shared title", 1);
    expect_writes(&observer, &first, "Shared title", 0);
    expect_writes(&observer, &second, "Shared title", 1);
    expect_writes(&observer, &first, "Updated title", 1);
    assert!(first.publish_owned_title("invalid\0title").is_err());
    expect_writes(&observer, &first, "Updated title", 0);
    first.set_title("Updated title").unwrap();
    assert_eq!(first.title().unwrap(), "Updated title");
    assert_eq!(title_events(&observer), [Window::from(a)]);
    repair_from_foreign_title(&observer, &first, a);
    first.set_title("Explicit replacement").unwrap();
    assert_eq!(first.title().unwrap(), "Explicit replacement");
    assert_eq!(title_events(&observer), [Window::from(a)]);
    expect_writes(&observer, &first, "Updated title", 1);
    assert_eq!(second.title().unwrap(), "Shared title");
}

#[test]
fn x11_cached_title_cannot_admit_an_orphaned_native_target() {
    let mut window = native_window();
    window.publish_owned_title("Retained title").unwrap();
    let native = std::mem::take(&mut window.window);
    assert!(window.publish_owned_title("Retained title").is_err());
    assert!(window.set_title("Another title").is_err());
    window.window = native;
    let display = std::mem::take(&mut window.display);
    assert!(window.publish_owned_title("Retained title").is_err());
    window.display = display;
    assert_eq!(window.title().unwrap(), "Retained title");
}

fn native_window() -> NativeWindow {
    NativeWindow::create(
        NativeX11::open().unwrap(),
        "Oblikovati title fixture",
        [64, 48],
        true,
    )
    .unwrap()
}

fn watch(observer: &RustConnection, subject: &NativeWindow) -> u32 {
    let id = u32::try_from(subject.window.native_handle()).unwrap();
    let mask = ChangeWindowAttributesAux::new().event_mask(EventMask::PROPERTY_CHANGE);
    observer
        .change_window_attributes(id, &mask)
        .unwrap()
        .check()
        .unwrap();
    id
}

fn expect_writes(observer: &RustConnection, subject: &NativeWindow, title: &str, count: usize) {
    subject.publish_owned_title(title).unwrap();
    // A reply on the writer precedes the observer's round trip on its own connection.
    assert_eq!(subject.title().unwrap(), title);
    assert_eq!(
        title_events(observer),
        vec![subject.window.native_handle(); count]
    );
}

fn repair_from_foreign_title(observer: &RustConnection, subject: &NativeWindow, id: u32) {
    observer
        .change_property8(
            PropMode::REPLACE,
            id,
            AtomEnum::WM_NAME,
            AtomEnum::STRING,
            b"Foreign title",
        )
        .unwrap()
        .check()
        .unwrap();
    assert_eq!(title_events(observer), [Window::from(id)]);
    assert_eq!(subject.title().unwrap(), "Foreign title");
    subject.set_title("Updated title").unwrap();
    assert_eq!(subject.title().unwrap(), "Updated title");
    assert_eq!(title_events(observer), [Window::from(id)]);
    expect_writes(observer, subject, "Updated title", 0);
}

fn title_events(observer: &RustConnection) -> Vec<Window> {
    observer.get_input_focus().unwrap().reply().unwrap();
    let mut windows = Vec::new();
    while let Some(event) = observer.poll_for_event().unwrap() {
        if let Event::PropertyNotify(event) = event
            && event.atom == u32::from(AtomEnum::WM_NAME)
        {
            windows.push(Window::from(event.window));
        }
    }
    windows
}

// SPDX-License-Identifier: GPL-2.0-only
macro_rules! owned_keyboard_keys {
    ($($key:ident),+ $(,)?) => {
        /// Named keyboard positions shared by the native and GUI input boundaries.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum PhysicalKey { $($key),+ }
        impl PhysicalKey {
            /// Enumerate the admitted keys; example: `PhysicalKey::ALL.contains(&key)`.
            pub const ALL: &[Self] = &[$(Self::$key),+];
        }
    };
}
/// Expand the single admitted key inventory into an internal adapter.
/// Example: `oblikovati_viewport::viewport_keyboard_keys!(native_gui_keys)` builds a key map.
#[macro_export]
macro_rules! viewport_keyboard_keys {
    ($adapter:ident) => {
        $adapter!(
            Tab,
            LeftArrow,
            RightArrow,
            UpArrow,
            DownArrow,
            PageUp,
            PageDown,
            Home,
            End,
            Insert,
            Delete,
            Backspace,
            Space,
            Enter,
            Escape,
            LeftCtrl,
            LeftShift,
            LeftAlt,
            LeftSuper,
            RightCtrl,
            RightShift,
            RightAlt,
            RightSuper,
            Menu,
            Alpha0,
            Alpha1,
            Alpha2,
            Alpha3,
            Alpha4,
            Alpha5,
            Alpha6,
            Alpha7,
            Alpha8,
            Alpha9,
            A,
            B,
            C,
            D,
            E,
            F,
            G,
            H,
            I,
            J,
            K,
            L,
            M,
            N,
            O,
            P,
            Q,
            R,
            S,
            T,
            U,
            V,
            W,
            X,
            Y,
            Z,
            F1,
            F2,
            F3,
            F4,
            F5,
            F6,
            F7,
            F8,
            F9,
            F10,
            F11,
            F12,
            Apostrophe,
            Comma,
            Minus,
            Period,
            Slash,
            Semicolon,
            Equal,
            LeftBracket,
            Backslash,
            RightBracket,
            GraveAccent,
            CapsLock,
            ScrollLock,
            NumLock,
            PrintScreen,
            Pause,
            Keypad0,
            Keypad1,
            Keypad2,
            Keypad3,
            Keypad4,
            Keypad5,
            Keypad6,
            Keypad7,
            Keypad8,
            Keypad9,
            KeypadDecimal,
            KeypadDivide,
            KeypadMultiply,
            KeypadSubtract,
            KeypadAdd,
            KeypadEnter,
            KeypadEqual,
        );
    };
}
crate::viewport_keyboard_keys!(owned_keyboard_keys);

impl PhysicalKey {
    /// Return the key token used in shortcuts; example: `PhysicalKey::Alpha1.chord_token() == "1"`.
    pub fn chord_token(self) -> String {
        let name = format!("{self:?}");
        name.strip_prefix("Alpha").unwrap_or(&name).to_owned()
    }
}

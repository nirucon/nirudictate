//! The panel's keys: one table for what a key does and for the help
//! overlay (`?`, `F1`), so the two cannot drift apart. These are the keys
//! of the panel window only; the dictation shortcuts are the service's
//! (Shortcut & Mode, Agent mode and Voice commands tabs) and are not here.
use crate::gui::ui::Key;
use nirukit::keys::{Keymap, Standard};
use nirukit::shell::KeyEv;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum K {
    Help,
    /// Esc: a drop-down list, a text field, a question (delete a model,
    /// clear the history), else nothing (the panel is not transient).
    Close,
    Quit,
    PageUp,
    PageDown,
}

pub fn table() -> Keymap<K> {
    Keymap::new()
        .standard(Standard {
            help: K::Help,
            close: K::Close,
            quit: Some(K::Quit),
            close_window: None,
            find: None,
        })
        .section("Panel")
        .bind("PgUp, ~Shift+PgUp", K::PageUp, "Scroll up a page")
        .bind("PgDn, ~Shift+PgDn", K::PageDown, "Scroll down a page")
}

/// The panel's key as NIRUKIT's key event.
pub fn ev(k: &Key) -> KeyEv {
    KeyEv {
        sym: k.sym,
        ctrl: k.ctrl,
        shift: k.shift,
        alt: k.alt,
        logo: k.sup,
        base: k.base,
        ch: nirukit::shell::keysym_char(k.sym),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(sym: u32, base: u32, ctrl: bool, shift: bool, sup: bool) -> Key {
        Key {
            sym,
            base,
            ctrl,
            shift,
            alt: false,
            sup,
            text: None,
        }
    }

    #[test]
    fn the_key_table_is_sound() {
        let t = table();
        assert!(t.problems().is_empty(), "{:?}", t.problems());
        assert_eq!(t.keys_for(K::Help), "?, F1");
        assert_eq!(t.keys_for(K::Quit), "Ctrl+Q, Ctrl+W");
    }

    #[test]
    fn keys_map_and_super_is_never_an_in_app_key() {
        let t = table();
        assert_eq!(
            t.lookup(&ev(&key(0x3f, 0x2f, false, true, false))),
            Some(K::Help)
        );
        assert_eq!(
            t.lookup(&ev(&key(0xffbe, 0xffbe, false, false, false))),
            Some(K::Help)
        );
        assert_eq!(
            t.lookup(&ev(&key(0x71, 0x71, true, false, false))),
            Some(K::Quit)
        );
        assert_eq!(
            t.lookup(&ev(&key(0x77, 0x77, true, false, false))),
            Some(K::Quit)
        );
        assert_eq!(
            t.lookup(&ev(&key(0xff55, 0xff55, false, false, false))),
            Some(K::PageUp)
        );
        assert_eq!(
            t.lookup(&ev(&key(0xff56, 0xff56, false, false, false))),
            Some(K::PageDown)
        );
        assert_eq!(
            t.lookup(&ev(&key(0xff55, 0xff55, false, true, false))),
            Some(K::PageUp)
        );
        assert_eq!(
            t.lookup(&ev(&key(0xff56, 0xff56, false, true, false))),
            Some(K::PageDown)
        );
        // Super+Alt+Space and friends belong to the service and NIRUWM.
        assert_eq!(
            t.lookup(&ev(&key(0xffbe, 0xffbe, false, false, true))),
            None
        );
        assert_eq!(t.lookup(&ev(&key(0x20, 0x20, false, false, true))), None);
    }
}

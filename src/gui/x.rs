//! The X11 side of the control panel on NIRUKIT's window
//! ([`nirukit::x::X`]: the window, MIT-SHM, the keyboard map, cursors, the
//! CLIPBOARD). Kept here: the HiDPI scale, keysyms with the XKB group, the
//! service-state atom and the paste answer with `text/plain`.
use nirukit::x::{Kind, Spec};
pub use nirukit::x::{Pointer as Cursor, Res};
use x11rb::connection::Connection;
use x11rb::properties::WmSizeHints;
use x11rb::protocol::xproto::*;
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;

pub struct X {
    pub k: nirukit::x::X,
    /// `_NIRUDICTATE_STATE` on the root window: the service's state.
    pub dictate_state: Atom,
    text_plain: Atom,
    /// The text this window offers on CLIPBOARD.
    pub clip_text: Option<String>,
    /// The size the window was created with, in pixels.
    pub size: (u16, u16),
}

impl std::ops::Deref for X {
    type Target = nirukit::x::X;
    fn deref(&self) -> &Self::Target {
        &self.k
    }
}

impl std::ops::DerefMut for X {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.k
    }
}

impl X {
    /// Open a window of `logical` points (scaled by Xft.dpi); returns the
    /// connection and the scale factor.
    pub fn open(logical: (f32, f32), min: (f32, f32), title: &str) -> Res<(Self, f32)> {
        if std::env::var_os("NIRUDICTATE_NO_SHM").is_some() {
            // The old switch still works (NIRUKIT reads NIRU_NO_SHM).
            std::env::set_var("NIRU_NO_SHM", "1");
        }
        let (c, screen) = x11rb::connect(None)?;
        let root = c.setup().roots[screen].root;
        // The scale and this window's own atoms in one round trip.
        let (scale, dictate_state, text_plain) = {
            let rm = resource_manager(&c, root);
            let a = c.intern_atom(false, b"_NIRUDICTATE_STATE")?;
            let b = c.intern_atom(false, b"text/plain;charset=utf-8")?;
            let scale = scale_from(rm.and_then(|r| r.reply().ok()), || {
                nirukit::look::physical_dpi(&c, screen)
            });
            nirukit::look::set_scale(scale);
            (scale, a.reply()?.atom, b.reply()?.atom)
        };
        let px = |v: f32| (v * scale).round().clamp(1.0, 16000.0) as u16;
        let (w, h) = (px(logical.0), px(logical.1));
        let min = (px(min.0), px(min.1));
        let k = nirukit::x::X::open_with(
            c,
            screen,
            &Spec {
                pos: (0, 0),
                size: (w, h),
                min: (min.0 as i32, min.1 as i32),
                title,
                class: "nirudictate",
                kind: Kind::Normal,
            },
        )?;
        let hints = WmSizeHints {
            min_size: Some((min.0 as i32, min.1 as i32)),
            size: Some((
                x11rb::properties::WmSizeHintsSpecification::ProgramSpecified,
                w as i32,
                h as i32,
            )),
            ..Default::default()
        };
        hints.set_normal_hints(&k.c, k.win)?;
        Ok((
            X {
                k,
                dictate_state,
                text_plain,
                clip_text: None,
                size: (w, h),
            },
            scale,
        ))
    }

    /// `_NET_WM_ICON` from straight RGBA pixels.
    pub fn set_rgba_icon(&self, w: u32, h: u32, rgba: &[u8]) -> Res<()> {
        let data = rgba
            .as_chunks::<4>()
            .0
            .iter()
            .map(|p| {
                ((p[3] as u32) << 24) | ((p[0] as u32) << 16) | ((p[1] as u32) << 8) | p[2] as u32
            })
            .collect();
        self.k.set_icon(&[(w, h, data)])
    }

    fn keysym_at(&self, keycode: u8, col: usize) -> u32 {
        let (min, per, keysyms) = self.k.keymap();
        let idx = (keycode.saturating_sub(min)) as usize * per as usize;
        if col >= per as usize {
            return 0;
        }
        keysyms.get(idx + col).copied().unwrap_or(0)
    }

    /// The keysym of a key with Shift/Lock, the XKB group (bits 13-14) and
    /// AltGr (level 3, columns 4/5).
    pub fn keysym_of(&self, keycode: u8, state: u16) -> u32 {
        let shift = (state & u16::from(KeyButMask::SHIFT) != 0)
            ^ (state & u16::from(KeyButMask::LOCK) != 0);
        let altgr = state & u16::from(KeyButMask::MOD5) != 0;
        let group = ((state >> 13) & 3) as usize;
        let base_col = if altgr {
            4
        } else if group > 0 {
            2
        } else {
            0
        };
        let k = self.keysym_at(keycode, base_col + usize::from(shift));
        if k != 0 {
            return k;
        }
        let base = self.keysym_at(keycode, base_col);
        if base != 0 {
            if shift && (0x61..=0x7a).contains(&base) {
                return base - 0x20;
            }
            return base;
        }
        self.keysym_at(keycode, usize::from(shift && altgr))
            .max(self.keysym_at(keycode, 0))
    }

    /// The unshifted keysym (for recording a shortcut).
    pub fn base_keysym(&self, keycode: u8) -> u32 {
        self.keysym_at(keycode, 0)
    }

    // ── clipboard ──────────────────────────────────────────────────────

    /// Offer `text` on CLIPBOARD.
    pub fn copy(&mut self, text: String) {
        self.clip_text = Some(text);
        let _ = self.k.own_clipboard();
    }

    /// Ask the CLIPBOARD owner for text; the answer is a SelectionNotify.
    pub fn request_paste(&self) {
        let _ = self.k.request_clipboard();
    }

    pub fn take_paste(&self, e: &SelectionNotifyEvent) -> Option<String> {
        if e.property == x11rb::NONE {
            return None;
        }
        self.k.take_selection()
    }

    /// Answer another program's paste request with our text.
    pub fn answer(&self, e: &SelectionRequestEvent) {
        let c = &self.k.c;
        let a = &self.k.atoms;
        let mut prop = if e.property == x11rb::NONE {
            e.target
        } else {
            e.property
        };
        let text = self.clip_text.as_deref().unwrap_or("");
        let string = u32::from(AtomEnum::STRING);
        if e.selection != a.clipboard || self.clip_text.is_none() {
            prop = x11rb::NONE;
        } else if e.target == a.targets {
            let t = [a.targets, a.utf8, self.text_plain, string];
            let _ = c.change_property32(PropMode::REPLACE, e.requestor, prop, AtomEnum::ATOM, &t);
        } else if e.target == a.utf8 || e.target == self.text_plain || e.target == string {
            let _ = c.change_property8(
                PropMode::REPLACE,
                e.requestor,
                prop,
                e.target,
                text.as_bytes(),
            );
        } else {
            prop = x11rb::NONE;
        }
        let ev = SelectionNotifyEvent {
            response_type: SELECTION_NOTIFY_EVENT,
            sequence: 0,
            time: e.time,
            requestor: e.requestor,
            selection: e.selection,
            target: e.target,
            property: prop,
        };
        let _ = c.send_event(false, e.requestor, EventMask::NO_EVENT, ev);
        let _ = c.flush();
    }
}

type Cookie<'a> = x11rb::cookie::Cookie<'a, RustConnection, GetPropertyReply>;

fn resource_manager(c: &RustConnection, root: Window) -> Option<Cookie<'_>> {
    if std::env::var("NIRUDICTATE_SCALE")
        .ok()
        .and_then(|v| v.parse::<f32>().ok())
        .is_some()
    {
        return None;
    }
    c.get_property(
        false,
        root,
        AtomEnum::RESOURCE_MANAGER,
        AtomEnum::STRING,
        0,
        1 << 16,
    )
    .ok()
}

/// The HiDPI scale: `NIRUDICTATE_SCALE` (as before), else the suite's rule
/// (`NIRU_UI_SCALE`, `ui_scale` in `~/.config/niruwm/appearance.toml`, else
/// `Xft.dpi` / 96, else 1), as every NIRUKIT app finds it. From `Xft.dpi`
/// the panel keeps its wider range (0.5 to 4) so no screen changes.
fn scale_from(r: Option<GetPropertyReply>, physical: impl FnOnce() -> Option<f32>) -> f32 {
    if let Some(v) = std::env::var("NIRUDICTATE_SCALE")
        .ok()
        .and_then(|v| v.parse::<f32>().ok())
    {
        return v.clamp(0.5, 4.0);
    }
    use nirukit::look;
    // Only a value that reads as a number counts as set.
    let env = std::env::var("NIRU_UI_SCALE")
        .ok()
        .filter(|v| v.trim().parse::<f32>().is_ok());
    let setting = if env.is_none() {
        std::fs::read_to_string(nirukit::theme::config_home().join("niruwm/appearance.toml"))
            .ok()
            .and_then(|t| look::parse_setting(&t))
    } else {
        None
    };
    let xft = r.and_then(|r| look::parse_xft_dpi(&String::from_utf8_lossy(&r.value)));
    if env.is_some() || setting.is_some() {
        return look::scale_from(env.as_deref(), setting, xft, physical);
    }
    xft.map_or(1.0, |dpi| (dpi / 96.0).clamp(0.5, 4.0))
}

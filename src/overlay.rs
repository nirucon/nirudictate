//! The recording overlay: a small pill at the bottom centre of the screen with
//! a pulsing dot, a level meter and the elapsed time while recording, and a
//! quiet animation while transcribing. It exists only while it is visible.
//!
//! It is drawn in software into a 32-bit window (with a compositor the corners
//! are smooth and slightly transparent; without one the window is shaped), so
//! the service needs no GPU context and stays a few megabytes in size. Clicks
//! pass through it, and it never takes focus. The picture and the window are
//! NIRUKIT's ([`nirukit::overlay`]); what the pill shows is drawn here.
use crate::color::Color32;
use crate::theme::Palette;
pub use nirukit::overlay::Picture as Canvas;
use nirukit::text::Text;
use x11rb::connection::Connection;
use x11rb::protocol::xproto::ConnectionExt;
use x11rb::rust_connection::RustConnection;

#[derive(Clone, Debug, PartialEq)]
pub enum View {
    Recording {
        seconds: f32,
        levels: Vec<f32>,
        language: String,
        holding: bool,
        /// Agent mode: `AI` (and `NEW` for a new conversation) by the language.
        agent: bool,
        fresh: bool,
        /// Command mode: `CMD` by the language.
        command: bool,
    },
    Transcribing {
        phase: f32,
    },
    /// A box that waits for Enter or Esc: the agent's transcript (sent by
    /// itself when `left` reaches 0) or a dangerous voice command.
    Confirm {
        title: String,
        text: String,
        hint: String,
        /// Share of the waiting time left, 1 → 0; None draws no countdown.
        left: Option<f32>,
        /// A warning (red dot): the command closes or powers something off.
        warning: bool,
    },
    /// Agent mode: handing the message to opencode.
    Sending {
        phase: f32,
    },
    Message {
        text: String,
        error: bool,
    },
}

/// Break `text` into at most `max` lines of `width` pixels; the last line
/// ends with an ellipsis when text is left over.
pub fn wrap(font: &Text, size: f32, text: &str, width: f32, max: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut line = String::new();
    let mut words = text.split_whitespace().peekable();
    let mut cut = false;
    while let Some(word) = words.next() {
        let candidate = if line.is_empty() {
            word.to_string()
        } else {
            format!("{line} {word}")
        };
        if text_width(font, size, &candidate) <= width || line.is_empty() {
            line = candidate;
            continue;
        }
        lines.push(std::mem::take(&mut line));
        if lines.len() == max {
            cut = true;
            break;
        }
        line = word.to_string();
        if words.peek().is_none() {
            break;
        }
    }
    if !cut && !line.is_empty() {
        if lines.len() == max {
            cut = true;
        } else {
            lines.push(line);
        }
    }
    // A single word longer than the line, or text left over: shorten.
    for (i, l) in lines.iter_mut().enumerate() {
        let last = i + 1 == max;
        if text_width(font, size, l) > width || (last && cut) {
            let mut t: String = l.clone();
            while !t.is_empty() && text_width(font, size, &format!("{t}…")) > width {
                t.pop();
            }
            *l = format!("{}…", t.trim_end());
        }
    }
    lines
}

struct Colors {
    bg: [f32; 4],
    border: [f32; 4],
    fg: [f32; 4],
    muted: [f32; 4],
    accent: [f32; 4],
    red: [f32; 4],
}

fn rgba(c: Color32, a: f32) -> [f32; 4] {
    nirukit::overlay::rgba(c.rgb(), a)
}

impl Colors {
    fn from(p: &Palette, translucent: bool) -> Self {
        let red = if p.light {
            Color32::from_rgb(196, 43, 43)
        } else {
            Color32::from_rgb(235, 87, 87)
        };
        Self {
            bg: rgba(p.panel, if translucent { 0.94 } else { 1.0 }),
            border: rgba(p.border_hi, 1.0),
            fg: rgba(p.foreground, 1.0),
            muted: rgba(p.muted, 1.0),
            accent: rgba(p.accent, 1.0),
            red: rgba(red, 1.0),
        }
    }
}

pub fn text_width(font: &Text, size: f32, text: &str) -> f32 {
    font.width_precise(text, size)
}

pub fn format_time(seconds: f32) -> String {
    let s = seconds.max(0.0) as u32;
    format!("{}:{:02}", s / 60, s % 60)
}

/// Draw one frame of the pill. Pure, so it is unit tested and screenshot-able.
pub fn render(
    view: &View,
    palette: &Palette,
    font: &Text,
    scale: f32,
    translucent: bool,
) -> Canvas {
    let colors = Colors::from(palette, translucent);
    let s = scale;
    if let View::Confirm {
        title,
        text,
        hint,
        left,
        warning,
    } = view
    {
        return render_confirm(title, text, hint, *left, *warning, &colors, font, s);
    }
    let h = (44.0 * s).round();
    let w = match view {
        View::Message { text, .. } => {
            (text_width(font, 15.0 * s, text) + 56.0 * s).clamp(160.0 * s, 560.0 * s)
        }
        _ => 268.0 * s,
    }
    .round();
    let mut c = Canvas::new(w as usize, h as usize);
    // Border then body.
    c.rounded_rect(0.0, 0.0, w, h, h / 2.0, colors.border);
    c.rounded_rect(
        1.0 * s,
        1.0 * s,
        w - 2.0 * s,
        h - 2.0 * s,
        h / 2.0 - s,
        colors.bg,
    );
    let mid = h / 2.0;
    match view {
        View::Recording {
            seconds,
            levels,
            language,
            holding,
            agent,
            fresh,
            command,
        } => {
            // Pulsing red dot.
            let pulse = 0.65 + 0.35 * (seconds * std::f32::consts::TAU * 0.8).cos().abs();
            let mut red = colors.red;
            red[3] = pulse;
            c.circle(22.0 * s, mid, 6.5 * s, red);
            // Level meter: newest on the right (shorter when the agent label
            // needs the room).
            let bars = if *agent || *command { 18usize } else { 26 };
            let left = 40.0 * s;
            let bar_w = 3.0 * s;
            let gap = 2.4 * s;
            let max_h = h - 18.0 * s;
            for i in 0..bars {
                let v = levels
                    .len()
                    .checked_sub(bars - i)
                    .and_then(|j| levels.get(j))
                    .copied()
                    .unwrap_or(0.0);
                let bh = (3.0 * s).max(max_h * v.clamp(0.0, 1.0));
                let x = left + i as f32 * (bar_w + gap);
                let mut col = colors.accent;
                col[3] = 0.55 + 0.45 * v.clamp(0.0, 1.0);
                c.rounded_rect(x, mid - bh / 2.0, bar_w, bh, bar_w / 2.0, col);
            }
            let time = format_time(*seconds);
            let size = 15.0 * s;
            let tw = text_width(font, size, &time);
            let lang = language.to_uppercase();
            let lsize = 11.0 * s;
            let mut lw = text_width(font, lsize, &lang);
            let right = w - 18.0 * s;
            c.text(font, lsize, right - lw, mid + 4.0 * s, &lang, colors.muted);
            if *agent || *command {
                let tag = match (*command, *fresh) {
                    (true, _) => "CMD",
                    (false, true) => "NEW AI",
                    (false, false) => "AI",
                };
                let tw = text_width(font, lsize, tag);
                c.text(
                    font,
                    lsize,
                    right - lw - 6.0 * s - tw,
                    mid + 4.0 * s,
                    tag,
                    colors.accent,
                );
                lw += 6.0 * s + tw;
            }
            c.text(
                font,
                size,
                right - lw - 8.0 * s - tw,
                mid + 5.5 * s,
                &time,
                colors.fg,
            );
            if *holding {
                // A thin underline marks push-to-talk.
                let mut col = colors.red;
                col[3] = 0.8;
                c.rounded_rect(16.0 * s, h - 6.0 * s, 12.0 * s, 2.0 * s, 1.0 * s, col);
            }
        }
        View::Transcribing { phase } | View::Sending { phase } => {
            for i in 0..3 {
                let t = (phase * 2.2 - i as f32 * 0.22).rem_euclid(1.0);
                let lift = (t * std::f32::consts::PI).sin().max(0.0);
                let mut col = colors.accent;
                col[3] = 0.45 + 0.55 * lift;
                c.circle(
                    20.0 * s + i as f32 * 11.0 * s,
                    mid - 3.0 * s * lift,
                    3.6 * s,
                    col,
                );
            }
            let label = if matches!(view, View::Sending { .. }) {
                "Sending to opencode…"
            } else {
                "Transcribing…"
            };
            c.text(font, 15.0 * s, 62.0 * s, mid + 5.5 * s, label, colors.fg);
        }
        View::Confirm { .. } => {}
        View::Message { text, error } => {
            let dot = if *error { colors.red } else { colors.accent };
            c.circle(22.0 * s, mid, 5.0 * s, dot);
            c.text(font, 15.0 * s, 38.0 * s, mid + 5.5 * s, text, colors.fg);
        }
    }
    c
}

/// The confirmation box: what it is about, the text (up to four lines), the
/// keys, and for the agent a bar that runs out when it sends by itself.
#[allow(clippy::too_many_arguments)]
fn render_confirm(
    title: &str,
    text: &str,
    hint: &str,
    left: Option<f32>,
    warning: bool,
    colors: &Colors,
    font: &Text,
    s: f32,
) -> Canvas {
    let w = (460.0 * s).round();
    let pad = 18.0 * s;
    let size = 15.0 * s;
    let line_h = 21.0 * s;
    let lines = wrap(font, size, text, w - 2.0 * pad, 4);
    let h =
        (pad + 16.0 * s + 8.0 * s + line_h * lines.len().max(1) as f32 + 12.0 * s + 14.0 * s + pad)
            .round();
    let mut c = Canvas::new(w as usize, h as usize);
    let r = 14.0 * s;
    c.rounded_rect(0.0, 0.0, w, h, r, colors.border);
    c.rounded_rect(1.0 * s, 1.0 * s, w - 2.0 * s, h - 2.0 * s, r - s, colors.bg);
    let small = 12.0 * s;
    let mut y = pad + 11.0 * s;
    let dot = if warning { colors.red } else { colors.accent };
    c.circle(pad + 4.0 * s, y - 4.0 * s, 4.0 * s, dot);
    c.text(font, small, pad + 14.0 * s, y, title, colors.muted);
    y += 8.0 * s;
    for line in &lines {
        y += line_h;
        c.text(font, size, pad, y - 5.0 * s, line, colors.fg);
    }
    y += 12.0 * s;
    c.text(font, small, pad, y + 6.0 * s, hint, colors.muted);
    // The countdown: a thin bar along the bottom edge.
    if let Some(left) = left {
        let bar_w = (w - 2.0 * pad) * left.clamp(0.0, 1.0);
        let mut track = colors.muted;
        track[3] = 0.25;
        c.rounded_rect(pad, h - 9.0 * s, w - 2.0 * pad, 3.0 * s, 1.5 * s, track);
        if bar_w > 0.5 {
            c.rounded_rect(pad, h - 9.0 * s, bar_w, 3.0 * s, 1.5 * s, colors.accent);
        }
    }
    c
}

/// The overlay font: the NIRUX appearance font when set, else the system
/// sans-serif. None only on a system without any usable font.
pub fn font(appearance_font: Option<&std::path::Path>) -> Option<Text> {
    appearance_font
        .and_then(crate::fonts::read)
        .or_else(|| crate::fonts::load(crate::fonts::Face::Sans))
}

/// The overlay states `nirudictate --golden STATE` shows.
pub const GOLDEN_STATES: &[&str] = &[
    "recording",
    "recording-hold",
    "recording-agent",
    "recording-command",
    "transcribing",
    "sending",
    "confirm",
    "confirm-warning",
    "result",
    "error",
];

/// A fixed view per golden state: a still level meter, a stopped clock.
pub fn golden_view(state: &str) -> Option<View> {
    let levels: Vec<f32> = (0..26)
        .map(|i| ((i * 37 + 11) % 100) as f32 / 100.0)
        .collect();
    let rec = |holding, agent, fresh, command, language: &str| View::Recording {
        seconds: 7.4,
        levels: levels.clone(),
        language: language.into(),
        holding,
        agent,
        fresh,
        command,
    };
    Some(match state {
        "recording" => rec(false, false, false, false, "sv"),
        "recording-hold" => rec(true, false, false, false, "sv"),
        "recording-agent" => rec(false, true, true, false, "sv"),
        "recording-command" => rec(false, false, false, true, "sv/en"),
        "transcribing" => View::Transcribing { phase: 0.3 },
        "sending" => View::Sending { phase: 0.6 },
        "confirm" => View::Confirm {
            title: "To opencode · new conversation".into(),
            text: "Kan du titta på varför bygget misslyckas i nirubar och föreslå en ändring som gör testerna gröna igen utan att ändra beteendet för användaren, och sedan skriva en kort sammanfattning av vad du gjorde.".into(),
            hint: "Enter sends now · Esc cancels".into(),
            left: Some(0.6),
            warning: false,
        },
        "confirm-warning" => View::Confirm {
            title: "Röstkommando".into(),
            text: "Stänga av datorn?".into(),
            hint: "Enter kör · Esc avbryter".into(),
            left: None,
            warning: true,
        },
        "result" => View::Message {
            text: "Anteckning sparad: köp mjölk".into(),
            error: false,
        },
        "error" => View::Message {
            text: "No Swedish model yet — opening settings".into(),
            error: true,
        },
        _ => return None,
    })
}

/// `nirudictate --golden STATE`: show the overlay in one fixed state until
/// the process is killed. A test hook for golden images and first-frame
/// measurements: no service, no microphone, no model. The colours, the font
/// and the window are the service's. With `NIRUDICTATE_TIMING` set it prints
/// how long the first frame took from the start of the process.
pub fn golden(state: &str) -> Result<(), String> {
    let view = golden_view(state).ok_or_else(|| {
        format!(
            "unknown overlay state {state:?}; one of {}",
            GOLDEN_STATES.join(", ")
        )
    })?;
    let (conn, screen) =
        x11rb::connect(None).map_err(|e| format!("cannot open the X display: {e}"))?;
    let root = conn.setup().roots[screen].root;
    let scale = crate::daemon::dpi_scale(&conn, root);
    let cfg = crate::config::Config::load_or_default();
    let palette = crate::daemon::overlay_palette(&cfg.general.theme);
    let mut ov = Overlay::new(&conn, screen)?;
    let font = font(None).ok_or("no usable font")?;
    let canvas = render(&view, &palette, &font, scale, ov.translucent());
    ov.show(&conn, screen, &canvas);
    // A round trip: the server has the picture.
    let _ = conn.get_input_focus().map(|c| c.reply());
    if std::env::var_os("NIRUDICTATE_TIMING").is_some() {
        if let Some(start) = crate::gui::START.get() {
            eprintln!(
                "nirudictate: overlay first frame after {:.2} ms",
                start.elapsed().as_secs_f64() * 1000.0
            );
        }
    }
    loop {
        std::thread::park();
    }
}

/// The X11 window that shows the canvas.
pub struct Overlay(nirukit::overlay::Overlay);

impl Overlay {
    pub fn new(conn: &RustConnection, screen: usize) -> Result<Self, String> {
        nirukit::overlay::Overlay::new(
            conn,
            screen,
            "NIRUDICTATE",
            "nirudictate-overlay\0nirudictate",
            (268, 44),
        )
        .map(Self)
    }

    pub fn translucent(&self) -> bool {
        self.0.translucent()
    }

    pub fn show(&mut self, conn: &RustConnection, screen: usize, canvas: &Canvas) {
        self.0.show(conn, screen, canvas)
    }

    pub fn hide(&mut self, conn: &RustConnection) {
        self.0.hide(conn)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn palette() -> Palette {
        crate::theme::resolve(&crate::theme::Preferences {
            theme: "classic".into(),
            ..Default::default()
        })
        .unwrap()
        .palette
    }

    /// `NIRUDICTATE_OVERLAY_DUMP=DIR cargo test` writes every view as a PPM
    /// image (over black) for looking at.
    fn dump(c: &Canvas) {
        let Some(dir) = std::env::var_os("NIRUDICTATE_OVERLAY_DUMP") else {
            return;
        };
        use std::sync::atomic::{AtomicUsize, Ordering};
        static N: AtomicUsize = AtomicUsize::new(0);
        let mut out = format!("P6 {} {} 255\n", c.w, c.h).into_bytes();
        for p in &c.px {
            for v in &p[..3] {
                out.push((v.clamp(0.0, 1.0) * 255.0) as u8);
            }
        }
        let n = N.fetch_add(1, Ordering::Relaxed);
        let _ = std::fs::write(std::path::Path::new(&dir).join(format!("view{n}.ppm")), out);
    }

    #[test]
    fn renders_every_view_inside_its_pill() {
        let font = font(None).expect("a system font");
        let p = palette();
        for view in [
            View::Recording {
                seconds: 7.4,
                levels: vec![0.2, 0.9, 0.5],
                language: "sv".into(),
                holding: true,
                agent: false,
                fresh: false,
                command: false,
            },
            View::Recording {
                seconds: 3.0,
                levels: vec![0.4],
                language: "sv".into(),
                holding: false,
                agent: true,
                fresh: true,
                command: false,
            },
            View::Recording {
                seconds: 1.0,
                levels: vec![0.4],
                language: "sv".into(),
                holding: false,
                agent: false,
                fresh: false,
                command: true,
            },
            View::Transcribing { phase: 0.3 },
            View::Sending { phase: 0.6 },
            View::Message {
                text: "No Swedish model installed".into(),
                error: true,
            },
        ] {
            let c = render(&view, &p, &font, 1.0, true);
            dump(&c);
            assert_eq!(c.h, 44);
            // Corners are transparent, the middle is painted.
            assert!(c.px[0][3] < 0.05);
            assert!(c.px[c.w * (c.h / 2) + c.w / 2][3] > 0.9);
            assert_eq!(c.bytes(false).len(), c.w * c.h * 4);
        }
    }

    #[test]
    fn the_confirm_box_wraps_and_counts_down() {
        let font = font(None).expect("a system font");
        let p = palette();
        let short = render(
            &View::Confirm {
                title: "To opencode".into(),
                text: "Hej".into(),
                hint: "Enter sends now · Esc cancels".into(),
                left: Some(1.0),
                warning: false,
            },
            &p,
            &font,
            1.0,
            true,
        );
        let long_text = "Kan du titta på varför bygget misslyckas i nirubar och föreslå en ändring som gör testerna gröna igen utan att ändra beteendet för användaren, och sedan skriva en kort sammanfattning av vad du gjorde och varför det behövdes.".repeat(2);
        let long = render(
            &View::Confirm {
                title: "To opencode · new conversation".into(),
                text: long_text.clone(),
                hint: "Enter sends now · Esc cancels".into(),
                left: Some(0.5),
                warning: false,
            },
            &p,
            &font,
            1.0,
            true,
        );
        dump(&long);
        assert_eq!(short.w, 460);
        assert!(long.h > short.h, "more lines, taller box");
        assert!(long.h < 260, "at most four lines");
        let lines = wrap(&font, 15.0, &long_text, 424.0, 4);
        assert_eq!(lines.len(), 4);
        assert!(lines[3].ends_with('…'));
        assert!(lines.iter().all(|l| text_width(&font, 15.0, l) <= 424.0));
        assert_eq!(wrap(&font, 15.0, "ett två", 424.0, 4), ["ett två"]);
        assert!(wrap(&font, 15.0, "", 424.0, 4).is_empty());
        let one = wrap(&font, 15.0, &"x".repeat(400), 100.0, 4);
        assert_eq!(one.len(), 1);
        assert!(one[0].ends_with('…'));
    }

    #[test]
    fn every_golden_state_renders() {
        let font = font(None).expect("a system font");
        let p = palette();
        for s in GOLDEN_STATES {
            let v = golden_view(s).expect("a golden state");
            let c = render(&v, &p, &font, 1.0, false);
            assert!(c.w > 0 && c.h > 0, "{s}");
        }
        assert!(golden_view("nonsense").is_none());
    }

    #[test]
    fn time_is_minutes_and_seconds() {
        assert_eq!(format_time(0.0), "0:00");
        assert_eq!(format_time(65.9), "1:05");
    }
}

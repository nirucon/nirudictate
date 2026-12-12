//! System fonts for the overlay and the control panel. Nirufont (the NIRUX
//! font) comes first when it is installed; else known paths are tried (no
//! subprocess on that path), then fontconfig's `fc-match` through NIRUKIT,
//! which keeps its answers between starts. NIRUKIT's text
//! maps the file instead of reading it, so only the glyphs in use become
//! resident.
use nirukit::text::Text;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Face {
    Sans,
    Bold,
    Mono,
}

fn candidates(face: Face) -> &'static [&'static str] {
    match face {
        Face::Sans => &[
            "/usr/share/fonts/truetype/ubuntu/Ubuntu-L.ttf",
            "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
            "/usr/share/fonts/noto/NotoSans-Regular.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/TTF/DejaVuSans.ttf",
            "/usr/share/fonts/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
            "/usr/share/fonts/liberation/LiberationSans-Regular.ttf",
        ],
        Face::Bold => &[
            "/usr/share/fonts/truetype/ubuntu/Ubuntu-M.ttf",
            "/usr/share/fonts/truetype/noto/NotoSans-SemiBold.ttf",
            "/usr/share/fonts/truetype/noto/NotoSans-Bold.ttf",
            "/usr/share/fonts/noto/NotoSans-SemiBold.ttf",
            "/usr/share/fonts/noto/NotoSans-Bold.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
            "/usr/share/fonts/TTF/DejaVuSans-Bold.ttf",
            "/usr/share/fonts/dejavu/DejaVuSans-Bold.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf",
            "/usr/share/fonts/liberation/LiberationSans-Bold.ttf",
        ],
        Face::Mono => &[
            "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
            "/usr/share/fonts/TTF/DejaVuSansMono.ttf",
            "/usr/share/fonts/dejavu/DejaVuSansMono.ttf",
            "/usr/share/fonts/truetype/noto/NotoSansMono-Regular.ttf",
            "/usr/share/fonts/noto/NotoSansMono-Regular.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationMono-Regular.ttf",
            "/usr/share/fonts/liberation/LiberationMono-Regular.ttf",
        ],
    }
}

fn pattern(face: Face) -> &'static str {
    match face {
        Face::Sans => "sans-serif",
        Face::Bold => "sans-serif:weight=bold",
        Face::Mono => "monospace",
    }
}

/// The Nirufont face for `face` (Nirufont Sans, its SemiBold, Nirufont
/// Mono). `fc-match` always answers with some font, so only a font that
/// really is Nirufont (its icons merged in) counts.
fn nirufont_pattern(face: Face) -> &'static str {
    match face {
        Face::Sans => "Nirufont Sans:style=Regular",
        Face::Bold => "Nirufont Sans:style=SemiBold",
        Face::Mono => "Nirufont Mono:style=Regular",
    }
}

fn nirufont(face: Face) -> Option<Text> {
    let t = Text::matching(nirufont_pattern(face), &[]).ok()?;
    t.is_nirufont().then_some(t)
}

/// The font file at `path`.
pub fn read(path: &std::path::Path) -> Option<Text> {
    Text::new(Some(path.to_str()?)).ok()
}

/// A font for `face`, or None when the system has no usable font at all.
pub fn load(face: Face) -> Option<Text> {
    if let Some(t) = nirufont(face) {
        return Some(t);
    }
    for p in candidates(face) {
        if std::path::Path::new(p).is_file() {
            if let Ok(t) = Text::new(Some(p)) {
                return Some(t);
            }
        }
    }
    Text::matching(pattern(face), &[]).ok()
}

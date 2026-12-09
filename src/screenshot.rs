//! Rasterize a ratatui [`Buffer`] into a high-DPI PNG using an embedded monospace font.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use ab_glyph::{point, Font, FontRef, PxScale, ScaleFont};
use anyhow::{bail, Context, Result};
use image::{Rgba, RgbaImage};
use ratatui::buffer::Buffer;
use ratatui::style::{Color, Modifier};

const FONT_BYTES: &[u8] = include_bytes!("../assets/fonts/mono.ttf");

const DEFAULT_FG: Rgba<u8> = Rgba([0xF8, 0xF8, 0xF2, 255]);
const DEFAULT_BG: Rgba<u8> = Rgba([0x0D, 0x0D, 0x12, 255]);

/// Pixel size of one terminal cell in the exported image.
#[derive(Debug, Clone, Copy)]
pub struct RenderOptions {
    pub cell_width: u32,
    pub cell_height: u32,
    pub scale: u32,
}

impl Default for RenderOptions {
    fn default() -> Self {
        Self {
            cell_width: 11,
            cell_height: 22,
            scale: 2,
        }
    }
}

/// Resolve a writable screenshots directory.
///
/// Prefer the live source tree when developing; otherwise write under the
/// current working directory (never into the cargo registry cache).
pub fn screenshots_dir() -> PathBuf {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let manifest_s = manifest.to_string_lossy();
    let in_cargo_cache = manifest_s.contains(".cargo/registry")
        || manifest_s.contains(".cargo\\registry")
        || manifest_s.contains(".cargo/git")
        || manifest_s.contains(".cargo\\git");

    if !in_cargo_cache && manifest.join("Cargo.toml").is_file() {
        return manifest.join("assets").join("screenshots");
    }

    if let Ok(cwd) = std::env::current_dir() {
        return cwd.join("assets").join("screenshots");
    }

    crate::config::app_dir()
        .map(|d| d.join("screenshots"))
        .unwrap_or_else(|_| PathBuf::from("screenshots"))
}

/// Write `buffer` to a timestamped PNG under [`screenshots_dir`].
pub fn save_timestamped(buffer: &Buffer) -> Result<PathBuf> {
    let dir = screenshots_dir();
    fs::create_dir_all(&dir).with_context(|| format!("create {}", dir.display()))?;
    let name = format!("devsweep-{}.png", timestamp_slug());
    let path = dir.join(name);
    save_png(buffer, &path, RenderOptions::default())?;
    Ok(path)
}

/// Write `buffer` to `path` as PNG (creates parent dirs).
pub fn save_png(buffer: &Buffer, path: impl AsRef<Path>, opts: RenderOptions) -> Result<()> {
    let path = path.as_ref();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).with_context(|| format!("create {}", parent.display()))?;
    }
    let image = render_buffer(buffer, opts)?;
    image
        .save(path)
        .with_context(|| format!("write {}", path.display()))?;
    Ok(())
}

/// Rasterize the cell grid into an RGBA image.
pub fn render_buffer(buffer: &Buffer, opts: RenderOptions) -> Result<RgbaImage> {
    let scale = opts.scale.max(1);
    let cell_w = opts.cell_width.saturating_mul(scale);
    let cell_h = opts.cell_height.saturating_mul(scale);

    let area = buffer.area();
    let width = u32::from(area.width).saturating_mul(cell_w).max(1);
    let height = u32::from(area.height).saturating_mul(cell_h).max(1);
    let mut image = RgbaImage::from_pixel(width, height, DEFAULT_BG);

    let font = FontRef::try_from_slice(FONT_BYTES).context("load embedded JetBrains Mono")?;
    let font_px = (cell_h as f32 * 0.72).max(10.0);
    let scale_font = PxScale::from(font_px);
    let scaled = font.as_scaled(scale_font);
    let baseline_offset = ((cell_h as f32 - scale_font.y) * 0.5).max(0.0) + scaled.ascent();

    for y in 0..area.height {
        for x in 0..area.width {
            let cell = &buffer[(x, y)];
            let px = u32::from(x) * cell_w;
            let py = u32::from(y) * cell_h;

            let bg = color_to_rgba(cell.bg, DEFAULT_BG);
            fill_rect(&mut image, px, py, cell_w, cell_h, bg);

            let symbol = cell.symbol();
            if symbol.trim().is_empty() {
                continue;
            }

            let fg = color_to_rgba(cell.fg, DEFAULT_FG);
            let bold = cell.modifier.contains(Modifier::BOLD);
            let draw_x = px as f32 + (cell_w as f32 * 0.08);
            let draw_y = py as f32 + baseline_offset;

            for ch in symbol.chars().take(2) {
                if ch == ' ' {
                    continue;
                }
                draw_glyph(&mut image, &font, scale_font, ch, draw_x, draw_y, fg);
                if bold {
                    draw_glyph(
                        &mut image,
                        &font,
                        scale_font,
                        ch,
                        draw_x + scale as f32,
                        draw_y,
                        fg,
                    );
                }
            }
        }
    }

    Ok(image)
}

fn draw_glyph(
    image: &mut RgbaImage,
    font: &FontRef<'_>,
    scale: PxScale,
    ch: char,
    x: f32,
    baseline: f32,
    color: Rgba<u8>,
) {
    let glyph = font
        .glyph_id(ch)
        .with_scale_and_position(scale, point(x, baseline));
    let Some(outlined) = font.outline_glyph(glyph) else {
        return;
    };
    let bounds = outlined.px_bounds();
    outlined.draw(|gx, gy, coverage| {
        if coverage <= 0.0 {
            return;
        }
        let px = (bounds.min.x + gx as f32).round() as i32;
        let py = (bounds.min.y + gy as f32).round() as i32;
        if px < 0 || py < 0 {
            return;
        }
        let (px, py) = (px as u32, py as u32);
        if px >= image.width() || py >= image.height() {
            return;
        }
        let src = image.get_pixel(px, py).0;
        let a = coverage.clamp(0.0, 1.0);
        let blended = Rgba([
            blend(src[0], color.0[0], a),
            blend(src[1], color.0[1], a),
            blend(src[2], color.0[2], a),
            255,
        ]);
        image.put_pixel(px, py, blended);
    });
}

fn blend(dst: u8, src: u8, a: f32) -> u8 {
    ((dst as f32) * (1.0 - a) + (src as f32) * a).round() as u8
}

fn fill_rect(image: &mut RgbaImage, x: u32, y: u32, w: u32, h: u32, color: Rgba<u8>) {
    let x1 = (x + w).min(image.width());
    let y1 = (y + h).min(image.height());
    for py in y..y1 {
        for px in x..x1 {
            image.put_pixel(px, py, color);
        }
    }
}

fn color_to_rgba(color: Color, fallback: Rgba<u8>) -> Rgba<u8> {
    match color {
        Color::Reset => fallback,
        Color::Black => Rgba([0, 0, 0, 255]),
        Color::Red => Rgba([0xFF, 0x55, 0x55, 255]),
        Color::Green => Rgba([0x50, 0xFA, 0x7B, 255]),
        Color::Yellow => Rgba([0xF1, 0xFA, 0x8C, 255]),
        Color::Blue => Rgba([0xBD, 0x93, 0xF9, 255]),
        Color::Magenta => Rgba([0xFF, 0x79, 0xC6, 255]),
        Color::Cyan => Rgba([0x8B, 0xE9, 0xFD, 255]),
        Color::Gray | Color::DarkGray => Rgba([0x88, 0x88, 0x99, 255]),
        Color::LightRed => Rgba([0xFF, 0x6E, 0x6E, 255]),
        Color::LightGreen => Rgba([0x69, 0xFF, 0x94, 255]),
        Color::LightYellow => Rgba([0xFF, 0xFF, 0xA5, 255]),
        Color::LightBlue => Rgba([0xD6, 0xAC, 0xFF, 255]),
        Color::LightMagenta => Rgba([0xFF, 0x92, 0xD0, 255]),
        Color::LightCyan => Rgba([0xA4, 0xFF, 0xFF, 255]),
        Color::White => Rgba([0xF8, 0xF8, 0xF2, 255]),
        Color::Rgb(r, g, b) => Rgba([r, g, b, 255]),
        Color::Indexed(i) => indexed_color(i).unwrap_or(fallback),
    }
}

fn indexed_color(index: u8) -> Option<Rgba<u8>> {
    const ANSI: [[u8; 3]; 16] = [
        [0, 0, 0],
        [205, 49, 49],
        [13, 188, 121],
        [229, 229, 16],
        [36, 114, 200],
        [188, 63, 188],
        [17, 168, 205],
        [229, 229, 229],
        [102, 102, 102],
        [241, 76, 76],
        [35, 209, 139],
        [245, 245, 67],
        [59, 142, 234],
        [214, 112, 214],
        [41, 184, 219],
        [255, 255, 255],
    ];
    if (index as usize) < ANSI.len() {
        let [r, g, b] = ANSI[index as usize];
        return Some(Rgba([r, g, b, 255]));
    }
    if (16..232).contains(&index) {
        let n = index - 16;
        let r = n / 36;
        let g = (n % 36) / 6;
        let b = n % 6;
        let level = |v: u8| if v == 0 { 0 } else { 55 + 40 * v };
        return Some(Rgba([level(r), level(g), level(b), 255]));
    }
    if (232..=255).contains(&index) {
        let gray = 8 + (index - 232) * 10;
        return Some(Rgba([gray, gray, gray, 255]));
    }
    None
}

fn timestamp_slug() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    // Local wall clock via chrono-less approximation: format UTC components.
    let days = secs / 86_400;
    let time = secs % 86_400;
    let (year, month, day) = civil_from_days(days as i64);
    let hh = time / 3600;
    let mm = (time % 3600) / 60;
    let ss = time % 60;
    format!("{year:04}{month:02}{day:02}-{hh:02}{mm:02}{ss:02}")
}

/// Howard Hinnant civil-from-days (UTC).
fn civil_from_days(z: i64) -> (i32, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y as i32, m as u32, d as u32)
}

/// Display path relative to cwd or the source tree when possible.
pub fn display_path(path: &Path) -> String {
    if let Ok(cwd) = std::env::current_dir() {
        if let Ok(rel) = path.strip_prefix(&cwd) {
            return rel.to_string_lossy().replace('\\', "/");
        }
    }
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    path.strip_prefix(&root)
        .map(|p| p.to_string_lossy().replace('\\', "/"))
        .unwrap_or_else(|_| path.display().to_string())
}

/// Ensure the screenshots directory exists (for `.gitkeep` / first capture).
pub fn ensure_screenshots_dir() -> Result<PathBuf> {
    let dir = screenshots_dir();
    fs::create_dir_all(&dir).with_context(|| format!("create {}", dir.display()))?;
    let keep = dir.join(".gitkeep");
    if !keep.exists() {
        fs::write(&keep, b"").with_context(|| format!("write {}", keep.display()))?;
    }
    if !FONT_BYTES.is_empty() {
        Ok(dir)
    } else {
        bail!("embedded font is empty");
    }
}

//! Design system: palette, spacing, fonts, easing and hand-painted widgets.

use eframe::egui::{
    self, emath::easing, load::SizedTexture, text::LayoutJob, text::TextWrapping, Align2, Color32, Context,
    CornerRadius, CursorIcon, FontFamily, FontId, Id, Margin, Pos2, Rect, Response, Sense, Stroke, StrokeKind,
    TextureHandle, Ui, Vec2,
};
use std::sync::Arc;

// ---------------------------------------------------------------- palette

pub const BG: Color32 = Color32::from_rgb(12, 10, 18);
pub const SIDEBAR: Color32 = Color32::from_rgb(16, 13, 24);
pub const SURFACE: Color32 = Color32::from_rgb(24, 20, 35);
pub const SURFACE_HI: Color32 = Color32::from_rgb(36, 30, 53);
pub const FIELD: Color32 = Color32::from_rgb(14, 11, 21);
pub const BORDER: Color32 = Color32::from_rgb(46, 38, 66);
pub const BORDER_HI: Color32 = Color32::from_rgb(76, 62, 106);
pub const TEXT: Color32 = Color32::from_rgb(244, 241, 255);
pub const MUTED: Color32 = Color32::from_rgb(160, 151, 186);
pub const FAINT: Color32 = Color32::from_rgb(108, 100, 132);
pub const ACCENT: Color32 = Color32::from_rgb(172, 116, 255);
pub const ACCENT_DEEP: Color32 = Color32::from_rgb(112, 60, 214);
pub const OK: Color32 = Color32::from_rgb(98, 214, 164);
pub const WARN: Color32 = Color32::from_rgb(255, 188, 96);
pub const DANGER: Color32 = Color32::from_rgb(196, 43, 28);

// ---------------------------------------------------------------- spacing (4-pt grid)

pub const S1: f32 = 4.0;
pub const S2: f32 = 8.0;
pub const S3: f32 = 12.0;
pub const S4: f32 = 16.0;
pub const S5: f32 = 20.0;
pub const S6: f32 = 24.0;
pub const S7: f32 = 28.0;
pub const CONTROL_H: f32 = 38.0;
pub const RADIUS: u8 = 14;
pub const RADIUS_SM: u8 = 9;

// ---------------------------------------------------------------- fonts

pub fn regular(size: f32) -> FontId { FontId::new(size, FontFamily::Proportional) }
pub fn semi(size: f32) -> FontId { FontId::new(size, FontFamily::Name("semi".into())) }

/// Uses Windows' own Segoe UI (regular + semibold) when present; falls back to egui's built-in font.
pub fn install_fonts(ctx: &Context) {
    let mut fonts = egui::FontDefinitions::default();
    let fonts_dir = std::env::var("WINDIR").map(|w| format!("{w}\\Fonts")).unwrap_or_else(|_| "C:\\Windows\\Fonts".into());
    let read = |env: &str, file: &str| -> Option<Vec<u8>> {
        std::env::var(env).ok().and_then(|p| std::fs::read(p).ok())
            .or_else(|| std::fs::read(format!("{fonts_dir}\\{file}")).ok())
    };
    let fallback = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    let regular = read("GB_FONT_REGULAR", "segoeui.ttf");
    let semibold = read("GB_FONT_SEMIBOLD", "seguisb.ttf");
    let mut semi_family = Vec::new();
    if let Some(bytes) = regular {
        fonts.font_data.insert("ui".into(), Arc::new(egui::FontData::from_owned(bytes)));
        if let Some(list) = fonts.families.get_mut(&FontFamily::Proportional) { list.insert(0, "ui".into()); }
    }
    if let Some(bytes) = semibold {
        fonts.font_data.insert("ui-semi".into(), Arc::new(egui::FontData::from_owned(bytes)));
        semi_family.push("ui-semi".to_string());
    } else if fonts.font_data.contains_key("ui") {
        semi_family.push("ui".to_string());
    }
    semi_family.extend(fallback);
    fonts.families.insert(FontFamily::Name("semi".into()), semi_family);
    ctx.set_fonts(fonts);
}

pub fn apply_theme(ctx: &Context) {
    let mut v = egui::Visuals::dark();
    v.panel_fill = BG;
    v.window_fill = SURFACE;
    v.window_stroke = Stroke::new(1.0_f32, BORDER);
    v.extreme_bg_color = FIELD;
    v.faint_bg_color = SURFACE;
    v.selection.bg_fill = ACCENT_DEEP.gamma_multiply(0.75);
    v.selection.stroke = Stroke::new(1.5_f32, ACCENT);
    v.text_cursor.stroke = Stroke::new(2.0_f32, ACCENT);
    v.popup_shadow = egui::Shadow::NONE;
    v.window_shadow = egui::Shadow::NONE;
    for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.corner_radius = CornerRadius::same(RADIUS_SM);
        w.fg_stroke.color = TEXT;
        w.expansion = 0.0;
    }
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    v.widgets.noninteractive.bg_fill = SURFACE;
    v.widgets.inactive.bg_fill = FIELD;
    v.widgets.inactive.weak_bg_fill = SURFACE_HI;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    v.widgets.hovered.bg_fill = SURFACE_HI;
    v.widgets.hovered.weak_bg_fill = SURFACE_HI;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, BORDER_HI);
    v.widgets.active.bg_fill = SURFACE_HI;
    v.widgets.active.weak_bg_fill = SURFACE_HI;
    v.widgets.active.bg_stroke = Stroke::new(1.5_f32, ACCENT);
    ctx.set_visuals(v);
    ctx.all_styles_mut(|s| {
        s.spacing.item_spacing = Vec2::new(S2, S2);
        s.spacing.button_padding = Vec2::new(S3, S2);
        s.spacing.scroll = egui::style::ScrollStyle::floating();
        s.spacing.scroll.bar_width = 6.0;
        s.interaction.selectable_labels = false;
        s.animation_time = 0.16;
        s.text_styles.insert(egui::TextStyle::Body, regular(13.0));
        s.text_styles.insert(egui::TextStyle::Button, semi(13.0));
        s.text_styles.insert(egui::TextStyle::Small, regular(11.5));
        s.text_styles.insert(egui::TextStyle::Heading, semi(26.0));
    });
}

// ---------------------------------------------------------------- shared graphics

/// Small gradient textures; RectShape can round textured rects, which gives cheap rounded gradients.
pub struct Gfx {
    pub accent: TextureHandle,
    pub presets: [TextureHandle; 4],
}

impl Gfx {
    pub fn new(ctx: &Context, preset_colors: [[Color32; 3]; 4]) -> Self {
        let tex = |name: &str, cols: &[Color32]| {
            let img = egui::ColorImage { size: [cols.len(), 1], pixels: cols.to_vec() };
            ctx.load_texture(name, img, egui::TextureOptions::LINEAR)
        };
        Self {
            accent: tex("g-accent", &[ACCENT_DEEP, ACCENT]),
            presets: [0, 1, 2, 3].map(|i| tex(&format!("g-preset-{i}"), &preset_colors[i])),
        }
    }
}

pub fn gradient(ui: &Ui, tex: &TextureHandle, rect: Rect, radius: impl Into<CornerRadius>, tint: Color32) {
    let n = tex.size()[0] as f32;
    let half = 0.5 / n;
    egui::Image::from_texture(SizedTexture::new(tex.id(), rect.size()))
        .uv(Rect::from_min_max(Pos2::new(half, 0.0), Pos2::new(1.0 - half, 1.0)))
        .corner_radius(radius)
        .tint(tint)
        .paint_at(ui, rect);
}

// ---------------------------------------------------------------- animation helpers

#[derive(Clone, Copy)]
struct Anim { from: f32, to: f32, start: f64 }

/// Eased (cubic-out) value that glides toward `target` over `secs`. Repaints only while moving.
pub fn ease(ctx: &Context, id: Id, target: f32, secs: f32) -> f32 {
    let now = ctx.input(|i| i.time);
    let value_at = |a: Anim| {
        let t = (((now - a.start) as f32) / secs).clamp(0.0, 1.0);
        a.from + (a.to - a.from) * easing::cubic_out(t)
    };
    let mut a = ctx.data_mut(|d| *d.get_temp_mut_or_insert_with(id, || Anim { from: target, to: target, start: now - 100.0 }));
    if a.to != target {
        a = Anim { from: value_at(a), to: target, start: now };
        ctx.data_mut(|d| d.insert_temp(id, a));
    }
    let v = value_at(a);
    if (now - a.start) < secs as f64 { ctx.request_repaint(); }
    v
}

/// Puts an eased value at `value` immediately (used while dragging, so release doesn't jump).
pub fn ease_snap(ctx: &Context, id: Id, value: f32) {
    let now = ctx.input(|i| i.time);
    ctx.data_mut(|d| d.insert_temp(id, Anim { from: value, to: value, start: now - 100.0 }));
}

pub fn anim(ctx: &Context, id: Id, on: bool, secs: f32) -> f32 {
    ctx.animate_bool_with_time_and_easing(id, on, secs, easing::cubic_out)
}

/// 0..1 progress of a one-shot animation that started at `start` (seconds, ctx time).
pub fn one_shot(ctx: &Context, start: f64, secs: f32) -> f32 {
    let now = ctx.input(|i| i.time);
    let t = (((now - start) as f32) / secs).clamp(0.0, 1.0);
    if t < 1.0 { ctx.request_repaint(); }
    t
}

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_unmultiplied(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()), l(a.a(), b.a()))
}

pub fn alpha(c: Color32, a: f32) -> Color32 { c.gamma_multiply(a.clamp(0.0, 1.0)) }

// ---------------------------------------------------------------- text

pub fn elided(ui: &Ui, text: &str, font: FontId, color: Color32, max_w: f32) -> Arc<egui::Galley> {
    let mut job = LayoutJob::simple_singleline(text.to_owned(), font, color);
    job.wrap = TextWrapping::truncate_at_width(max_w.max(8.0));
    ui.fonts(|f| f.layout_job(job))
}

pub fn paint_text(ui: &Ui, pos: Pos2, anchor: Align2, text: &str, font: FontId, color: Color32, max_w: f32) -> Rect {
    let g = elided(ui, text, font, color, max_w);
    let rect = anchor.anchor_size(pos, g.size());
    ui.painter().galley(rect.min, g, color);
    rect
}

/// Label that never wraps; elides with "…" if it runs out of room.
pub fn label(ui: &mut Ui, text: &str, font: FontId, color: Color32) -> Response {
    let g = elided(ui, text, font, color, ui.available_width());
    let (rect, resp) = ui.allocate_exact_size(g.size(), Sense::hover());
    ui.painter().galley(rect.min, g, color);
    resp
}

pub fn caption(ui: &mut Ui, text: &str) { label(ui, text, semi(11.0), FAINT); }

// ---------------------------------------------------------------- icons

#[derive(Clone, Copy)]
pub enum Icon { Close, Minimize, Plus, Trash, Folder, List, Monitor, Check }

pub fn icon(ui: &Ui, rect: Rect, which: Icon, color: Color32) {
    let p = ui.painter();
    let c = rect.center();
    let s = rect.width().min(rect.height()) / 2.0;
    let st = Stroke::new(1.4_f32, color);
    match which {
        Icon::Close => {
            let d = s * 0.62;
            p.line_segment([c + Vec2::new(-d, -d), c + Vec2::new(d, d)], st);
            p.line_segment([c + Vec2::new(-d, d), c + Vec2::new(d, -d)], st);
        }
        Icon::Minimize => { p.line_segment([c + Vec2::new(-s * 0.7, 0.0), c + Vec2::new(s * 0.7, 0.0)], st); }
        Icon::Plus => {
            let st = Stroke::new(1.8_f32, color);
            p.line_segment([c + Vec2::new(-s * 0.7, 0.0), c + Vec2::new(s * 0.7, 0.0)], st);
            p.line_segment([c + Vec2::new(0.0, -s * 0.7), c + Vec2::new(0.0, s * 0.7)], st);
        }
        Icon::Trash => {
            let w = s * 0.62;
            p.line_segment([c + Vec2::new(-s * 0.85, -s * 0.5), c + Vec2::new(s * 0.85, -s * 0.5)], st);
            p.line_segment([c + Vec2::new(-s * 0.3, -s * 0.8), c + Vec2::new(s * 0.3, -s * 0.8)], st);
            let body = Rect::from_min_max(c + Vec2::new(-w, -s * 0.5), c + Vec2::new(w, s * 0.85));
            p.rect_stroke(body, CornerRadius::same(2), st, StrokeKind::Middle);
        }
        Icon::Folder => {
            let r = Rect::from_center_size(c + Vec2::new(0.0, s * 0.1), Vec2::new(s * 1.7, s * 1.25));
            p.rect_stroke(r, CornerRadius::same(2), st, StrokeKind::Middle);
            p.line_segment([r.left_top() + Vec2::new(0.0, s * 0.3), r.left_top() + Vec2::new(s * 0.75, s * 0.3)], st);
        }
        Icon::List => {
            for k in [-0.55f32, 0.0, 0.55] {
                p.circle_filled(c + Vec2::new(-s * 0.7, s * k), 1.3, color);
                p.line_segment([c + Vec2::new(-s * 0.35, s * k), c + Vec2::new(s * 0.85, s * k)], st);
            }
        }
        Icon::Monitor => {
            let r = Rect::from_center_size(c - Vec2::new(0.0, s * 0.15), Vec2::new(s * 1.7, s * 1.15));
            p.rect_stroke(r, CornerRadius::same(2), st, StrokeKind::Middle);
            p.line_segment([Pos2::new(c.x, r.bottom()), Pos2::new(c.x, r.bottom() + s * 0.35)], st);
            p.line_segment([Pos2::new(c.x - s * 0.45, r.bottom() + s * 0.4), Pos2::new(c.x + s * 0.45, r.bottom() + s * 0.4)], st);
        }
        Icon::Check => {
            let st = Stroke::new(1.8_f32, color);
            p.line_segment([c + Vec2::new(-s * 0.55, 0.0), c + Vec2::new(-s * 0.15, s * 0.42)], st);
            p.line_segment([c + Vec2::new(-s * 0.15, s * 0.42), c + Vec2::new(s * 0.6, -s * 0.42)], st);
        }
    }
}

// ---------------------------------------------------------------- buttons

#[derive(Clone, Copy, PartialEq)]
pub enum Kind { Primary, Ghost, Danger }

/// Hand-painted button: eased hover tint, press dip, focus-free, consistent 38px height.
#[allow(clippy::too_many_arguments)]
pub fn button(ui: &mut Ui, gfx: &Gfx, id_src: &str, text: &str, ic: Option<Icon>, kind: Kind, width: f32, enabled: bool) -> Response {
    let font = semi(13.0);
    let text_w = if text.is_empty() { 0.0 } else { elided(ui, text, font.clone(), TEXT, 1000.0).size().x };
    let content_w = text_w + if ic.is_some() { 16.0 + if text.is_empty() { 0.0 } else { S2 } } else { 0.0 };
    let w = if width > 0.0 { width } else { content_w + 2.0 * S4 };
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, CONTROL_H), sense);
    let id = Id::new(("btn", id_src));
    let hover = anim(ui.ctx(), id.with("h"), enabled && resp.hovered(), 0.14);
    let press = anim(ui.ctx(), id.with("p"), enabled && resp.is_pointer_button_down_on(), 0.08);
    let en = anim(ui.ctx(), id.with("e"), enabled, 0.2);
    let r = rect.shrink(press * 1.0);
    let cr = CornerRadius::same(RADIUS_SM);
    let opacity = 0.38 + 0.62 * en;
    let (fg, stroke) = match kind {
        Kind::Primary => {
            gradient(ui, &gfx.accent, r, cr, alpha(Color32::WHITE, opacity));
            if hover > 0.0 { ui.painter().rect_filled(r, cr, alpha(Color32::WHITE, 0.10 * hover)); }
            (alpha(Color32::WHITE, opacity), Stroke::new(1.0_f32, alpha(mix(ACCENT, Color32::WHITE, 0.25), 0.55 * opacity)))
        }
        Kind::Ghost => {
            ui.painter().rect_filled(r, cr, alpha(mix(SURFACE, SURFACE_HI, hover), opacity));
            (alpha(mix(MUTED, TEXT, hover), opacity), Stroke::new(1.0_f32, alpha(mix(BORDER, BORDER_HI, hover), opacity)))
        }
        Kind::Danger => {
            ui.painter().rect_filled(r, cr, alpha(mix(DANGER, mix(DANGER, Color32::WHITE, 0.12), hover), opacity));
            (alpha(Color32::WHITE, opacity), Stroke::NONE)
        }
    };
    ui.painter().rect_stroke(r, cr, stroke, StrokeKind::Inside);
    let mut x = r.center().x - content_w / 2.0;
    if let Some(ic) = ic {
        icon(ui, Rect::from_center_size(Pos2::new(x + 8.0, r.center().y), Vec2::splat(16.0)), ic, fg);
        x += 16.0 + if text.is_empty() { 0.0 } else { S2 };
    }
    if !text.is_empty() {
        ui.painter().text(Pos2::new(x, r.center().y), Align2::LEFT_CENTER, text, font, fg);
    }
    if enabled { resp.on_hover_cursor(CursorIcon::PointingHand) } else { resp }
}

// ---------------------------------------------------------------- toggle switch

pub fn switch(ui: &mut Ui, gfx: &Gfx, id_src: &str, on: &mut bool, text: &str) -> bool {
    let font = semi(12.5);
    let text_w = elided(ui, text, font.clone(), TEXT, 400.0).size().x;
    let size = Vec2::new(S3 + 34.0 + S2 + text_w + S3 + 2.0, CONTROL_H);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let id = Id::new(("switch", id_src));
    let hover = anim(ui.ctx(), id.with("h"), resp.hovered(), 0.14);
    let t = anim(ui.ctx(), id.with("on"), *on, 0.22);
    let p = ui.painter();
    p.rect(rect, CornerRadius::same(19), mix(SURFACE, SURFACE_HI, hover), Stroke::new(1.0_f32, mix(BORDER, BORDER_HI, hover)), StrokeKind::Inside);
    let track = Rect::from_min_size(Pos2::new(rect.left() + S3, rect.center().y - 10.0), Vec2::new(34.0, 20.0));
    paint_toggle(ui, gfx, track, t, hover, 1.0);
    ui.painter().text(Pos2::new(track.right() + S2, rect.center().y), Align2::LEFT_CENTER, text, font, mix(MUTED, TEXT, t.max(hover)));
    let clicked = resp.clicked();
    resp.on_hover_cursor(CursorIcon::PointingHand);
    if clicked { *on = !*on; }
    clicked
}

/// The 34x20 track + knob used by every toggle. `t` = on-ness 0..1.
pub fn paint_toggle(ui: &Ui, gfx: &Gfx, track: Rect, t: f32, hover: f32, opacity: f32) {
    let p = ui.painter();
    p.rect_filled(track, CornerRadius::same(10), alpha(FIELD, opacity));
    p.rect_stroke(track, CornerRadius::same(10), Stroke::new(1.0_f32, alpha(BORDER_HI, opacity)), StrokeKind::Inside);
    if t > 0.0 { gradient(ui, &gfx.accent, track, CornerRadius::same(10), alpha(Color32::WHITE, t * opacity)); }
    let knob_x = egui::lerp(track.left() + 10.0..=track.right() - 10.0, t);
    ui.painter().circle_filled(Pos2::new(knob_x, track.center().y), 7.0 + hover * 0.6, alpha(mix(MUTED, Color32::WHITE, t), opacity));
}

/// Full-width settings row: title + description on the left, toggle on the right.
/// The whole row is clickable. Returns true when toggled.
#[allow(clippy::too_many_arguments)]
pub fn switch_row(ui: &mut Ui, gfx: &Gfx, id_src: &str, on: &mut bool, title: &str, desc: &str, enabled: bool) -> bool {
    let w = ui.available_width();
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 58.0), sense);
    let id = Id::new(("switch-row", id_src));
    let hover = anim(ui.ctx(), id.with("h"), enabled && resp.hovered(), 0.14);
    let t = anim(ui.ctx(), id.with("on"), *on, 0.22);
    let en = anim(ui.ctx(), id.with("e"), enabled, 0.2);
    let op = 0.4 + 0.6 * en;
    if hover > 0.0 { ui.painter().rect_filled(rect, CornerRadius::same(RADIUS_SM), alpha(SURFACE_HI, 0.6 * hover)); }
    let track = Rect::from_min_size(Pos2::new(rect.right() - S3 - 34.0, rect.center().y - 10.0), Vec2::new(34.0, 20.0));
    let text_w = track.left() - rect.left() - S3 - S4;
    paint_text(ui, Pos2::new(rect.left() + S3, rect.center().y - 9.0), Align2::LEFT_CENTER, title, semi(13.5), alpha(TEXT, op), text_w);
    paint_text(ui, Pos2::new(rect.left() + S3, rect.center().y + 10.0), Align2::LEFT_CENTER, desc, regular(12.0), alpha(MUTED, op), text_w);
    paint_toggle(ui, gfx, track, t, hover, op);
    let clicked = enabled && resp.clicked();
    if enabled { resp.on_hover_cursor(CursorIcon::PointingHand); }
    if clicked { *on = !*on; }
    clicked
}

/// Thin divider between rows inside a card.
pub fn divider(ui: &mut Ui) {
    let w = ui.available_width();
    let (r, _) = ui.allocate_exact_size(Vec2::new(w, 1.0), Sense::hover());
    ui.painter().line_segment([r.left_center(), r.right_center()], Stroke::new(1.0_f32, alpha(BORDER, 0.8)));
}

// ---------------------------------------------------------------- tabs

/// Text tabs with an eased sliding underline. Returns the newly picked tab.
pub fn tabs(ui: &mut Ui, id_src: &str, labels: &[&str], selected: usize) -> Option<usize> {
    let id = Id::new(("tabs", id_src));
    let font = semi(14.0);
    let pad = S4;
    let widths: Vec<f32> = labels.iter().map(|l| elided(ui, l, font.clone(), TEXT, 400.0).size().x + 2.0 * pad).collect();
    let total: f32 = widths.iter().sum::<f32>() + S1 * (labels.len().saturating_sub(1)) as f32;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(total, 40.0), Sense::hover());
    let mut x = rect.left();
    let mut lefts = Vec::with_capacity(labels.len());
    let mut picked = None;
    for (i, label) in labels.iter().enumerate() {
        let r = Rect::from_min_size(Pos2::new(x, rect.top()), Vec2::new(widths[i], rect.height()));
        lefts.push(x);
        let resp = ui.interact(r, id.with(i), Sense::click());
        let hover = anim(ui.ctx(), id.with(("h", i)), resp.hovered(), 0.12);
        let on = anim(ui.ctx(), id.with(("on", i)), i == selected, 0.2);
        if hover > 0.0 { ui.painter().rect_filled(r.shrink2(Vec2::new(2.0, 4.0)), CornerRadius::same(8), alpha(SURFACE, hover)); }
        let col = mix(mix(MUTED, TEXT, hover * 0.5), TEXT, on);
        ui.painter().text(r.center() - Vec2::new(0.0, 1.0), Align2::CENTER_CENTER, label, font.clone(), col);
        if resp.clicked() && i != selected { picked = Some(i); }
        resp.on_hover_cursor(CursorIcon::PointingHand);
        x += widths[i] + S1;
    }
    let sel = selected.min(labels.len().saturating_sub(1));
    let ux = ease(ui.ctx(), id.with("ux"), lefts.get(sel).copied().unwrap_or(rect.left()) - rect.left(), 0.26);
    let uw = ease(ui.ctx(), id.with("uw"), widths.get(sel).copied().unwrap_or(0.0), 0.26);
    let line = Rect::from_min_size(Pos2::new(rect.left() + ux + pad * 0.75, rect.bottom() - 3.0), Vec2::new((uw - pad * 1.5).max(4.0), 3.0));
    gradient_line(ui, line);
    picked
}

fn gradient_line(ui: &Ui, r: Rect) {
    ui.painter().rect_filled(r, CornerRadius::same(2), ACCENT);
}

// ---------------------------------------------------------------- slider

pub struct SliderSpec { pub min: f32, pub max: f32, pub step: f32, pub default: f32 }

/// Custom slider: gradient fill, eased handle that grows on hover, default-value tick,
/// double-click to reset. Returns the new value if the user changed it.
pub fn slider(ui: &mut Ui, gfx: &Gfx, id_src: &str, value: f32, spec: &SliderSpec, enabled: bool) -> Option<f32> {
    let w = ui.available_width();
    let sense = if enabled { Sense::click_and_drag() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 26.0), sense);
    let id = Id::new(("slider", id_src));
    let rail = Rect::from_center_size(rect.center(), Vec2::new(w - 20.0, 6.0));
    let span = (spec.max - spec.min).max(f32::EPSILON);
    let mut out = None;
    if enabled {
        if resp.double_clicked() {
            out = Some(spec.default);
        } else if resp.dragged() || resp.clicked() {
            if let Some(pos) = resp.interact_pointer_pos() {
                let t = ((pos.x - rail.left()) / rail.width()).clamp(0.0, 1.0);
                let raw = spec.min + t * span;
                let v = ((raw / spec.step).round() * spec.step).clamp(spec.min, spec.max);
                if (v - value).abs() > spec.step * 0.25 { out = Some(v); }
            }
        }
    }
    let target = ((out.unwrap_or(value) - spec.min) / span).clamp(0.0, 1.0);
    let dragging = resp.dragged();
    // While dragging the handle follows the pointer exactly; otherwise it glides.
    let t = if dragging {
        ease_snap(ui.ctx(), id.with("pos"), target);
        target
    } else {
        ease(ui.ctx(), id.with("pos"), target, 0.18)
    };
    let hover = anim(ui.ctx(), id.with("h"), enabled && (resp.hovered() || dragging), 0.14);
    let active = anim(ui.ctx(), id.with("a"), dragging, 0.12);
    let en = anim(ui.ctx(), id.with("e"), enabled, 0.2);
    let op = 0.35 + 0.65 * en;
    let p = ui.painter();
    let cr = CornerRadius::same(3);
    p.rect_filled(rail, cr, FIELD);
    p.rect_stroke(rail, cr, Stroke::new(1.0_f32, alpha(BORDER_HI, op)), StrokeKind::Outside);
    let dt = ((spec.default - spec.min) / span).clamp(0.0, 1.0);
    let dx = rail.left() + dt * rail.width();
    p.line_segment([Pos2::new(dx, rail.top() - 5.0), Pos2::new(dx, rail.bottom() + 5.0)], Stroke::new(1.5_f32, alpha(FAINT, op)));
    let hx = rail.left() + t * rail.width();
    let fill = Rect::from_min_max(rail.min, Pos2::new(hx.max(rail.left() + 6.0), rail.max.y));
    gradient(ui, &gfx.accent, fill, cr, alpha(Color32::WHITE, op));
    let p = ui.painter();
    let c = Pos2::new(hx, rail.center().y);
    if active > 0.0 || hover > 0.0 {
        p.circle_filled(c, 9.0 + 6.0 * active.max(hover * 0.5), alpha(ACCENT, 0.18 * active.max(hover * 0.6) * op));
    }
    p.circle_filled(c, 8.0 + hover * 1.5, alpha(Color32::WHITE, op));
    p.circle_stroke(c, 8.0 + hover * 1.5, Stroke::new(2.0_f32, alpha(ACCENT, op)));
    if enabled { resp.on_hover_cursor(CursorIcon::PointingHand); }
    out
}

// ---------------------------------------------------------------- segmented control

pub fn segmented(ui: &mut Ui, id_src: &str, options: &[&str], selected: usize) -> Option<usize> {
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 40.0), Sense::hover());
    let id = Id::new(("seg", id_src));
    let n = options.len().max(1) as f32;
    let inner = rect.shrink(4.0);
    let seg_w = inner.width() / n;
    let x = ease(ui.ctx(), id.with("x"), selected as f32, 0.24);
    let p = ui.painter();
    p.rect(rect, CornerRadius::same(11), FIELD, Stroke::new(1.0_f32, BORDER), StrokeKind::Inside);
    let pill = Rect::from_min_size(Pos2::new(inner.left() + x * seg_w, inner.top()), Vec2::new(seg_w, inner.height()));
    p.rect(pill, CornerRadius::same(8), SURFACE_HI, Stroke::new(1.0_f32, alpha(ACCENT, 0.7)), StrokeKind::Inside);
    let mut picked = None;
    for (i, opt) in options.iter().enumerate() {
        let r = Rect::from_min_size(Pos2::new(inner.left() + i as f32 * seg_w, inner.top()), Vec2::new(seg_w, inner.height()));
        let resp = ui.interact(r, id.with(i), Sense::click());
        let hover = anim(ui.ctx(), id.with(("h", i)), resp.hovered(), 0.12);
        let near = (1.0 - (x - i as f32).abs()).clamp(0.0, 1.0);
        let col = mix(mix(MUTED, TEXT, hover * 0.6), TEXT, near);
        paint_text(ui, r.center(), Align2::CENTER_CENTER, opt, semi(12.5), col, seg_w - S2);
        if resp.clicked() && i != selected { picked = Some(i); }
        resp.on_hover_cursor(CursorIcon::PointingHand);
    }
    picked
}

// ---------------------------------------------------------------- layout helpers

pub fn card<R>(ui: &mut Ui, pad: i8, add: impl FnOnce(&mut Ui) -> R) -> egui::InnerResponse<R> {
    egui::Frame::new()
        .fill(SURFACE)
        .stroke(Stroke::new(1.0_f32, BORDER))
        .corner_radius(CornerRadius::same(RADIUS))
        .inner_margin(Margin::same(pad))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
}

pub fn section(ui: &mut Ui, title: &str, desc: &str) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = S3;
        label(ui, title, semi(15.0), TEXT);
        ui.add_space(0.0);
        label(ui, desc, regular(12.5), MUTED);
    });
    ui.add_space(S3);
}

/// Lays out `n` equal-width columns with a fixed gutter; every column gets an exact width.
pub fn columns(ui: &mut Ui, n: usize, gutter: f32, mut add: impl FnMut(&mut Ui, usize)) {
    let total = ui.available_width();
    let w = ((total - gutter * (n as f32 - 1.0)) / n as f32).floor();
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = gutter;
        for i in 0..n {
            ui.allocate_ui_with_layout(Vec2::new(w, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                ui.set_width(w);
                add(ui, i);
            });
        }
    });
}

pub fn text_field(ui: &mut Ui, id_src: &str, value: &mut String, hint: &str, width: f32) -> Response {
    ui.add(
        egui::TextEdit::singleline(value)
            .id(Id::new(("field", id_src)))
            .hint_text(egui::RichText::new(hint).color(FAINT))
            .font(regular(13.5))
            .text_color(TEXT)
            .margin(Margin::symmetric(12, 10))
            .desired_width(width - 24.0)
            .min_size(Vec2::new(width, CONTROL_H)),
    )
}

pub fn dot(ui: &Ui, center: Pos2, color: Color32, ripple: f32) {
    let p = ui.painter();
    if ripple > 0.0 && ripple < 1.0 {
        p.circle_stroke(center, 4.0 + 10.0 * ripple, Stroke::new(1.5_f32, alpha(color, 1.0 - ripple)));
    }
    p.circle_filled(center, 6.5, alpha(color, 0.18));
    p.circle_filled(center, 3.5, color);
}

pub fn pill(ui: &mut Ui, text: &str, color: Color32) -> Response {
    let font = semi(11.5);
    let g = elided(ui, text, font, color, 400.0);
    let size = g.size() + Vec2::new(2.0 * S3, 2.0 * 6.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::hover());
    let p = ui.painter();
    p.rect(rect, CornerRadius::same(255), alpha(color, 0.12), Stroke::new(1.0_f32, alpha(color, 0.35)), StrokeKind::Inside);
    p.galley(rect.center() - g.size() / 2.0, g, color);
    resp
}

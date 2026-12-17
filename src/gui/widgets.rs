//! Shared themed controls and custom drawing helpers.
use super::*;

/// An opaque colour with its alpha replaced (egui 0.33's
/// Color32 has no `with_alpha`; all colours this is applied
/// to here are opaque, so rebuilding from unmultiplied
/// channels is exact).
pub fn with_alpha(c: egui::Color32, a: u8) -> egui::Color32 {
    egui::Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}

/// Per-channel linear interpolation between two colours.
pub fn lerp_color(a: egui::Color32, b: egui::Color32, t: f32) -> egui::Color32 {
    let t = t.clamp(0.0, 1.0);
    let ch = |x: u8, y: u8| -> u8 { (x as f32 + (y as f32 - x as f32) * t).round() as u8 };
    egui::Color32::from_rgba_unmultiplied(
        ch(a.r(), b.r()),
        ch(a.g(), b.g()),
        ch(a.b(), b.b()),
        ch(a.a(), b.a()),
    )
}

/// Paint a vertical gradient inside a rounded rect (0.6.0).
/// egui has no gradient fill, so this draws thin horizontal
/// strips whose x-extent is clipped by the corner circles —
/// at 2px per strip the steps are invisible in practice. Used
/// for the header band, gradient buttons, the selected
/// segment/chip, and the popup's placeholder hero.
pub fn paint_vertical_gradient(
    painter: &egui::Painter,
    rect: egui::Rect,
    radius: f32,
    top: egui::Color32,
    bottom: egui::Color32,
) {
    let h = rect.height();
    if h <= 0.0 || rect.width() <= 0.0 {
        return;
    }
    let strips = ((h / 2.0).ceil() as usize).clamp(4, 64);
    let r = radius.min(rect.width() / 2.0).min(h / 2.0);
    for i in 0..strips {
        let y0 = rect.top() + h * (i as f32 / strips as f32);
        let y1 = rect.top() + h * ((i + 1) as f32 / strips as f32);
        let yc = (y0 + y1) / 2.0;
        // Horizontal inset imposed by the corner circle at
        // this strip's centre height (0 outside the corners).
        let dy = if yc < rect.top() + r {
            r - (yc - rect.top())
        } else if yc > rect.bottom() - r {
            r - (rect.bottom() - yc)
        } else {
            0.0
        };
        let inset = if dy > 0.0 {
            r - (r * r - dy * dy).max(0.0).sqrt()
        } else {
            0.0
        };
        let strip = egui::Rect::from_min_max(
            egui::pos2(rect.left() + inset, y0),
            egui::pos2(rect.right() - inset, y1 + 0.75),
        );
        painter.rect_filled(
            strip,
            0.0,
            lerp_color(top, bottom, (i as f32 + 0.5) / strips as f32),
        );
    }
}

/// A single, inert mesh fading inward from the four client-area edges.
pub(super) fn inward_edge_glow(rect: egui::Rect) -> Option<egui::Mesh> {
    if !rect.is_positive() || !rect.is_finite() {
        return None;
    }
    let inset = 8.0_f32.min(rect.width() / 4.0).min(rect.height() / 4.0);
    let inner = rect.shrink(inset);
    let outer_corners = [
        rect.left_top(),
        rect.right_top(),
        rect.right_bottom(),
        rect.left_bottom(),
    ];
    let inner_corners = [
        inner.left_top(),
        inner.right_top(),
        inner.right_bottom(),
        inner.left_bottom(),
    ];
    let mut mesh = egui::Mesh::default();
    for corner in outer_corners {
        mesh.colored_vertex(corner, with_alpha(ACCENT, 76));
    }
    for corner in inner_corners {
        mesh.colored_vertex(corner, egui::Color32::TRANSPARENT);
    }
    for i in 0..4_u32 {
        let next = (i + 1) % 4;
        mesh.add_triangle(i, next, 4 + next);
        mesh.add_triangle(i, 4 + next, 4 + i);
    }
    Some(mesh)
}

#[cfg(test)]
#[test]
fn inward_edge_glow_stays_at_the_edges_with_a_clear_center() {
    let rect = egui::Rect::from_min_size(egui::pos2(12.0, 20.0), egui::vec2(520.0, 585.0));
    let mesh = inward_edge_glow(rect).unwrap();
    assert_eq!(mesh.indices.len(), 24);
    assert_eq!(mesh.vertices.len(), 8);
    assert!(mesh.vertices.iter().all(|vertex| rect.contains(vertex.pos)));
    assert!(mesh.vertices[..4]
        .iter()
        .all(|vertex| vertex.color.a() == 76));
    assert!(mesh.vertices[4..].iter().all(|vertex| {
        vertex.color == egui::Color32::TRANSPARENT && rect.shrink(8.0).contains(vertex.pos)
    }));
    assert!(inward_edge_glow(egui::Rect::NOTHING).is_none());
}

/// The 1px top-highlight line on a raised surface (0.6.0):
/// a short light stroke along the top edge, inset by the
/// corner radius so it never touches the corners.
pub fn paint_top_highlight(painter: &egui::Painter, rect: egui::Rect, radius: f32) {
    let y = rect.top() + 0.5;
    painter.line_segment(
        [
            egui::pos2(rect.left() + radius, y),
            egui::pos2(rect.right() - radius, y),
        ],
        egui::Stroke::new(1.0_f32, with_alpha(TOP_HIGHLIGHT, 110)),
    );
}

/// A soft fake shadow/glow (0.6.0): three nested rounded
/// rects of increasing size and decreasing alpha — egui's
/// painter has no blur, so this is the closest equivalent of
/// the mockups' blurred drop shadows / red button glow.
pub fn paint_soft_glow(
    painter: &egui::Painter,
    rect: egui::Rect,
    radius: f32,
    color: egui::Color32,
) {
    for (expand, alpha) in [(6.0_f32, 10_u8), (4.0, 18), (2.0, 28)] {
        painter.rect_filled(
            rect.expand(expand),
            radius + expand,
            with_alpha(color, alpha),
        );
    }
}

/// A card frame (0.5.0): CARD fill, hairline outline, rounded
/// corners, 12px inner padding, 8px of space below so stacked
/// cards separate on the 4/8 grid. 0.6.0 adds a soft drop
/// shadow (Frame shadows are real egui; the matching top
/// highlight is painted by `premium_card`).
pub fn card_frame() -> egui::Frame {
    egui::Frame::NONE
        .fill(CARD)
        .stroke(egui::Stroke::new(1.0_f32, HAIRLINE))
        .corner_radius(RADIUS)
        .shadow(egui::epaint::Shadow {
            offset: [0, 2],
            blur: 8,
            spread: 0,
            color: egui::Color32::from_black_alpha(36),
        })
        .inner_margin(egui::Margin::same(16))
        .outer_margin(egui::Margin {
            left: 0,
            right: 0,
            top: 0,
            bottom: 12,
        })
}

/// Show a card and paint its 1px top highlight (0.6.0) — the
/// standard raised container everywhere in the app.
pub fn premium_card<R>(ui: &mut egui::Ui, add_contents: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let shown = card_frame().show(ui, add_contents);
    paint_top_highlight(ui.painter(), shown.response.rect, RADIUS as f32);
    shown.inner
}

/// Section heading (0.5.0), restyled 0.6.0 as a micro-label:
/// small, strong, uppercase, faint — the mockups' section
/// voice ("ENGINE", "RECENT", "TRAY & STARTUP"). egui has no
/// letter-spacing API, so the mockups' letterspaced labels
/// are honestly approximated by case + size + weight alone.
pub fn section_heading(text: &str) -> egui::RichText {
    egui::RichText::new(text.to_uppercase())
        .strong()
        .color(TEXT_FAINT)
        .size(11.0)
}

/// A focus ring for custom-painted controls (0.6.0): an
/// accent outline just outside the rect, matching the ring
/// egui draws around focused stock widgets in spirit.
pub fn paint_focus_ring(painter: &egui::Painter, rect: egui::Rect, radius: f32) {
    painter.rect_stroke(
        rect.expand(1.5),
        egui::CornerRadius::same((radius + 1.5) as u8),
        egui::Stroke::new(1.5_f32, ACCENT),
        egui::epaint::StrokeKind::Outside,
    );
}

/// A primary action (0.16.0) uses a soft accent fill, a thin
/// accent stroke and cream text. Selected chips reuse the
/// painter with the same soft fill. Selected chips
/// reuse the painter with their own dark fill and light text.
/// Implements `Widget` so every 0.5.0 call site
/// (`ui.add`, `ui.add_enabled`, `ui.add_sized`, `.min_size`)
/// works unchanged; interaction (hover/press/focus, Space /
/// Enter activation) comes from the same `Sense::click`
/// machinery the stock Button uses.
pub struct GradientButton {
    text: String,
    min_size: egui::Vec2,
    top: egui::Color32,
    bottom: egui::Color32,
    glow: bool,
    inverse_text: bool,
    /// Label size override (chips render at 12.5, buttons at
    /// the theme's Button size).
    text_size: Option<f32>,
}

pub fn primary_button(text: &str) -> GradientButton {
    GradientButton {
        text: text.to_string(),
        min_size: egui::Vec2::ZERO,
        top: ACCENT_SOFT_TOP,
        bottom: ACCENT_SOFT_BOTTOM,
        glow: true,
        inverse_text: false,
        text_size: None,
    }
}

impl GradientButton {
    pub fn min_size(mut self, min_size: egui::Vec2) -> Self {
        self.min_size = min_size;
        self
    }
}

impl egui::Widget for GradientButton {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let enabled = ui.is_enabled();
        let text_color = if !enabled {
            TEXT_FAINT
        } else if self.inverse_text {
            TEXT_INVERSE
        } else {
            TEXT
        };
        let rich = egui::RichText::new(&self.text).strong().color(text_color);
        let rich = match self.text_size {
            Some(s) => rich.size(s),
            None => rich,
        };
        let galley = egui::WidgetText::from(rich).into_galley(
            ui,
            Some(egui::TextWrapMode::Extend),
            f32::INFINITY,
            egui::TextStyle::Button,
        );
        let padding = ui.spacing().button_padding;
        let desired = egui::vec2(
            galley.size().x + padding.x * 2.0,
            (galley.size().y + padding.y * 2.0).max(ui.spacing().interact_size.y),
        );
        let size = desired.max(self.min_size);
        let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, &self.text)
        });
        if ui.is_rect_visible(rect) {
            let radius = RADIUS as f32;
            let (mut top, mut bottom) = (self.top, self.bottom);
            if !enabled {
                top = CARD2;
                bottom = CARD2;
            } else if response.is_pointer_button_down_on() {
                let target = if self.inverse_text {
                    egui::Color32::WHITE
                } else {
                    egui::Color32::BLACK
                };
                top = lerp_color(top, target, 0.12);
                bottom = lerp_color(bottom, target, 0.12);
            } else if response.hovered() {
                top = lerp_color(top, egui::Color32::WHITE, 0.06);
                bottom = lerp_color(bottom, egui::Color32::WHITE, 0.06);
            }
            let painter = ui.painter();
            if self.glow && enabled {
                paint_soft_glow(painter, rect, radius, ACCENT_DARK);
            }
            paint_vertical_gradient(painter, rect, radius, top, bottom);
            // Thin accent stroke plus a quiet top highlight.
            painter.rect_stroke(
                rect,
                egui::CornerRadius::same(RADIUS),
                egui::Stroke::new(1.0_f32, ACCENT_STROKE),
                egui::epaint::StrokeKind::Inside,
            );
            painter.line_segment(
                [
                    egui::pos2(rect.left() + radius, rect.top() + 0.5),
                    egui::pos2(rect.right() - radius, rect.top() + 0.5),
                ],
                egui::Stroke::new(1.0_f32, with_alpha(TOP_HIGHLIGHT, 90)),
            );
            if response.has_focus() {
                paint_focus_ring(painter, rect, radius);
            }
            painter.galley(rect.center() - galley.size() / 2.0, galley, text_color);
        }
        response
    }
}

/// A selectable chip (0.6.0): the popup's format choices and
/// playlist choice, restyled from the old combo box /
/// selectable labels. Selected = deep-red gradient fill +
/// accent outline + white strong text; unselected = raised
/// ghost (CARD2 fill, hairline stroke, dim text).
pub fn chip(ui: &mut egui::Ui, label: &str, selected: bool) -> egui::Response {
    if selected {
        let resp = ui.add(GradientButton {
            text: label.to_string(),
            min_size: egui::vec2(0.0, 28.0),
            top: CHIP_GRAD_TOP,
            bottom: ACCENT_DARK,
            glow: false,
            inverse_text: false,
            text_size: Some(12.5),
        });
        // Thin accent outline over the soft fill (0.16.0).
        ui.painter().rect_stroke(
            resp.rect,
            egui::CornerRadius::same(RADIUS),
            egui::Stroke::new(1.0_f32, ACCENT_STROKE),
            egui::epaint::StrokeKind::Inside,
        );
        resp
    } else {
        let galley = egui::WidgetText::from(egui::RichText::new(label).color(TEXT_DIM).size(12.5))
            .into_galley(
                ui,
                Some(egui::TextWrapMode::Extend),
                f32::INFINITY,
                egui::TextStyle::Button,
            );
        let size = egui::vec2(galley.size().x + 26.0, 28.0);
        let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
        if ui.is_rect_visible(rect) {
            let radius = RADIUS as f32;
            let fill = if response.is_pointer_button_down_on() {
                CARD
            } else if response.hovered() {
                CONTROL_BG_HOVER
            } else {
                CARD2
            };
            let painter = ui.painter();
            painter.rect_filled(rect, radius, fill);
            painter.rect_stroke(
                rect,
                egui::CornerRadius::same(radius as u8),
                egui::Stroke::new(
                    1.0_f32,
                    if response.hovered() {
                        STROKE_SOFT
                    } else {
                        HAIRLINE
                    },
                ),
                egui::epaint::StrokeKind::Inside,
            );
            paint_top_highlight(painter, rect, radius);
            if response.has_focus() {
                paint_focus_ring(painter, rect, radius);
            }
            painter.galley(rect.center() - galley.size() / 2.0, galley, TEXT_DIM);
        }
        response
    }
}

/// A toggle switch (0.6.0), painter-drawn to the mockup's
/// geometry: 36×20 pill track (accent when on, #363638 when
/// off) with a white knob. Replaces checkboxes where the
/// mockups show switches; the response's `changed()` works
/// like the stock checkbox's.
pub fn switch(ui: &mut egui::Ui, on: &mut bool, accessible_name: &str) -> egui::Response {
    let size = egui::vec2(36.0, 20.0);
    let (rect, mut response) = ui.allocate_exact_size(size, egui::Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::WidgetType::Checkbox,
            ui.is_enabled(),
            *on,
            accessible_name,
        )
    });
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let mut track = if *on {
            ACCENT
        } else {
            egui::Color32::from_rgb(0x36, 0x36, 0x38)
        };
        if !ui.is_enabled() {
            track = lerp_color(track, egui::Color32::from_rgb(0x4A, 0x4A, 0x4C), 0.5);
        } else if response.hovered() {
            track = lerp_color(track, egui::Color32::WHITE, 0.05);
        }
        painter.rect_filled(rect, 10.0, track);
        let knob_x = if *on {
            rect.right() - 10.0
        } else {
            rect.left() + 10.0
        };
        let knob = egui::pos2(knob_x, rect.center().y);
        painter.circle_filled(
            knob + egui::vec2(0.0, 1.0),
            7.0,
            egui::Color32::from_black_alpha(70),
        );
        painter.circle_filled(knob, 7.0, egui::Color32::WHITE);
        if response.has_focus() {
            paint_focus_ring(painter, rect, 10.0);
        }
    }
    response
}

/// Drawn line icons (0.6.0) — the mockups replace the ⚙ / ⬇ /
/// 📂 text glyphs with simple stroke icons. `scale` 1.0 ≈ a
/// 16px icon box around `center`.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IconKind {
    Settings,
}

pub fn paint_icon(
    painter: &egui::Painter,
    kind: IconKind,
    center: egui::Pos2,
    scale: f32,
    color: egui::Color32,
    _tray_color: egui::Color32,
) {
    let at = |dx: f32, dy: f32| center + egui::vec2(dx * scale, dy * scale);
    match kind {
        IconKind::Settings => {
            let tooth = [7.0, 9.0, 9.0, 7.0];
            let outline: Vec<_> = (0..32)
                .map(|index| {
                    let angle = index as f32 * std::f32::consts::TAU / 32.0;
                    let radius = tooth[index % tooth.len()];
                    at(radius * angle.cos(), radius * angle.sin())
                })
                .collect();
            painter.add(egui::Shape::closed_line(
                outline,
                egui::Stroke::new(1.3 * scale, color),
            ));
            painter.circle_stroke(center, 2.7 * scale, egui::Stroke::new(1.4 * scale, color));
        }
    }
}

/// A visible focus ring for text fields (0.6.0): the mockup's
/// link field carries an accent outline plus a faint deep-red
/// outer glow while focused. Painted strokes only — the field
/// underneath is untouched.
pub fn paint_focus_ring_for_field(ui: &egui::Ui, resp: &egui::Response) {
    if resp.has_focus() {
        let painter = ui.painter();
        painter.rect_stroke(
            resp.rect.expand(3.0),
            egui::CornerRadius::same(RADIUS + 3),
            egui::Stroke::new(1.0_f32, ACCENT_DARK),
            egui::epaint::StrokeKind::Outside,
        );
        painter.rect_stroke(
            resp.rect.expand(1.0),
            egui::CornerRadius::same(RADIUS + 1),
            egui::Stroke::new(1.5_f32, ACCENT),
            egui::epaint::StrokeKind::Outside,
        );
    }
}

/// A small status dot, PAINTED as a filled circle (0.5.1) —
/// never the "●" character: U+25CF is missing from egui's
/// default font, so the text version rendered as a hollow
/// square on Windows (v0.5.0 field captures). Allocates a
/// 10×10 box and paints the circle inside it.
pub fn status_dot(ui: &mut egui::Ui, color: egui::Color32) {
    let (rect, _resp) = ui.allocate_exact_size(egui::vec2(10.0, 10.0), egui::Sense::hover());
    ui.painter().circle_filled(rect.center(), 3.5, color);
}

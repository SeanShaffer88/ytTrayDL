//! Shared palette, icon and egui theme.

/// Crimson accent for marks that must remain readable on charcoal. It marks focus, selection and status
/// only; it never fills a large surface.
pub const ACCENT: egui::Color32 = egui::Color32::from_rgb(0xD2, 0x67, 0x7C);
pub const ACCENT_DARK: egui::Color32 = egui::Color32::from_rgb(0x32, 0x15, 0x1D);
/// Soft accent fills (0.16.0): primary buttons and selected
/// chips use these quiet red-tinted surfaces with a thin
/// ACCENT_STROKE outline and neutral text, not a solid accent
/// fill. Neutral text on either fill passes body contrast.
pub const ACCENT_SOFT_TOP: egui::Color32 = egui::Color32::from_rgb(0x55, 0x24, 0x31);
pub const ACCENT_SOFT_BOTTOM: egui::Color32 = egui::Color32::from_rgb(0x42, 0x1A, 0x25);
/// Thin outline for soft accent surfaces (0.16.0).
pub const ACCENT_STROKE: egui::Color32 = egui::Color32::from_rgb(0xA0, 0x4C, 0x5F);
pub const PANEL_BG: egui::Color32 = egui::Color32::from_rgb(0x20, 0x21, 0x25);
pub const HAIRLINE: egui::Color32 = egui::Color32::from_rgb(0x3D, 0x40, 0x46);
pub const TEXT_INVERSE: egui::Color32 = egui::Color32::from_rgb(0x20, 0x21, 0x25);
pub const TEXT: egui::Color32 = egui::Color32::from_rgb(0xF2, 0xF3, 0xF5);
pub const TEXT_DIM: egui::Color32 = egui::Color32::from_rgb(0xCB, 0xCD, 0xD3);
pub const TEXT_FAINT: egui::Color32 = egui::Color32::from_rgb(0xAB, 0xAE, 0xB8);
pub const OK_GREEN: egui::Color32 = egui::Color32::from_rgb(0x85, 0xC4, 0x9B);
/// Card fill: panels-within-the-panel (0.5.0 polish pass).
pub const CARD: egui::Color32 = egui::Color32::from_rgb(0x28, 0x28, 0x28);
/// Control fill at rest / on hover (0.5.0; the rest fill is
/// CARD2 since 0.6.0 — controls sit one step above the cards).
pub const CONTROL_BG: egui::Color32 = CARD2;
pub const CONTROL_BG_HOVER: egui::Color32 = egui::Color32::from_rgb(0x37, 0x39, 0x40);
/// Raised surface (0.6.0 premium pass): one step lighter than
/// CARD — buttons, chips, value readouts, anything that sits
/// ON a card instead of being the card.
pub const CARD2: egui::Color32 = egui::Color32::from_rgb(0x2D, 0x2F, 0x35);
/// Recessed surface (0.6.0): darker than the panel itself —
/// wells, text fields, the segmented-control track, the panel
/// footer bar. Depth comes from pairing this with CARD/CARD2.
pub const WELL: egui::Color32 = egui::Color32::from_rgb(0x17, 0x18, 0x19);
/// Darker outline for recessed surfaces (0.6.0).
pub const STROKE_DARK: egui::Color32 = egui::Color32::from_rgb(0x3D, 0x40, 0x46);
/// The 1px light line painted along a card's top edge
/// (0.6.0) — the cheapest depth cue egui can draw.
pub const TOP_HIGHLIGHT: egui::Color32 = egui::Color32::from_rgb(0x50, 0x52, 0x5A);
/// Gradient top for the selected format chip (0.6.0); its
/// bottom is ACCENT_DARK.
pub const CHIP_GRAD_TOP: egui::Color32 = ACCENT_SOFT_TOP;
/// Slightly stronger outline than HAIRLINE, for interactive
/// controls on hover so they read as touchable (0.5.0).
pub const STROKE_SOFT: egui::Color32 = egui::Color32::from_rgb(0x50, 0x52, 0x5A);
/// Tinted fill for the panel failure banner (0.5.0; was an
/// inline colour in the panel before).
pub const DANGER_BG: egui::Color32 = egui::Color32::from_rgb(0x2A, 0x0E, 0x0E);
/// Corner-radius tokens (0.5.0): cards/windows/widgets share
/// the large radius; egui applies ONE radius per widget state,
/// so small controls inherit it too (noted in DESIGN.md).
pub const RADIUS: u8 = 9;
/// Default inner size of the standalone Settings window
/// (0.5.1; Settings was a slide-out drawer in 0.2.1–0.5.0).
/// Shared opening size for work windows, not the dock or quick prompts.
pub const WORK_WINDOW_SIZE: [f32; 2] = [760.0, 640.0];

pub fn work_window_size(capacity: [f32; 2]) -> [f32; 2] {
    std::array::from_fn(|axis| WORK_WINDOW_SIZE[axis].min(capacity[axis].max(1.0)))
}

pub fn work_viewport_size(ctx: &egui::Context, preferred_min: [f32; 2]) -> ([f32; 2], [f32; 2]) {
    let capacity = ctx
        .input(|input| input.viewport().monitor_size)
        .map(|size| [(size.x - 48.0).max(1.0), (size.y - 96.0).max(1.0)])
        .unwrap_or(WORK_WINDOW_SIZE);
    let minimum = std::array::from_fn(|axis| preferred_min[axis].min(capacity[axis]));
    (work_window_size(capacity), minimum)
}

#[cfg(test)]
#[test]
fn work_window_default_is_consistent_but_fits_a_small_display() {
    assert_eq!(work_window_size([1920.0, 1080.0]), [760.0, 640.0]);
    assert_eq!(work_window_size([600.0, 400.0]), [600.0, 400.0]);
}

/// Runtime-generated window/tray icon: white down-arrow on a black
/// rounded square with a red outline (matches assets/icon.ico).
pub fn app_icon_data() -> egui::IconData {
    let size = 64usize;
    let mut rgba = vec![0u8; size * size * 4];
    let put = |rgba: &mut Vec<u8>, x: usize, y: usize, c: [u8; 4]| {
        if x < size && y < size {
            let i = (y * size + x) * 4;
            rgba[i..i + 4].copy_from_slice(&c);
        }
    };
    for y in 0..size {
        for x in 0..size {
            let border = x < 3 || y < 3 || x >= size - 3 || y >= size - 3;
            let in_arrow_shaft = (28..36).contains(&x) && (14..38).contains(&y);
            let in_arrow_head = (38..50).contains(&y) && {
                let half = (y - 38) as i32;
                (32 - (12 - half.min(12))) as usize <= x && x <= (32 + (12 - half.min(12))) as usize
            };
            let in_tray_line = (52..55).contains(&y) && (16..48).contains(&x);
            let px = if border {
                [0xE5, 0x48, 0x4D, 0xFF]
            } else if in_arrow_shaft || in_arrow_head {
                [0xF5, 0xF5, 0xF5, 0xFF]
            } else if in_tray_line {
                [0xE5, 0x48, 0x4D, 0xFF]
            } else {
                [0x10, 0x10, 0x10, 0xFF]
            };
            put(&mut rgba, x, y, px);
        }
    }
    egui::IconData {
        rgba,
        width: size as u32,
        height: size as u32,
    }
}

/// The central theme (0.5.0 polish pass). Before 0.5.0 this
/// only swapped colours onto egui's defaults — square corners,
/// default spacing, default type sizes — which is why the app
/// read as "default egui". Now it sets the full style: a type
/// scale, a 4/8 spacing grid, corner radii, widget visuals for
/// every interaction state, window shadow/stroke, and slider /
/// scrollbar / progress styling (those widgets all read their
/// look from these visuals and spacing values).
pub fn apply_theme(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();

    // Type scale (0.16.0): Heading 18.5 / Body 13.5 / Button 13.5 / Small 11.5,
    // keeping each style's existing font family.
    let resized = |styles: &std::collections::BTreeMap<egui::TextStyle, egui::FontId>,
                   key: &egui::TextStyle,
                   size: f32|
     -> egui::FontId {
        styles
            .get(key)
            .map(|f| egui::FontId::new(size, f.family.clone()))
            .unwrap_or_else(|| egui::FontId::new(size, egui::FontFamily::Proportional))
    };
    let old = &style.text_styles;
    style.text_styles = [
        (
            egui::TextStyle::Heading,
            resized(old, &egui::TextStyle::Heading, 18.5),
        ),
        (
            egui::TextStyle::Body,
            resized(old, &egui::TextStyle::Body, 13.5),
        ),
        (
            egui::TextStyle::Button,
            resized(old, &egui::TextStyle::Button, 13.5),
        ),
        (
            egui::TextStyle::Small,
            resized(old, &egui::TextStyle::Small, 11.5),
        ),
        (
            egui::TextStyle::Monospace,
            resized(old, &egui::TextStyle::Monospace, 12.5),
        ),
    ]
    .into();

    // Spacing on a 4/8 grid.
    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.window_margin = egui::Margin::same(16);
    style.spacing.menu_margin = egui::Margin::same(8);
    style.spacing.button_padding = egui::vec2(10.0, 5.0);
    style.spacing.interact_size = egui::vec2(40.0, 24.0);
    style.spacing.indent = 18.0;
    style.spacing.icon_width = 18.0;
    style.spacing.icon_spacing = 6.0;
    style.spacing.slider_width = 150.0;
    // Thin slider track (0.6.0): the mockups' 4px rail with a
    // round thumb, instead of egui's chunky 8px default rail.
    style.spacing.slider_rail_height = 4.0;
    style.spacing.combo_width = 150.0;
    style.spacing.text_edit_width = 220.0;
    style.spacing.tooltip_width = 320.0;
    style.spacing.scroll.bar_width = 10.0;
    style.spacing.scroll.handle_min_length = 24.0;

    // Widget + window visuals.
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = PANEL_BG;
    visuals.window_fill = PANEL_BG;
    // Recessed fields (text edits, combo boxes) sit in a well
    // (0.6.0) — darker than the panel around them.
    visuals.extreme_bg_color = WELL;
    visuals.faint_bg_color = CARD;
    visuals.code_bg_color = CARD;
    visuals.hyperlink_color = ACCENT;
    visuals.warn_fg_color = egui::Color32::from_rgb(0xFA, 0xBD, 0x2F);
    visuals.error_fg_color = ACCENT;
    visuals.window_corner_radius = egui::CornerRadius::same(10);
    visuals.menu_corner_radius = egui::CornerRadius::same(RADIUS);
    visuals.window_stroke = egui::Stroke::new(1.0_f32, HAIRLINE);
    visuals.window_shadow = egui::epaint::Shadow {
        offset: [0, 10],
        blur: 28,
        spread: 0,
        color: egui::Color32::from_black_alpha(72),
    };
    visuals.popup_shadow = egui::epaint::Shadow {
        offset: [0, 6],
        blur: 18,
        spread: 0,
        color: egui::Color32::from_black_alpha(56),
    };
    // Sliders show their filled portion in the selection
    // colour (the bright accent below, since 0.6.0).
    visuals.slider_trailing_fill = true;
    // Round slider thumbs (0.6.0).
    visuals.handle_shape = egui::style::HandleShape::Circle;

    let wv = |bg: egui::Color32, stroke: egui::Color32| egui::style::WidgetVisuals {
        bg_fill: bg,
        weak_bg_fill: bg,
        bg_stroke: egui::Stroke::new(1.0_f32, stroke),
        corner_radius: egui::CornerRadius::same(RADIUS),
        fg_stroke: egui::Stroke::new(1.0_f32, TEXT),
        expansion: 0.0,
    };
    visuals.widgets.noninteractive = wv(PANEL_BG, HAIRLINE);
    visuals.widgets.inactive = wv(CONTROL_BG, HAIRLINE);
    visuals.widgets.hovered = wv(CONTROL_BG_HOVER, STROKE_SOFT);
    visuals.widgets.active = wv(ACCENT_SOFT_BOTTOM, ACCENT_STROKE);
    visuals.widgets.open = wv(CONTROL_BG_HOVER, STROKE_SOFT);
    // Selection is the bright accent since 0.6.0: it drives
    // the slider's filled trail, progress-bar fills, selected
    // combo entries and text selection — the mockups' red is
    // the bright one, not the deep red 0.5.0 used here.
    // Selection (0.16.0): the soft accent fill with cream
    // text. It drives slider trails, progress fills, selected
    // combo entries and text selection, so it stays calm at
    // every size and keeps body contrast for selected text.
    visuals.selection.bg_fill = ACCENT_SOFT_TOP;
    visuals.selection.stroke = egui::Stroke::new(1.0_f32, TEXT);

    style.visuals = visuals;
    ctx.set_style(style);
}

#[cfg(test)]
mod theme_contrast_tests {
    use super::*;
    use crate::gui::lerp_color;
    fn luminance(color: egui::Color32) -> f64 {
        let linear = |v: u8| {
            let c = f64::from(v) / 255.0;
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(color.r()) + 0.7152 * linear(color.g()) + 0.0722 * linear(color.b())
    }
    fn contrast(a: egui::Color32, b: egui::Color32) -> f64 {
        let a = luminance(a);
        let b = luminance(b);
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }
    #[test]
    fn core_dark_text_pairs_and_primary_button_meet_body_contrast() {
        for (foreground, background) in [
            (TEXT, PANEL_BG),
            (TEXT, CARD),
            (TEXT, CARD2),
            (TEXT_DIM, CARD),
            (TEXT_FAINT, CARD2),
            (TEXT, ACCENT_SOFT_TOP),
            (TEXT, ACCENT_SOFT_BOTTOM),
        ] {
            assert!(
                contrast(foreground, background) >= 4.5,
                "contrast {:.2}",
                contrast(foreground, background)
            );
        }
        for amount in [0.06, 0.08] {
            assert!(
                contrast(
                    TEXT,
                    lerp_color(ACCENT_SOFT_TOP, egui::Color32::WHITE, amount)
                ) >= 4.5
            );
        }
        // The accent itself is a UI and large-text colour on
        // the dark surfaces: it must stay clearly visible.
        assert!(contrast(ACCENT, PANEL_BG) >= 3.0);
    }
    #[test]
    fn theme_installs_shared_palette() {
        let ctx = egui::Context::default();
        apply_theme(&ctx);
        let visuals = &ctx.style().visuals;
        assert_eq!(visuals.panel_fill, PANEL_BG);
        assert_eq!(visuals.widgets.inactive.bg_fill, CARD2);
        assert_eq!(visuals.selection.bg_fill, ACCENT_SOFT_TOP);
        assert_eq!(visuals.selection.stroke.color, TEXT);
    }
}

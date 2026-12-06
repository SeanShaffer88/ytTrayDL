//! Folder controls for the download confirmation popup.

use std::path::{Path, PathBuf};
use yttraydl::download_folder::DownloadFolderChoice;

use super::{TEXT, TEXT_DIM};

/// Draw the actual popup row. The picker is injectable for headless tests.
/// Returns whether the user interacted, so the popup timeout can be restarted.
pub(super) fn show(
    ui: &mut egui::Ui,
    choice: &mut DownloadFolderChoice,
    current_default: &Path,
    pick_folder: impl FnOnce(&Path) -> Option<PathBuf>,
) -> bool {
    choice.reconcile(current_default);
    let has_override = choice.selected().is_some();
    let show_default = choice.can_set_as_default(current_default);
    let (folder_text, full_path) = match choice.selected() {
        Some(path) => (
            path.file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_else(|| path.display().to_string()),
            path.display().to_string(),
        ),
        None => (
            "default folder".to_string(),
            current_default.display().to_string(),
        ),
    };

    // Reserve the actions' measured widths first. Long folder names truncate,
    // not the checkbox or its label, in the fixed-width 430-point popup.
    let body_font = egui::TextStyle::Body.resolve(ui.style());
    let button_font = egui::TextStyle::Button.resolve(ui.style());
    let (folder_width, reset_width, change_width, checkbox_text_width) = ui.fonts_mut(|fonts| {
        (
            fonts
                .layout_no_wrap(folder_text.clone(), body_font.clone(), TEXT)
                .size()
                .x,
            fonts
                .layout_no_wrap("Reset".into(), button_font.clone(), TEXT)
                .size()
                .x,
            fonts
                .layout_no_wrap("Change…".into(), button_font, TEXT)
                .size()
                .x,
            fonts
                .layout_no_wrap("Set as Default".into(), body_font, TEXT)
                .size()
                .x,
        )
    });
    let spacing = ui.spacing().item_spacing.x;
    let button_padding = 2.0 * ui.spacing().button_padding.x;
    let mut reserved = 56.0 + change_width + button_padding + 2.0 * spacing;
    if has_override {
        reserved += reset_width + button_padding + spacing;
    }
    if show_default {
        reserved +=
            checkbox_text_width + ui.spacing().icon_width + ui.spacing().icon_spacing + spacing;
    }
    let available_folder_width = (ui.available_width() - reserved - 4.0).max(0.0);
    let folder_width = folder_width.min(available_folder_width);
    let mut interacted = false;

    ui.horizontal(|ui| {
        ui.add_sized([56.0, 24.0], egui::Label::new("Save to:"));
        ui.add_sized(
            [folder_width, 24.0],
            egui::Label::new(egui::RichText::new(&folder_text).color(if has_override {
                TEXT
            } else {
                TEXT_DIM
            }))
            .truncate(),
        )
        .on_hover_text(full_path);
        if has_override
            && ui
                .small_button("Reset")
                .on_hover_text("Use the default download folder")
                .clicked()
        {
            choice.reset();
            interacted = true;
        }
        if ui
            .small_button("Change…")
            .on_hover_text("Save THIS download to a different folder")
            .clicked()
        {
            let start = choice.selected().unwrap_or(current_default);
            let picked = pick_folder(start);
            choice.choose(picked, current_default);
            // The checkbox's layout is calculated at the start of a frame.
            ui.ctx().request_repaint();
            interacted = true;
        }
        // A new selection is shown next frame, after its width has been reserved.
        if show_default && choice.can_set_as_default(current_default) {
            let mut requested = choice.set_as_default_requested();
            if ui
                .checkbox(&mut requested, "Set as Default")
                .on_hover_text("When you click Download, also use this folder for future downloads")
                .changed()
            {
                choice.request_set_as_default(requested, current_default);
                interacted = true;
            }
        }
    });
    interacted
}

#[cfg(test)]
#[path = "popup_folder_controls_tests.rs"]
mod tests;

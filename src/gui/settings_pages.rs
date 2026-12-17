//! Bounded Settings pages. No scroll containers or hidden off-page controls.
use super::super::settings_layout;
use super::*;

#[cfg(test)]
#[derive(Clone, Debug)]
struct SettingsChrome {
    header: egui::Rect,
    tabs: egui::Rect,
    section: egui::Rect,
    card: egui::Rect,
    inner: egui::Rect,
    footer: egui::Rect,
}
#[cfg(test)]
impl Default for SettingsChrome {
    fn default() -> Self {
        Self {
            header: egui::Rect::NOTHING,
            tabs: egui::Rect::NOTHING,
            section: egui::Rect::NOTHING,
            card: egui::Rect::NOTHING,
            inner: egui::Rect::NOTHING,
            footer: egui::Rect::NOTHING,
        }
    }
}

pub(super) const SECTIONS: [&[&str]; 4] = [
    &["Monitoring", "Tray & Startup", "Popup", "Notifications"],
    &[
        "Files",
        "Quality",
        "Metadata",
        "Subtitles",
        "Processing",
        "Limits",
        "Automation",
        "Advanced",
    ],
    &[
        "Ignored Domains",
        "Auto-Download Domains",
        "Allowed Domains",
        "Quality by Domain",
        "Channel Watcher",
        "Ignored Links",
        "Watch Schedule",
    ],
    &["yt-dlp", "ffmpeg", "Data", "Reset"],
];

// Presentation state only: never serialize a mode or modify hidden preferences.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum SettingsJump {
    #[default]
    None,
    ModeChange,
    ToolSetup,
    DownloadDefaults,
}

fn advanced_mode(ctx: &egui::Context) -> bool {
    ctx.data(|data| {
        data.get_temp::<bool>(egui::Id::new("yttraydl-settings-advanced"))
            .unwrap_or(false)
    })
}

fn set_advanced_mode(ctx: &egui::Context, advanced: bool) {
    ctx.data_mut(|data| data.insert_temp(egui::Id::new("yttraydl-settings-advanced"), advanced));
}

fn everyday_row(tab: usize, row: &str) -> bool {
    match tab {
        0 => matches!(
            row,
            "monitor" | "action" | "startup" | "notify-complete" | "notify-error"
        ),
        // The custom format box is emitted only after selecting Custom. Keep
        // that paired control reachable without another mode switch.
        1 => matches!(
            row,
            "folder" | "preset" | "format" | "container" | "subtitles"
        ),
        3 => matches!(
            row,
            "ytdlp-status"
                | "ytdlp-install"
                | "ytdlp-path"
                | "ytdlp-clear"
                | "ffmpeg-status"
                | "ffmpeg-install"
                | "ffmpeg-path"
                | "ffmpeg-clear"
        ),
        _ => false,
    }
}

pub(super) fn rows(tab: usize, section: usize, s: &Settings) -> Vec<&'static str> {
    match (tab, section) {
        (0, 0) => vec!["monitor", "action", "scope", "dedupe"],
        (0, 1) => {
            if cfg!(windows) {
                vec!["tray", "startup", "dock", "close", "queue"]
            } else {
                vec!["tray", "startup", "close", "queue"]
            }
        }
        (0, 2) => vec!["popup-position", "popup-timeout"],
        (0, _) => vec![
            "notify-complete",
            "notify-error",
            "notify-start",
            "open-folder",
            "sound",
        ],
        (1, 0) => vec!["folder", "template"],
        (1, 1) => {
            let mut r = vec!["preset"];
            if s.default_preset == Preset::Custom {
                r.push("format");
            }
            r.push("container");
            r.push("audio-quality");
            r
        }
        (1, 2) => vec!["thumbnail", "metadata"],
        (1, 3) => vec!["subtitles", "languages"],
        (1, 4) => vec!["playlists", "sponsorblock", "chapters", "archive"],
        (1, 5) => vec!["concurrency", "rate", "retries"],
        (1, 6) => vec!["disk", "hook"],
        (1, _) => {
            let mut result = vec!["extra", "cookies"];
            if ![
                "", "chrome", "edge", "firefox", "brave", "opera", "vivaldi", "chromium",
            ]
            .contains(&s.cookies_from_browser.trim().to_lowercase().as_str())
            {
                result.push("cookie-custom");
            }
            result
        }
        (2, 6) => vec!["watch-interval", "watch-now"],
        (2, _) => vec![],
        (3, 0) => {
            let mut result = vec!["ytdlp-status", "ytdlp-install", "ytdlp-path"];
            if !s.ytdlp_path.as_os_str().is_empty() {
                result.push("ytdlp-clear");
            }
            result.push("ytdlp-update");
            result
        }
        (3, 1) => {
            let mut result = vec!["ffmpeg-status", "ffmpeg-install", "ffmpeg-path"];
            if !s.ffmpeg_path.as_os_str().is_empty() {
                result.push("ffmpeg-clear");
            }
            result
        }
        (3, 2) => vec!["config", "history", "export", "import"],
        _ => vec!["reset-info", "reset"],
    }
}

pub(super) fn row_height(row: &str) -> f32 {
    match row {
        "monitor" | "tray" | "startup" | "dock" | "notify-complete" | "notify-error"
        | "notify-start" | "open-folder" | "sound" | "thumbnail" | "metadata" | "subtitles"
        | "playlists" | "sponsorblock" | "chapters" | "archive" | "ytdlp-install"
        | "ffmpeg-install" | "config" | "history" | "export" | "import" => 32.0,
        "reset" | "reset-info" | "ytdlp-clear" | "ffmpeg-clear" => 32.0,
        "ytdlp-path" | "ffmpeg-path" => 56.0,
        "cookies" => 76.0,
        "action" => 84.0,
        "scope" | "container" => 112.0,
        _ => 56.0,
    }
}

fn button_width(ui: &egui::Ui, label: &str) -> f32 {
    ui.painter()
        .layout_no_wrap(
            label.to_owned(),
            egui::TextStyle::Button.resolve(ui.style()),
            TEXT,
        )
        .size()
        .x
        + 2.0 * ui.spacing().button_padding.x
        + 4.0
}
fn remaining_after_button(ui: &egui::Ui, label: &str) -> f32 {
    (ui.available_width() - button_width(ui, label) - 2.0 * ui.spacing().item_spacing.x).max(1.0)
}

fn navigation_button(ui: &mut egui::Ui, enabled: bool, label: &str, name: &str) -> egui::Response {
    // Thin text button (0.16.0): no filled box; the label and
    // the hover underline from the theme carry the affordance.
    let response = ui
        .push_id(name, |ui| {
            ui.add_enabled(
                enabled,
                egui::Button::new(egui::RichText::new(label).color(TEXT_DIM)).frame(false),
            )
        })
        .inner;
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, name));
    response.on_hover_text(name)
}

fn note(ui: &mut egui::Ui, text: &str) {
    ui.add(egui::Label::new(text).truncate())
        .on_hover_text(text);
}
fn field(ui: &mut egui::Ui, label: &str, value: &mut String, tip: &str) -> bool {
    ui.label(label);
    ui.add(egui::TextEdit::singleline(value).desired_width(ui.available_width()))
        .on_hover_text(tip)
        .changed()
}
fn choices_fit(ui: &egui::Ui, labels: &[&str]) -> bool {
    choices_fit_width(ui, labels, ui.available_width())
}
fn choices_fit_width(ui: &egui::Ui, labels: &[&str], available_width: f32) -> bool {
    let width: f32 = labels.iter().map(|text| button_width(ui, text)).sum();
    width + ui.spacing().item_spacing.x * labels.len().saturating_sub(1) as f32 <= available_width
}

/// A bounded option menu. Its pages change presentation only, never the value.
fn paged_choice<T: Copy + PartialEq>(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut T,
    options: &[(T, &str)],
) -> bool {
    let selected = options
        .iter()
        .position(|(option, _)| option == value)
        .unwrap_or(0);
    let text = options.get(selected).map_or("Select…", |(_, text)| *text);
    let response = ui
        .add_sized(
            [ui.available_width(), ui.spacing().interact_size.y],
            egui::Button::new(text).truncate(),
        )
        .on_hover_text(format!("Choose {label}"));
    let center = egui::pos2(response.rect.right() - 12.0, response.rect.center().y);
    ui.painter().line_segment(
        [
            center + egui::vec2(-3.0, -2.0),
            center + egui::vec2(0.0, 1.0),
        ],
        egui::Stroke::new(1.5_f32, TEXT_DIM),
    );
    ui.painter().line_segment(
        [
            center + egui::vec2(0.0, 1.0),
            center + egui::vec2(3.0, -2.0),
        ],
        egui::Stroke::new(1.5_f32, TEXT_DIM),
    );
    let screen = ui.ctx().content_rect();
    let room = (response.rect.top() - screen.top())
        .max(screen.bottom() - response.rect.bottom())
        .max(1.0);
    let frame = egui::Frame::popup(ui.style());
    let line = ui
        .text_style_height(&egui::TextStyle::Button)
        .max(ui.text_style_height(&egui::TextStyle::Body))
        .max(ui.spacing().interact_size.y)
        .max(ui.spacing().icon_width)
        + 2.0 * ui.spacing().button_padding.y;
    let capacity = (((room - frame.total_margin().sum().y - line - 24.0) / (line + 5.0))
        .floor()
        .max(1.0) as usize)
        .min(options.len().max(1));
    let popup_width = response.rect.width().min(screen.width() - 16.0);
    let inner_width = (popup_width - frame.total_margin().sum().x).max(1.0);
    let option_height = capacity as f32 * (line + 5.0) - 5.0;
    let key = response.id.with("option-page");
    let mut page = if response.clicked() {
        selected / capacity
    } else {
        ui.ctx()
            .data(|data| data.get_temp::<usize>(key))
            .unwrap_or(selected / capacity)
    };
    let range = settings_layout::collection_range(&mut page, options.len(), capacity);
    let page_count = options.len().max(1).div_ceil(capacity);
    let mut changed = false;
    let popup = egui::Popup::menu(&response)
        .width(popup_width)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            ui.spacing_mut().item_spacing.y = 5.0;
            ui.set_width(inner_width);
            ui.set_min_height(option_height + if page_count > 1 { line + 16.0 } else { 0.0 });
            #[cfg(test)]
            let mut option_bounds = Vec::new();
            #[cfg(test)]
            let mut option_ids = Vec::new();
            ui.allocate_ui_with_layout(
                egui::vec2(inner_width, option_height),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ui.set_min_size(egui::vec2(inner_width, option_height));
                    for index in range.clone() {
                        let (option, text) = options[index];
                        let selected = *value == option;
                        let option_response = ui
                            .push_id(("option", index), |ui| {
                                ui.add_sized(
                                    [inner_width, line],
                                    egui::RadioButton::new(selected, text),
                                )
                            })
                            .inner;
                        #[cfg(test)]
                        option_bounds.push((index, option_response.rect));
                        #[cfg(test)]
                        option_ids.push((index, option_response.id));
                        if option_response.clicked() {
                            if !selected {
                                *value = option;
                                changed = true;
                            }
                            ui.close();
                        }
                    }
                },
            );
            if page_count > 1 {
                ui.separator();
                ui.horizontal(|ui| {
                    if navigation_button(ui, page > 0, "Previous", "Previous Choices").clicked() {
                        page -= 1;
                    }
                    ui.label(format!("{} / {page_count}", page + 1));
                    if navigation_button(ui, page + 1 < page_count, "Next", "Next Choices")
                        .clicked()
                    {
                        page += 1;
                    }
                });
            }
            #[cfg(test)]
            ui.ctx().data_mut(|data| {
                data.insert_temp(egui::Id::new("settings-choice-options"), option_bounds);
                data.insert_temp(egui::Id::new("settings-choice-option-ids"), option_ids)
            });
        });
    ui.ctx().data_mut(|data| data.insert_temp(key, page));
    #[cfg(test)]
    if let Some(popup) = popup {
        ui.ctx().data_mut(|data| {
            data.insert_temp(egui::Id::new("settings-choice-popup"), popup.response.rect)
        });
    }
    #[cfg(not(test))]
    let _ = popup;
    changed
}

fn choice<T: Copy + PartialEq>(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut T,
    options: &[(T, &str)],
) -> bool {
    if !label.is_empty() {
        ui.label(label);
    }
    if options.len() > 3 {
        return paged_choice(ui, label, value, options);
    }
    let mut changed = false;
    if choices_fit(
        ui,
        &options.iter().map(|(_, text)| *text).collect::<Vec<_>>(),
    ) {
        ui.horizontal_wrapped(|ui| {
            for &(option, text) in options {
                let selected = *value == option;
                let response = ui.add(
                    egui::Button::new(egui::RichText::new(text).color(if selected {
                        TEXT
                    } else {
                        TEXT_DIM
                    }))
                    .selected(selected),
                );
                response.widget_info(|| {
                    egui::WidgetInfo::selected(
                        egui::WidgetType::RadioButton,
                        ui.is_enabled(),
                        selected,
                        text,
                    )
                });
                if response.clicked() && !selected {
                    *value = option;
                    changed = true;
                }
            }
        });
    } else {
        for &(option, text) in options {
            changed |= ui.radio_value(value, option, text).changed();
        }
    }
    changed
}

fn effective_row_height(ui: &egui::Ui, row: &str, width: f32) -> f32 {
    let labels = match row {
        "action" => Some(&["Ask Me (Popup)", "Auto-Download"][..]),
        "container" => Some(&["MP4", "MKV", "Original (No Remux)"][..]),
        "scope" => Some(
            &[
                "Known Video/Audio Sites + Allow List",
                "Any Web Link",
                "Only My Allow List",
            ][..],
        ),
        _ => None,
    };
    if labels.is_some_and(|labels| choices_fit_width(ui, labels, width)) {
        56.0
    } else {
        row_height(row)
    }
}

fn number<N>(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut N,
    range: std::ops::RangeInclusive<N>,
    suffix: &str,
    tip: &str,
) -> bool
where
    N: egui::emath::Numeric,
{
    ui.label(label);
    ui.add(egui::Slider::new(value, range).suffix(suffix))
        .on_hover_text(tip)
        .changed()
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render_row(
    ui: &mut egui::Ui,
    row: &str,
    s: &mut Settings,
    out: &mut SettingsOutcome,
    autostart: bool,
    bin: &Option<(String, String, String)>,
    tools: &ToolsUi,
    fetching: bool,
    reset: &mut bool,
) {
    let mut changed = false;
    macro_rules! check {
        ($name:ident,$label:expr,$tip:expr) => {
            changed = ui
                .checkbox(&mut s.$name, $label)
                .on_hover_text($tip)
                .changed()
        };
    }
    match row {
        "monitor" => check!(
            monitoring_enabled,
            "Monitor Clipboard",
            "When off, copied links are ignored; manual downloads remain available."
        ),
        "action" => {
            changed = choice(
                ui,
                "Default Action",
                &mut s.default_action,
                &[
                    (DefaultAction::Prompt, "Ask Me (Popup)"),
                    (DefaultAction::AutoDownload, "Auto-Download"),
                ],
            )
        }
        "scope" => {
            changed = choice(
                ui,
                "Supported Links",
                &mut s.detection_scope,
                &[
                    (
                        DetectionScope::KnownSitesOnly,
                        "Known Video/Audio Sites + Allow List",
                    ),
                    (DetectionScope::AllUrls, "Any Web Link"),
                    (DetectionScope::AllowListOnly, "Only My Allow List"),
                ],
            )
        }
        "dedupe" => {
            changed = number(
                ui,
                "Ignore Re-Copies For",
                &mut s.dedupe_window_secs,
                0..=3600,
                " s",
                "0 = always react",
            )
        }
        "tray" => {
            let mut visible = s.tray_icon_visible;
            if ui
                .checkbox(&mut visible, "Show Tray Icon")
                .on_hover_text("Ctrl+Alt+G or launch again to recover the panel")
                .changed()
            {
                if visible {
                    s.tray_icon_visible = true;
                    changed = true;
                } else {
                    out.confirm_hide_icon = true;
                }
            }
        }
        "startup" => {
            let mut enabled = autostart;
            if ui.checkbox(&mut enabled, "Start With Windows").changed() {
                out.set_autostart = Some(enabled);
            }
        }
        "dock" => {
            changed = ui
                .checkbox(&mut s.dock_main_panel, "Dock Downloads by the tray")
                .on_hover_text("At the bottom-right. The X hides the panel without quitting.")
                .changed();
        }
        "close" => {
            changed = choice(
                ui,
                if cfg!(windows) {
                    "Close Action When Undocked"
                } else {
                    "When I Close the Main Window"
                },
                &mut s.close_action,
                &CloseAction::ALL.map(|v| (v, v.label())),
            );
        }
        "queue" => {
            changed = choice(
                ui,
                "When the Queue Finishes",
                &mut s.queue_empty_action,
                &QueueEmptyAction::ALL.map(|v| (v, v.label())),
            )
        }
        "popup-position" => {
            changed = choice(
                ui,
                "Popup Position",
                &mut s.popup_position,
                &[
                    (PopupPosition::BottomRight, "Bottom-right"),
                    (PopupPosition::TopRight, "Top-right"),
                    (PopupPosition::TopLeft, "Top-left"),
                    (PopupPosition::BottomLeft, "Bottom-left"),
                    (PopupPosition::Center, "Center of screen"),
                    (PopupPosition::NearCursor, "Near the mouse cursor"),
                ],
            )
        }
        "popup-timeout" => {
            changed = number(
                ui,
                "Popup Auto-Close",
                &mut s.popup_timeout_secs,
                0..=300,
                " s",
                "0 = wait until you decide. Hovering restarts the timer.",
            )
        }
        "notify-complete" => check!(
            notify_on_complete,
            "Completion Toast",
            "Brief toast naming the finished file"
        ),
        "notify-error" => check!(notify_on_error, "Failure Toast", "Show the download error"),
        "notify-start" => check!(
            notify_on_auto_start,
            "Auto-Download Toast",
            "Confirm a copied link started downloading"
        ),
        "open-folder" => check!(
            open_folder_on_finish,
            "Open Finished Folder",
            "Opens Explorer for each finished download"
        ),
        "sound" => check!(
            sound_on_finish,
            "Completion Sound",
            "Standard Windows notification sound"
        ),
        "folder" => {
            ui.label("Download Folder");
            ui.horizontal(|ui| {
                let mut text = s.download_folder.display().to_string();
                let width = remaining_after_button(ui, "Browse…");
                if ui
                    .add(egui::TextEdit::singleline(&mut text).desired_width(width))
                    .changed()
                {
                    s.download_folder = text.into();
                    changed = true;
                }
                if ui.button("Browse…").clicked() {
                    if let Some(path) = pick_folder(&s.download_folder) {
                        s.download_folder = path;
                        changed = true;
                    }
                }
            });
            if let Some(exe_dir) = std::env::current_exe()
                .ok()
                .and_then(|exe| exe.parent().map(|p| p.to_path_buf()))
            {
                if yttraydl::settings::is_path_inside(&s.download_folder, &exe_dir) {
                    ui.label(
                        egui::RichText::new(
                            "Warning: this folder is inside the app folder. The uninstaller removes the app folder and everything in it. Pick a folder outside the app folder.",
                        )
                        .color(ACCENT),
                    );
                }
            }
        }
        "template" => {
            changed = field(
                ui,
                "File Name Template",
                &mut s.filename_template,
                "yt-dlp output template: %(title)s [%(id)s].%(ext)s",
            )
        }
        "preset" => {
            changed = choice(
                ui,
                "Default Quality",
                &mut s.default_preset,
                &Preset::ALL.map(|v| (v, v.label())),
            )
        }
        "format" => {
            changed = field(
                ui,
                "Custom Format (-f)",
                &mut s.custom_format,
                "A yt-dlp format selector",
            )
        }
        "container" => {
            changed = choice(
                ui,
                "Container",
                &mut s.container,
                &[
                    (Container::Mp4, "MP4"),
                    (Container::Mkv, "MKV"),
                    (Container::Original, "Original (No Remux)"),
                ],
            )
        }
        "audio-quality" => {
            changed = choice(
                ui,
                "Audio quality (MP3, M4A, Opus)",
                &mut s.audio_quality,
                &AudioQuality::ALL.map(|v| (v, v.label())),
            );
        }
        "thumbnail" => check!(
            embed_thumbnail,
            "Embed Thumbnail",
            "Container must support cover art"
        ),
        "metadata" => check!(
            embed_metadata,
            "Embed Metadata",
            "Writes supported metadata into the file"
        ),
        "subtitles" => check!(
            write_subtitles,
            "Download Subtitles",
            "Includes automatic subtitles when needed"
        ),
        "languages" => {
            changed = field(
                ui,
                "Subtitle Languages",
                &mut s.subtitle_languages,
                "yt-dlp --sub-langs pattern, e.g. en.*. Also used by Subtitles only preset.",
            )
        }
        "playlists" => check!(
            allow_playlists,
            "Whole Playlists",
            "Otherwise download only the linked/first item; popup can override"
        ),
        "sponsorblock" => check!(
            sponsorblock_remove,
            "Remove Sponsors",
            "SponsorBlock; needs ffmpeg"
        ),
        "chapters" => check!(split_chapters, "Separate Chapter Files", "Needs ffmpeg"),
        "archive" => check!(
            skip_already_downloaded,
            "Skip Downloaded Videos",
            "Use the app-owned yt-dlp download archive"
        ),
        "concurrency" => {
            changed = number(
                ui,
                "Simultaneous Downloads",
                &mut s.max_concurrent_downloads,
                1..=4,
                "",
                "2 is a good default",
            )
        }
        "rate" => {
            changed = number(
                ui,
                "Speed Limit",
                &mut s.rate_limit_kbps,
                0..=102400,
                " KB/s",
                "0 = no limit",
            )
        }
        "retries" => {
            changed = number(
                ui,
                "Auto-Retry Failures",
                &mut s.auto_retry_attempts,
                0..=5,
                " ×",
                "Manual cancellation is never retried",
            )
        }
        "disk" => {
            changed = number(
                ui,
                "Pause New Downloads Below",
                &mut s.low_disk_threshold_mb,
                0..=10240,
                " MB free",
                "0 = guard off. Running downloads finish.",
            )
        }
        "hook" => {
            changed = field(
                ui,
                "After Each Download, Run",
                &mut s.post_download_command,
                "Executable + arguments; no shell syntax. Placeholders: {file} {dir} {url} {title}",
            )
        }
        "extra" => {
            changed = field(
                ui,
                "Extra yt-dlp Arguments",
                &mut s.extra_args,
                "Passed after app arguments. Example: --limit-rate 10M --retries 5",
            )
        }
        "cookies" => {
            const OPTIONS: [(&str, &str); 8] = [
                ("", "Off"),
                ("chrome", "Chrome"),
                ("edge", "Edge"),
                ("firefox", "Firefox"),
                ("brave", "Brave"),
                ("opera", "Opera"),
                ("vivaldi", "Vivaldi"),
                ("chromium", "Chromium"),
            ];
            let current = s.cookies_from_browser.trim().to_lowercase();
            let mut index = OPTIONS
                .iter()
                .position(|(value, _)| *value == current)
                .unwrap_or(8);
            let choices = [
                (0, "Off"),
                (1, "Chrome"),
                (2, "Edge"),
                (3, "Firefox"),
                (4, "Brave"),
                (5, "Opera"),
                (6, "Vivaldi"),
                (7, "Chromium"),
                (8, "Custom"),
            ];
            if choice(ui, "Cookies From Browser", &mut index, &choices) {
                s.cookies_from_browser = if index < 8 {
                    OPTIONS[index].0.into()
                } else {
                    "custom".into()
                };
                changed = true;
            }
        }
        "cookie-custom" => {
            changed = field(
                ui,
                "Custom Browser Cookies",
                &mut s.cookies_from_browser,
                "Custom yt-dlp --cookies-from-browser value",
            )
        }
        "ytdlp-status" => {
            if let Some((path, source, version)) = bin {
                note(ui, &format!("Version {version} — {source}"));
                tool_path_row(ui, path, "Copy active yt-dlp path");
            } else {
                note(ui, "yt-dlp is required to download media.");
                note(
                    ui,
                    "Install uses the internet; Choose selects an existing copy.",
                );
            }
        }
        "ytdlp-install" => {
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(
                        !fetching,
                        egui::Button::new(if fetching {
                            "Busy…"
                        } else if bin.is_some() {
                            "Update"
                        } else {
                            "Install"
                        }),
                    )
                    .clicked()
                {
                    out.install_ytdlp = true;
                }
                if ui.button("Choose…").clicked() {
                    out.pick_ytdlp = true;
                }
                if ui.button("Web").clicked() {
                    let _ = platform::open_url("https://github.com/yt-dlp/yt-dlp/releases");
                }
            });
        }
        "ytdlp-path" => {
            note(ui, "Custom yt-dlp path (use Choose… to change)");
            let full = s.ytdlp_path.display().to_string();
            tool_path_row(ui, &full, "Copy custom yt-dlp path");
        }
        "ytdlp-clear" => {
            if !s.ytdlp_path.as_os_str().is_empty() {
                let clear = ui.small_button("Clear Custom Path");
                clear.widget_info(|| {
                    egui::WidgetInfo::labeled(
                        egui::WidgetType::Button,
                        ui.is_enabled(),
                        "Clear custom yt-dlp path",
                    )
                });
                if clear.clicked() {
                    s.ytdlp_path.clear();
                    changed = true;
                    out.relocalize = true;
                }
            }
        }
        "ytdlp-update" => {
            if ui
                .add_enabled(
                    !tools.update_checking,
                    egui::Button::new(if tools.update_checking {
                        "Checking…"
                    } else {
                        "Check for Updates"
                    }),
                )
                .clicked()
            {
                out.check_ytdlp_update = true;
            }
            if let Some(result) = &tools.latest {
                let text = match result {
                    Ok(tag) if tools.current_version.as_deref() == Some(tag) => {
                        "You're on the latest version.".into()
                    }
                    Ok(tag) => format!("Latest release: {tag}"),
                    Err(e) => format!("Update check failed: {e}"),
                };
                note(ui, &text);
            }
        }
        "ffmpeg-status" => {
            if tools.ffmpeg_ok {
                note(ui, "ffmpeg found — used for merging and conversion.");
            } else if !s.ffmpeg_path.as_os_str().is_empty() {
                note(
                    ui,
                    "The custom ffmpeg path is missing and overrides managed tools.",
                );
                note(ui, "Choose a valid copy or clear the custom path below.");
            } else {
                note(ui, "ffmpeg is needed for merging and conversion.");
                note(
                    ui,
                    "Install uses the internet; Choose selects an existing copy.",
                );
            }
        }
        "ffmpeg-install" => {
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(
                        !tools.ffmpeg_fetching,
                        egui::Button::new(if tools.ffmpeg_fetching {
                            "Downloading…"
                        } else if tools.ffmpeg_managed {
                            "Update"
                        } else {
                            "Install"
                        }),
                    )
                    .clicked()
                {
                    out.install_ffmpeg = true;
                }
                if ui.button("Choose…").clicked() {
                    out.pick_ffmpeg = true;
                }
            });
        }
        "ffmpeg-path" => {
            note(ui, "Custom ffmpeg path (use Choose… to change)");
            let full = s.ffmpeg_path.display().to_string();
            tool_path_row(ui, &full, "Copy custom ffmpeg path");
        }
        "ffmpeg-clear" => {
            if !s.ffmpeg_path.as_os_str().is_empty() {
                let clear = ui.small_button("Clear Custom Path");
                clear.widget_info(|| {
                    egui::WidgetInfo::labeled(
                        egui::WidgetType::Button,
                        ui.is_enabled(),
                        "Clear custom ffmpeg path",
                    )
                });
                if clear.clicked() {
                    s.ffmpeg_path.clear();
                    changed = true;
                    out.relocalize = true;
                }
            }
        }
        "watch-interval" => {
            changed = number(
                ui,
                "Check Watched Channels Every",
                &mut s.watch_interval_mins,
                0..=720,
                " min",
                "0 = watcher off; first check takes stock without downloading old uploads",
            )
        }
        "watch-now" => {
            if ui.button("Check Watched Channels Now").clicked() {
                out.check_watch_now = true;
            }
        }
        "config" => {
            if ui
                .button("Open Config Folder")
                .on_hover_text("Settings, history and archive live here; no telemetry")
                .clicked()
            {
                out.open_config_dir = true;
            }
        }
        "history" => {
            if ui
                .button("Clear Download History")
                .on_hover_text("Downloaded files and the download archive remain")
                .clicked()
            {
                out.clear_history = true;
            }
        }
        "export" => {
            if ui.button("Export Settings…").clicked() {
                out.export_settings = true;
            }
        }
        "import" => {
            if ui.button("Import Settings…").clicked() {
                out.import_settings = true;
            }
        }
        "reset-info" => note(
            ui,
            if *reset {
                "Reset every setting? Downloaded files remain."
            } else {
                "Reset rules, paths and preferences to defaults."
            },
        ),
        "reset" => {
            if *reset {
                ui.horizontal(|ui| {
                    if ui.button("Reset Now").clicked() {
                        out.reset_all = true;
                        *reset = false;
                    }
                    if ui.button("Cancel").clicked() {
                        *reset = false;
                    }
                });
            } else if ui.button("Reset All Settings…").clicked() {
                *reset = true;
            }
        }
        _ => unreachable!("unknown settings row"),
    }
    out.changed |= changed;
}

pub(super) fn collection_capacity(ui: &egui::Ui, section: usize) -> usize {
    let scale = (ui.text_style_height(&egui::TextStyle::Body) / 14.0).max(1.0);
    let editor_height = if (section == 3 || section == 4) && ui.available_height() >= 180.0 * scale
    {
        92.0
    } else {
        40.0
    };
    ((ui.available_height() - (editor_height + 34.0) * scale) / (30.0 * scale))
        .floor()
        .max(1.0) as usize
}

#[allow(clippy::too_many_arguments)]
pub(super) fn collection(
    ui: &mut egui::Ui,
    section: usize,
    page: &mut usize,
    s: &mut Settings,
    out: &mut SettingsOutcome,
    inputs: &mut [&mut String; 6],
    preset: &mut Preset,
    watch_preset: &mut Preset,
) {
    let count = match section {
        0 => s.ignored_domains.len(),
        1 => s.auto_domains.len(),
        2 => s.allowed_domains.len(),
        3 => s.domain_presets.len(),
        4 => s.subscriptions.len(),
        _ => s.ignored_urls.len(),
    };
    let capacity = collection_capacity(ui, section);
    let range = settings_layout::collection_range(page, count, capacity);
    let scale = (ui.text_style_height(&egui::TextStyle::Body) / 14.0).max(1.0);
    let constrained = (section == 3 || section == 4) && ui.available_height() < 180.0 * scale;
    let edit_key = ui.id().with("collection-editor-mode");
    let editing = constrained
        && ui
            .ctx()
            .data(|data| data.get_temp::<bool>(edit_key))
            .unwrap_or(false);
    if !editing {
        let mut remove = None;
        for index in range.clone() {
            let (key, display) = match section {
                0 => {
                    let v = &s.ignored_domains[index];
                    (v.clone(), v.clone())
                }
                1 => {
                    let v = &s.auto_domains[index];
                    (v.clone(), v.clone())
                }
                2 => {
                    let v = &s.allowed_domains[index];
                    (v.clone(), v.clone())
                }
                3 => {
                    let v = &s.domain_presets[index];
                    (
                        v.domain.clone(),
                        format!("{} → {}", v.domain, v.preset.label()),
                    )
                }
                4 => {
                    let v = &s.subscriptions[index];
                    (v.url.clone(), format!("{} → {}", v.url, v.preset.label()))
                }
                _ => {
                    let v = &s.ignored_urls[index];
                    (v.clone(), v.clone())
                }
            };
            ui.push_id(("collection-item", section, &key), |ui| {
                ui.horizontal(|ui| {
                    ui.add_sized(
                        [remaining_after_button(ui, "Remove"), 24.0],
                        egui::Label::new(&display).truncate(),
                    )
                    .on_hover_text(&display);
                    if ui.small_button("Remove").clicked() {
                        remove = Some(key.clone());
                    }
                });
            });
        }
        if count == 0 {
            ui.label("No entries yet.");
        }
        ui.horizontal(|ui| {
            if navigation_button(ui, *page > 0, "◀", "Previous Entries").clicked() {
                *page -= 1;
            }
            ui.label(format!(
                "{}–{} of {count}",
                if count == 0 { 0 } else { range.start + 1 },
                range.end
            ));
            if navigation_button(ui, range.end < count, "▶", "Next Entries").clicked() {
                *page += 1;
            }
        });
        if let Some(key) = remove {
            match section {
                0 => s.ignored_domains.retain(|v| v != &key),
                1 => s.auto_domains.retain(|v| v != &key),
                2 => s.allowed_domains.retain(|v| v != &key),
                3 => s.domain_presets.retain(|v| v.domain != key),
                4 => s.subscriptions.retain(|v| v.url != key),
                _ => s.ignored_urls.retain(|v| v != &key),
            }
            out.changed = true;
            let remaining = match section {
                0 => s.ignored_domains.len(),
                1 => s.auto_domains.len(),
                2 => s.allowed_domains.len(),
                3 => s.domain_presets.len(),
                4 => s.subscriptions.len(),
                _ => s.ignored_urls.len(),
            };
            settings_layout::collection_range(page, remaining, capacity);
        }
        if constrained {
            if ui.button("Add Entry…").clicked() {
                ui.ctx().data_mut(|data| data.insert_temp(edit_key, true));
            }
            return;
        }
    }
    if section == 3 {
        choice(
            ui,
            if constrained { "" } else { "Pinned Quality" },
            preset,
            &Preset::ALL.map(|v| (v, v.label())),
        );
    }
    if section == 4 {
        choice(
            ui,
            if constrained {
                ""
            } else {
                "Watched Channel Quality"
            },
            watch_preset,
            &Preset::ALL.map(|v| (v, v.label())),
        );
    }
    let mut submitted = false;
    let input = &mut inputs[section];
    ui.horizontal(|ui| {
        let response = ui.add(
            egui::TextEdit::singleline(*input)
                .id(egui::Id::new(("yttraydl-settings-rule-input", section)))
                .hint_text(if section >= 4 {
                    "https://…"
                } else {
                    "example.com"
                })
                .desired_width(remaining_after_button(
                    ui,
                    if section == 4 { "Watch" } else { "Add" },
                )),
        );
        let add = ui
            .button(if section == 4 { "Watch" } else { "Add" })
            .clicked()
            || (response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)));
        if add && !input.trim().is_empty() {
            let key = if section < 4 {
                yttraydl::settings::normalize_domain(input)
            } else {
                input.trim().to_string()
            };
            if !key.is_empty() {
                let index = match section {
                    0..=2 => {
                        let list = match section {
                            0 => &mut s.ignored_domains,
                            1 => &mut s.auto_domains,
                            _ => &mut s.allowed_domains,
                        };
                        if !list.contains(&key) {
                            list.push(key.clone());
                            list.sort();
                            out.changed = true;
                        }
                        list.iter().position(|v| v == &key).unwrap()
                    }
                    3 => {
                        s.domain_presets.retain(|v| v.domain != key);
                        s.domain_presets.push(yttraydl::settings::DomainPreset {
                            domain: key.clone(),
                            preset: *preset,
                        });
                        s.domain_presets.sort_by(|a, b| a.domain.cmp(&b.domain));
                        out.changed = true;
                        s.domain_presets
                            .iter()
                            .position(|v| v.domain == key)
                            .unwrap()
                    }
                    4 => {
                        if !s.subscriptions.iter().any(|v| v.url == key) {
                            s.subscriptions.push(yttraydl::settings::Subscription {
                                url: key.clone(),
                                preset: *watch_preset,
                            });
                            out.changed = true;
                        }
                        s.subscriptions.iter().position(|v| v.url == key).unwrap()
                    }
                    _ => {
                        if !s.ignored_urls.contains(&key) {
                            s.ignored_urls.push(key.clone());
                            out.changed = true;
                        }
                        s.ignored_urls.iter().position(|v| v == &key).unwrap()
                    }
                };
                *page = index / capacity;
            }
            submitted = true;
            input.clear();
        }
    });
    if constrained && (submitted || ui.button("Back to Entries").clicked()) {
        ui.ctx().data_mut(|data| data.insert_temp(edit_key, false));
    }
}

pub(super) fn flat_rows(tab: usize, s: &Settings) -> Vec<(usize, &'static str)> {
    SECTIONS[tab]
        .iter()
        .enumerate()
        .flat_map(|(section, _)| {
            rows(tab, section, s)
                .into_iter()
                .map(move |row| (section, row))
        })
        .collect()
}

fn visible_flat_rows(tab: usize, s: &Settings, advanced: bool) -> Vec<(usize, &'static str)> {
    flat_rows(tab, s)
        .into_iter()
        .filter(|(_, row)| advanced || everyday_row(tab, row))
        .collect()
}

fn visible_sections(tab: usize, s: &Settings, advanced: bool) -> Vec<usize> {
    (0..SECTIONS[tab].len())
        .filter(|&section| {
            advanced
                || rows(tab, section, s)
                    .iter()
                    .any(|row| everyday_row(tab, row))
        })
        .collect()
}

/// The first-run shortcut changes navigation only. It works in either view and
/// never starts a download or overwrites a draft or persisted setting.
pub(super) fn select_tool(
    ctx: &egui::Context,
    tab: &mut usize,
    sections: &mut [usize; 4],
    anchors: &mut [usize; 4],
    s: &Settings,
    family: ToolFamily,
) {
    let section = match family {
        ToolFamily::YtDlp => 0,
        ToolFamily::FFmpeg => 1,
    };
    *tab = 3;
    sections[3] = section;
    anchors[3] = visible_flat_rows(3, s, advanced_mode(ctx))
        .iter()
        .position(|(index, _)| *index == section)
        .unwrap_or(0);
    // The Settings viewport will move focus away from any previously focused
    // row, so it cannot pull this explicit navigation back to the old page.
    ctx.data_mut(|data| {
        data.insert_temp(
            egui::Id::new("yttraydl-settings-jump"),
            SettingsJump::ToolSetup,
        )
    });
}

pub(super) fn select_download_defaults(
    ctx: &egui::Context,
    tab: &mut usize,
    sections: &mut [usize; 4],
    anchors: &mut [usize; 4],
    s: &Settings,
) {
    *tab = 1;
    sections[1] = 0;
    anchors[1] = visible_flat_rows(1, s, advanced_mode(ctx))
        .iter()
        .position(|(_, key)| *key == "folder")
        .unwrap_or(0);
    ctx.data_mut(|data| {
        data.insert_temp(
            egui::Id::new("yttraydl-settings-jump"),
            SettingsJump::DownloadDefaults,
        )
    });
}

fn compact_progress(ui: &mut egui::Ui, operation: &mut ToolOperation, compact: bool) {
    ui.push_id(
        ("settings-operation", operation.progress.operation_id),
        |ui| {
            let p = &operation.progress;
            let name = match p.family {
                yttraydl::tools::ToolFamily::YtDlp => "yt-dlp",
                yttraydl::tools::ToolFamily::FFmpeg => "ffmpeg",
            };
            let details = (p.stage == yttraydl::tools::ToolStage::Download).then(|| {
                let pct = p
                    .total_bytes
                    .filter(|total| *total > 0)
                    .map(|total| format!("{:.0}%", 100.0 * p.bytes_done as f64 / total as f64))
                    .unwrap_or_else(|| "?%".into());
                format!(
                    "{pct} {}{} {} {}",
                    ytdlp::format_bytes(p.bytes_done).replace(' ', ""),
                    p.total_bytes
                        .map(|v| format!("/{}", ytdlp::format_bytes(v).replace(' ', "")))
                        .unwrap_or_else(|| "/?".into()),
                    p.bytes_per_second
                        .map(|v| format!(
                            "{}/s",
                            ytdlp::format_bytes(v.max(0.0) as u64).replace(' ', "")
                        ))
                        .unwrap_or_else(|| "?/s".into()),
                    p.eta_seconds
                        .map(|v| format!("~{v}s"))
                        .unwrap_or_else(|| "ETA ?".into())
                )
            });
            ui.horizontal(|ui| {
                let mut text = format!(
                    "{name}: {}",
                    if operation.cancelling {
                        "Cancelling…"
                    } else {
                        p.stage.label()
                    }
                );
                if compact {
                    if let Some(details) = &details {
                        text.push_str(" · ");
                        text.push_str(details);
                    }
                }
                ui.add_sized(
                    [
                        remaining_after_button(ui, "Cancel"),
                        ui.spacing().interact_size.y,
                    ],
                    egui::Label::new(&text).truncate(),
                )
                .on_hover_text(&text);
                if ui
                    .add_enabled(!operation.cancelling, egui::Button::new("Cancel"))
                    .clicked()
                {
                    operation.cancel.cancel();
                    operation.cancelling = true;
                }
            });
            if !compact {
                if let Some(details) = details {
                    ui.label(details);
                }
            }
        },
    );
}

/// Actual Settings scaffold, shared by the native viewport and headless bounds tests.
// Short labels keep all seven rule categories visible in two columns.
// Full category names remain available as tooltips and accessible labels.
fn rules_navigation(ui: &mut egui::Ui, section: &mut usize) {
    const SHORT: [&str; 7] = [
        "Ignored Domains",
        "Auto-Download",
        "Allowed Domains",
        "Domain Quality",
        "Channel Watcher",
        "Ignored Links",
        "Watch Schedule",
    ];
    let width = ((ui.available_width() - ui.spacing().item_spacing.x) / 2.0).max(1.0);
    for pair in (0..SHORT.len()).step_by(2) {
        ui.horizontal(|ui| {
            for index in pair..(pair + 2).min(SHORT.len()) {
                ui.scope(|ui| {
                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);
                    let response = ui.add_sized(
                        [width, ui.spacing().interact_size.y],
                        egui::RadioButton::new(*section == index, SHORT[index]),
                    );
                    response.widget_info(|| {
                        egui::WidgetInfo::selected(
                            egui::WidgetType::RadioButton,
                            ui.is_enabled(),
                            *section == index,
                            SECTIONS[2][index],
                        )
                    });
                    if response.on_hover_text(SECTIONS[2][index]).clicked() {
                        *section = index;
                    }
                });
            }
        });
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render(
    ui: &mut egui::Ui,
    tab: &mut usize,
    sections: &mut [usize; 4],
    anchors: &mut [usize; 4],
    collection_pages: &mut [usize; 6],
    s: &mut Settings,
    out: &mut SettingsOutcome,
    autostart: bool,
    bin: &Option<(String, String, String)>,
    tools: &ToolsUi,
    fetching: bool,
    reset: &mut bool,
    inputs: &mut [&mut String; 6],
    preset: &mut Preset,
    watch_preset: &mut Preset,
    operations: [Option<&mut ToolOperation>; 2],
) -> bool {
    ui.spacing_mut().item_spacing = egui::vec2(6.0, 5.0);
    let mut close = false;
    let mut advanced = advanced_mode(ui.ctx());
    let mut jump = ui.ctx().data_mut(|data| {
        data.remove_temp::<SettingsJump>(egui::Id::new("yttraydl-settings-jump"))
            .unwrap_or_default()
    });
    if !advanced && *tab == 2 {
        *tab = 0;
    }
    let compact = ui.available_height() < 500.0;
    #[cfg(test)]
    let mut chrome = SettingsChrome::default();
    let header = egui::Frame::NONE
        .fill(WELL)
        .stroke(egui::Stroke::new(1.0_f32, HAIRLINE))
        .corner_radius(RADIUS)
        .inner_margin(3)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("View").strong());
                for (mode, label) in [(false, "Everyday"), (true, "Advanced")] {
                    let selected = advanced == mode;
                    let response = ui.add(egui::Button::new(label).selected(selected));
                    response.widget_info(|| {
                        egui::WidgetInfo::selected(
                            egui::WidgetType::RadioButton,
                            true,
                            selected,
                            label,
                        )
                    });
                    if response
                        .on_hover_text(if mode {
                            "Show all options and site rules"
                        } else {
                            "Show common options"
                        })
                        .clicked()
                        && !selected
                    {
                        advanced = mode;
                        jump = SettingsJump::ModeChange;
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    close = ui
                        .button("Close")
                        .on_hover_text("Settings save automatically")
                        .clicked();
                    if !compact {
                        ui.label(
                            egui::RichText::new("Changes save automatically")
                                .small()
                                .color(TEXT_DIM),
                        );
                    }
                });
            })
        });
    #[cfg(test)]
    {
        chrome.header = header.response.rect;
    }
    #[cfg(not(test))]
    let _ = header;
    if jump == SettingsJump::ModeChange {
        set_advanced_mode(ui.ctx(), advanced);
        *sections = [0; 4];
        *anchors = [0; 4];
        if !advanced && *tab == 2 {
            *tab = 0;
        }
    }
    let tabs = egui::Frame::NONE
        .fill(CARD)
        .stroke(egui::Stroke::new(1.0_f32, HAIRLINE))
        .corner_radius(RADIUS)
        .inner_margin(3)
        .show(ui, |ui| {
            ui.push_id("settings-tabs", |ui| {
                let visible_tabs = [(0, "General"), (1, "Downloads"), (2, "Rules"), (3, "Tools")];
                let count = visible_tabs.len();
                let share = ((ui.available_width()
                    - (count - 1) as f32 * ui.spacing().item_spacing.x)
                    / count as f32)
                    .floor();
                ui.horizontal(|ui| {
                    for (index, label) in visible_tabs {
                        let selected = *tab == index;
                        let response = ui
                            .add_sized(
                                [share, ui.spacing().interact_size.y],
                                egui::Button::new(egui::RichText::new(label).color(if selected {
                                    TEXT
                                } else {
                                    TEXT_DIM
                                }))
                                .selected(selected)
                                .truncate(),
                            )
                            .on_hover_text(label);
                        // Focus a harmless navigation control, not Install: the
                        // user must explicitly choose whether to download tools.
                        if (jump == SettingsJump::ToolSetup && index == 3)
                            || (jump == SettingsJump::DownloadDefaults && index == 1)
                        {
                            response.request_focus();
                        }
                        response.widget_info(|| {
                            egui::WidgetInfo::selected(
                                egui::WidgetType::SelectableLabel,
                                true,
                                selected,
                                label,
                            )
                        });
                        let help = if index == 2 && !advanced {
                            "Open site rules and switch to Advanced"
                        } else {
                            label
                        };
                        if response.on_hover_text(help).clicked() {
                            *tab = index;
                            if index == 2 && !advanced {
                                advanced = true;
                                set_advanced_mode(ui.ctx(), true);
                                *sections = [0; 4];
                                *anchors = [0; 4];
                                jump = SettingsJump::ModeChange;
                            }
                        }
                    }
                });
            });
        });
    #[cfg(test)]
    {
        chrome.tabs = tabs.response.rect;
    }
    #[cfg(not(test))]
    let _ = tabs;
    for operation in operations.into_iter().flatten() {
        compact_progress(ui, operation, compact);
    }
    let labels = SECTIONS[*tab];
    let available_sections = visible_sections(*tab, s, advanced);
    if !available_sections.contains(&sections[*tab]) {
        sections[*tab] = available_sections[0];
        anchors[*tab] = 0;
    }
    let old_section = sections[*tab];
    if *tab == 2 {
        let navigation = egui::Frame::NONE
            .fill(WELL)
            .stroke(egui::Stroke::new(1.0_f32, HAIRLINE))
            .corner_radius(RADIUS)
            .inner_margin(2)
            .show(ui, |ui| {
                ui.push_id("settings-rules-navigation", |ui| {
                    if !compact
                        && ui.available_height()
                            >= 300.0
                                * (ui.text_style_height(&egui::TextStyle::Body) / 14.0).max(1.0)
                    {
                        rules_navigation(ui, &mut sections[*tab]);
                    } else {
                        ui.horizontal(|ui| {
                            let index = sections[*tab];
                            let width = remaining_after_button(ui, "Next group");
                            if navigation_button(ui, index > 0, "Back", "Previous rule group")
                                .clicked()
                            {
                                sections[*tab] = index - 1;
                            }
                            let label =
                                format!("{} · {}/{}", labels[index], index + 1, labels.len());
                            ui.add_sized(
                                [
                                    width.min(remaining_after_button(ui, "Next group")),
                                    ui.spacing().interact_size.y,
                                ],
                                egui::Label::new(&label).truncate(),
                            )
                            .on_hover_text(label);
                            if navigation_button(
                                ui,
                                index + 1 < labels.len(),
                                "Next group",
                                "Next rule group",
                            )
                            .clicked()
                            {
                                sections[*tab] = index + 1;
                            }
                        });
                    }
                });
            });
        #[cfg(test)]
        {
            chrome.section = navigation.response.rect;
        }
        #[cfg(not(test))]
        let _ = navigation;
    }
    let all: Vec<_> = if *tab == 2 {
        rows(*tab, sections[*tab], s)
            .into_iter()
            .map(|row| (sections[*tab], row))
            .collect()
    } else {
        visible_flat_rows(*tab, s, advanced)
    };
    if old_section != sections[*tab] {
        anchors[*tab] = all
            .iter()
            .position(|(section, _)| *section == sections[*tab])
            .unwrap_or(0);
    }
    let scale = (ui.text_style_height(&egui::TextStyle::Body) / 14.0).max(1.0);
    let footer_frame = egui::Frame::NONE
        .fill(WELL)
        .stroke(egui::Stroke::new(1.0_f32, HAIRLINE))
        .corner_radius(RADIUS)
        .inner_margin(egui::Margin::symmetric(8, 4));
    let footer_control = (ui.text_style_height(&egui::TextStyle::Button)
        + 2.0 * ui.spacing().button_padding.y)
        .max(26.0);
    let body_outer = (ui.available_height()
        - footer_control
        - footer_frame.total_margin().sum().y
        - ui.spacing().item_spacing.y)
        .max(1.0);
    let padding = if compact || body_outer < 300.0 { 2 } else { 8 };
    let body_frame = egui::Frame::NONE
        .fill(CARD)
        .stroke(egui::Stroke::new(1.0_f32, HAIRLINE))
        .corner_radius(RADIUS)
        .inner_margin(egui::Margin::symmetric(
            padding,
            if body_outer < 180.0 { 1 } else { padding },
        ));
    let margin = body_frame.total_margin().sum();
    let body_height = (body_outer - margin.y).max(1.0);
    let body_width = (ui.available_width() - margin.x).max(1.0);
    let focus_cache = ui.id().with(("settings-focus-rows", *tab));
    if jump == SettingsJump::None && old_section == sections[*tab] {
        if let Some(focused) = ui
            .memory(|memory| memory.focused())
            .and_then(|id| ui.ctx().read_response(id))
        {
            if let Some(previous) = ui
                .ctx()
                .data(|data| data.get_temp::<Vec<((usize, &'static str), egui::Rect)>>(focus_cache))
            {
                if let Some((key, _)) = previous
                    .iter()
                    .find(|(_, rect)| rect.contains(focused.rect.center()))
                {
                    if let Some(index) = all.iter().position(|candidate| candidate == key) {
                        anchors[*tab] = index;
                    }
                }
            }
        }
    }
    let heights: Vec<_> = all
        .iter()
        .map(|(section, row)| {
            (
                *section,
                effective_row_height(ui, row, body_width) * scale + 6.0,
            )
        })
        .collect();
    let heading = ui
        .text_style_height(&egui::TextStyle::Body)
        .max(ui.spacing().interact_size.y)
        + ui.spacing().item_spacing.y;
    let plan = settings_layout::grouped_pages(&heights, heading, body_height);
    anchors[*tab] = anchors[*tab].min(all.len().saturating_sub(1));
    let page = plan
        .iter()
        .position(|range| range.contains(&anchors[*tab]))
        .unwrap_or(0);
    if let Some((section, _)) = all.get(anchors[*tab]) {
        sections[*tab] = *section;
    }
    let mut rendered_rows = Vec::new();
    let card = body_frame.show(ui, |ui| {
        ui.push_id("settings-body", |ui| {
            ui.allocate_ui_with_layout(
                egui::vec2(body_width, body_height),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ui.set_min_size(egui::vec2(body_width, body_height));
                    #[cfg(test)]
                    {
                        chrome.inner = ui.max_rect();
                    }
                    if *tab == 2 && sections[*tab] < 6 {
                        ui.scope_builder(
                            egui::UiBuilder::new()
                                .id(("yttraydl-settings-collection", sections[*tab])),
                            |ui| {
                                collection(
                                    ui,
                                    sections[*tab],
                                    &mut collection_pages[sections[*tab]],
                                    s,
                                    out,
                                    inputs,
                                    preset,
                                    watch_preset,
                                )
                            },
                        );
                    } else {
                        for index in plan[page].clone() {
                            let (section, row) = all[index];
                            if index == plan[page].start || all[index - 1].0 != section {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new(labels[section]).strong().color(TEXT),
                                    );
                                    let (line, _) = ui.allocate_exact_size(
                                        egui::vec2(ui.available_width().max(0.0), 1.0),
                                        egui::Sense::hover(),
                                    );
                                    ui.painter().line_segment(
                                        [line.left_center(), line.right_center()],
                                        egui::Stroke::new(1.0_f32, HAIRLINE),
                                    );
                                });
                            }
                            let rendered = ui.scope_builder(
                                egui::UiBuilder::new().id((
                                    "yttraydl-settings-control",
                                    *tab,
                                    section,
                                    row,
                                )),
                                |ui| {
                                    render_row(
                                        ui, row, s, out, autostart, bin, tools, fetching, reset,
                                    )
                                },
                            );
                            rendered_rows.push(((section, row), rendered.response.rect));
                            ui.add_space(6.0);
                        }
                    }
                },
            )
        });
    });
    #[cfg(test)]
    {
        chrome.card = card.response.rect;
    }
    #[cfg(not(test))]
    let _ = card;
    ui.ctx()
        .data_mut(|data| data.insert_temp(focus_cache, rendered_rows));
    if plan.len() > 1 {
        let footer = footer_frame.show(ui, |ui| {
            ui.push_id("settings-page-navigation", |ui| {
                ui.horizontal(|ui| {
                    if navigation_button(ui, page > 0, "Previous", "Previous Page").clicked() {
                        anchors[*tab] = plan[page - 1].start;
                    }
                    let width = remaining_after_button(ui, "Next");
                    ui.add_sized(
                        [width, footer_control],
                        egui::Label::new(format!("Page {} of {}", page + 1, plan.len())).truncate(),
                    );
                    if navigation_button(ui, page + 1 < plan.len(), "Next", "Next Page").clicked() {
                        anchors[*tab] = plan[page + 1].start;
                    }
                })
            });
        });
        #[cfg(test)]
        {
            chrome.footer = footer.response.rect;
        }
        #[cfg(not(test))]
        let _ = footer;
    }
    #[cfg(test)]
    ui.ctx()
        .data_mut(|data| data.insert_temp(egui::Id::new("settings-chrome"), chrome));
    close
}

#[cfg(test)]
#[path = "settings_pages_tests.rs"]
mod tests;

//! Exercise the actual main widgets without clipboard access or download I/O.
use super::*;

struct Draw {
    controls: MainControls,
    gear: egui::Response,
    body: egui::Rect,
    used: egui::Rect,
    labels: Vec<(String, egui::Rect)>,
    roles: Vec<(String, String)>,
}

struct Harness {
    ctx: egui::Context,
    input: MainInput,
    monitoring: bool,
    auto: bool,
    missing: Option<ToolFamily>,
}

impl Harness {
    fn new(text: &str) -> Self {
        let ctx = egui::Context::default();
        super::super::apply_theme(&ctx);
        ctx.enable_accesskit();
        let mut input = MainInput::default();
        input.append_paste(text);
        Self {
            ctx,
            input,
            monitoring: false,
            auto: false,
            missing: Some(ToolFamily::YtDlp),
        }
    }

    fn draw(&mut self, size: egui::Vec2, events: Vec<egui::Event>) -> Draw {
        let mut observed = None;
        let output = self.ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
                events,
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default()
                    .frame(egui::Frame::NONE)
                    .show(ctx, |ui| {
                        let full = ui.max_rect();
                        let gear = downloads_header(ui);
                        let (body, _) = main_regions(full);
                        let mut child = ui.new_child(
                            egui::UiBuilder::new()
                                .max_rect(body)
                                .layout(egui::Layout::top_down(egui::Align::Min)),
                        );
                        child.set_clip_rect(body);
                        let controls = main_controls(
                            &mut child,
                            &mut self.input,
                            &mut self.monitoring,
                            &mut self.auto,
                            MainStatus {
                                tools: "yt-dlp: Not found · ffmpeg: Ready",
                                quality: "Best video + audio",
                                folder: r"C:\Downloads",
                                missing: self.missing,
                            },
                        );
                        observed = Some((controls, gear, body, child.min_rect()));
                    });
            },
        );
        let mut roles = Vec::new();
        let labels = output
            .platform_output
            .accesskit_update
            .unwrap()
            .nodes
            .into_iter()
            .filter_map(|(_, node)| {
                let label = node.label().or_else(|| node.value())?.to_owned();
                let r = node.bounds()?;
                roles.push((label.clone(), format!("{:?}", node.role())));
                Some((
                    label,
                    egui::Rect::from_min_max(
                        egui::pos2(r.x0 as f32, r.y0 as f32),
                        egui::pos2(r.x1 as f32, r.y1 as f32),
                    ),
                ))
            })
            .collect();
        let (controls, gear, body, used) = observed.unwrap();
        Draw {
            controls,
            gear,
            body,
            used,
            labels,
            roles,
        }
    }

    fn click(&mut self, size: egui::Vec2, label: &str) -> Draw {
        self.draw(size, Vec::new());
        let snapshot = self.draw(size, Vec::new());
        let pos = snapshot
            .labels
            .iter()
            .find(|(name, _)| name == label)
            .unwrap_or_else(|| panic!("Missing main action {label}: {:?}", snapshot.labels))
            .1
            .center();
        self.draw(
            size,
            vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
        self.draw(
            size,
            vec![egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            }],
        )
    }

    fn focus_editor(&mut self) {
        let size = egui::vec2(600.0, 450.0);
        self.draw(size, Vec::new());
        let pos = self.draw(size, Vec::new()).controls.editor_rect.center();
        self.draw(
            size,
            vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
        let result = self.draw(
            size,
            vec![egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            }],
        );
        assert_eq!(
            self.ctx.memory(|memory| memory.focused()),
            Some(result.controls.input.id)
        );
    }
}

fn enter(modifiers: egui::Modifiers) -> egui::Event {
    egui::Event::Key {
        key: egui::Key::Enter,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    }
}

#[test]
fn actual_main_editor_and_every_action_fit_default_and_minimum_windows() {
    for size in [egui::vec2(600.0, 450.0), egui::vec2(480.0, 420.0)] {
        for dpi in [1.0, 1.25, 1.5, 2.0] {
            for text in [
                String::new(),
                "https://example.invalid/a\ninvalid line\nhttps://example.invalid/b".into(),
                (0..100)
                    .map(|i| format!("https://example.invalid/{i}"))
                    .collect::<Vec<_>>()
                    .join("\n"),
            ] {
                let mut fixture = Harness::new(&text);
                fixture.ctx.set_pixels_per_point(dpi);
                fixture.draw(size, Vec::new());
                let drawn = fixture.draw(size, Vec::new());
                assert!(
                    drawn.body.expand(0.5).contains_rect(drawn.used),
                    "size={size:?} dpi={dpi}: {:?} outside {:?}",
                    drawn.used,
                    drawn.body
                );
                assert!(drawn.body.contains_rect(drawn.controls.editor_rect));
                if text.lines().count() <= 3 {
                    assert!(drawn.controls.input.rect.height()>=0.9*drawn.controls.editor_rect.height(),
                        "Editable box must fill its reserved viewport: input={:?}, viewport={:?}, size={size:?}, dpi={dpi}",drawn.controls.input.rect,drawn.controls.editor_rect);
                }

                let line = fixture.ctx.style().text_styles[&egui::TextStyle::Body].size;
                assert!(drawn.controls.editor_rect.height() >= 3.0 * line);
                assert!(drawn.body.contains_rect(drawn.controls.queue_button.rect));
                assert!(drawn
                    .body
                    .contains_rect(drawn.controls.download_now_button.rect));
                assert!(
                    drawn.controls.download_now_button.rect.top()
                        >= drawn.controls.editor_rect.bottom() - 0.5,
                    "Download Now must sit under the URL entry box"
                );
                assert!(
                    drawn.controls.queue_button.rect.right()
                        <= drawn.controls.download_now_button.rect.left() + 0.5,
                    "Queue must be the first action"
                );
                assert!(drawn.body.contains_rect(drawn.controls.review_button.rect));
                assert_eq!(drawn.controls.buttons.len(), MAIN_ACTIONS.len() + 1);
                for (_, response) in &drawn.controls.buttons {
                    assert!(drawn.body.contains_rect(response.rect));
                }
                assert!(drawn.gear.rect.bottom() < drawn.body.top());
                assert!(drawn.gear.rect.center().x > size.x / 2.0);
                assert!(drawn
                    .roles
                    .iter()
                    .any(|(name, role)| name == "Settings" && role == "Button"));
                for label in ["Paste", "Clear", "Undo Clear"] {
                    let (_, rect) = drawn.labels.iter().find(|(name, _)| name == label).unwrap();
                    assert!(
                        drawn.body.contains_rect(*rect),
                        "Toolbar button {label} clipped"
                    );
                }
            }
        }
    }
}

#[test]
fn settings_gear_responds_to_mouse_and_keyboard_without_submitting_links() {
    let size = egui::vec2(480.0, 420.0);
    let mut fixture = Harness::new("https://example.invalid/keep");
    let clicked = fixture.click(size, "Settings");
    assert!(clicked.gear.clicked());
    assert!(!clicked.controls.queue && !clicked.controls.download_now);
    let drawn = fixture.draw(size, Vec::new());
    drawn.gear.request_focus();
    let keyed = fixture.draw(size, vec![enter(egui::Modifiers::NONE)]);
    assert!(keyed.gear.clicked());
    assert!(!keyed.controls.queue && !keyed.controls.download_now);
    assert_eq!(fixture.input.text, "https://example.invalid/keep");
}

#[test]
fn counts_use_singular_plural_and_remain_visible_after_feedback() {
    let size = egui::vec2(480.0, 420.0);
    for (input, label) in [
        ("", "0 valid links detected"),
        ("https://example.invalid/one", "1 valid link detected"),
        (
            "https://example.invalid/one\nhttps://example.invalid/two",
            "2 valid links detected",
        ),
    ] {
        let mut fixture = Harness::new(input);
        fixture.input.feedback = Some("Previous submission feedback".into());
        fixture.draw(size, Vec::new());
        let result = fixture.draw(size, Vec::new());
        assert!(result.labels.iter().any(|(text, _)| text == label));
        assert!(result
            .labels
            .iter()
            .any(|(text, _)| text == "Pasting won’t start a download."));
    }
}

#[test]
fn download_now_requests_immediate_download_only_with_valid_input() {
    let size = egui::vec2(480.0, 420.0);
    let mut fixture = Harness::new("https://example.invalid/a");
    fixture.draw(size, Vec::new());
    let drawn = fixture.draw(size, Vec::new());
    assert!(drawn.controls.download_now_button.enabled());
    // The gradient button paints its own text, so click its rect directly.
    let pos = drawn.controls.download_now_button.rect.center();
    fixture.draw(
        size,
        vec![
            egui::Event::PointerMoved(pos),
            egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
        ],
    );
    let clicked = fixture.draw(
        size,
        vec![egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        }],
    );
    assert!(clicked.controls.download_now);
    assert!(!clicked.controls.queue && !clicked.controls.review);
    assert_eq!(fixture.input.text, "https://example.invalid/a");

    for text in ["", "fix this invalid line"] {
        let mut fixture = Harness::new(text);
        fixture.draw(size, Vec::new());
        let drawn = fixture.draw(size, Vec::new());
        assert!(!drawn.controls.download_now);
        assert!(!drawn.controls.download_now_button.enabled());
    }
}

#[test]
fn optional_local_tools_open_from_one_menu_without_disturbing_the_download_draft() {
    let size = egui::vec2(480.0, 420.0);
    for (label, action) in [
        ("Player", MainAction::Player),
        ("Lyrics & Tags", MainAction::Tags),
        ("Video Encoder", MainAction::Encoder),
    ] {
        let mut fixture = Harness::new("https://example.invalid/keep");
        fixture.draw(size, Vec::new());
        let closed = fixture.draw(size, Vec::new());
        assert!(closed.labels.iter().all(|(name, _)| name != label));
        assert_eq!(fixture.input.preview.as_ref().unwrap().urls.len(), 1);
        fixture.click(size, "Local tools");
        let opened = fixture.draw(size, Vec::new());
        assert!(opened.labels.iter().any(|(name, _)| name == label));
        assert!(opened
            .labels
            .iter()
            .any(|(name, _)| name.contains("Separate ffplay required")));
        assert!(opened
            .labels
            .iter()
            .any(|(name, _)| name.contains("Hardware encoding is experimental")));
        let selected = fixture.click(size, label);
        assert_eq!(selected.controls.local_action, Some(action));
        assert!(!selected.controls.queue && !selected.controls.review);
        assert_eq!(fixture.input.text, "https://example.invalid/keep");
    }
}

#[test]
fn local_tools_menu_can_be_opened_from_keyboard_without_queueing() {
    let size = egui::vec2(480.0, 420.0);
    let mut fixture = Harness::new("https://example.invalid/keep");
    fixture.draw(size, Vec::new());
    let drawn = fixture.draw(size, Vec::new());
    let menu = drawn
        .controls
        .buttons
        .iter()
        .find(|(action, _)| *action == MainAction::LocalTools)
        .unwrap();
    menu.1.request_focus();
    let opened = fixture.draw(size, vec![enter(egui::Modifiers::NONE)]);
    assert!(!opened.controls.queue && !opened.controls.review);
    assert!(opened.labels.iter().any(|(label, _)| label == "Player"));
    assert_eq!(fixture.input.text, "https://example.invalid/keep");
}

#[test]
fn clipboard_switches_expose_names_and_checkbox_roles_to_accesskit() {
    let size = egui::vec2(480.0, 420.0);
    let mut fixture = Harness::new("");
    fixture.draw(size, Vec::new());
    let drawn = fixture.draw(size, Vec::new());
    for name in ["Monitor clipboard", "Auto-download copied links"] {
        assert!(drawn
            .roles
            .iter()
            .any(|(label, role)| label == name && role == "CheckBox"));
    }
    let monitoring = fixture.click(size, "Monitor clipboard");
    assert!(monitoring.controls.monitoring_changed && fixture.monitoring);
    let automatic = fixture.click(size, "Auto-download copied links");
    assert!(automatic.controls.auto_changed && fixture.auto);
}

#[test]
fn missing_tool_guidance_is_explicit_and_does_not_submit_links() {
    assert_eq!(missing_tool(false, false, false), None);
    assert_eq!(missing_tool(true, false, false), Some(ToolFamily::YtDlp));
    assert_eq!(missing_tool(true, false, true), Some(ToolFamily::YtDlp));
    assert_eq!(missing_tool(true, true, false), Some(ToolFamily::FFmpeg));
    assert_eq!(missing_tool(true, true, true), None);
    let size = egui::vec2(480.0, 420.0);
    for family in [ToolFamily::YtDlp, ToolFamily::FFmpeg] {
        let mut fixture = Harness::new("https://example.invalid/keep");
        fixture.missing = Some(family);
        let selected = fixture.click(size, "Set up tools");
        assert_eq!(selected.controls.setup_tools, Some(family));
        assert!(!selected.controls.queue && !selected.controls.review);
        assert_eq!(fixture.input.text, "https://example.invalid/keep");
    }
    let mut fixture = Harness::new("https://example.invalid/keep");
    fixture.missing = None;
    fixture.draw(size, Vec::new());
    let drawn = fixture.draw(size, Vec::new());
    assert!(drawn
        .labels
        .iter()
        .all(|(label, _)| label != "Set up tools"));
}

#[test]
fn plain_enter_inserts_a_newline_but_ctrl_enter_requests_one_batch() {
    let size = egui::vec2(600.0, 450.0);
    let mut fixture = Harness::new("https://example.invalid/a");
    fixture.focus_editor();
    let before = fixture.input.text.clone();
    let result = fixture.draw(egui::vec2(600.0, 450.0), vec![enter(egui::Modifiers::NONE)]);
    assert!(!result.controls.queue && !result.controls.review);
    assert_eq!(fixture.input.text.len(), before.len() + 1);
    assert!(fixture.input.text.contains('\n'));
    let before_submit = fixture.input.text.clone();
    let result = fixture.draw(egui::vec2(600.0, 450.0), vec![enter(egui::Modifiers::CTRL)]);
    assert!(result.controls.queue && !result.controls.review);
    assert_eq!(
        fixture.input.text, before_submit,
        "Ctrl+Enter must not add a newline or clear unaccepted text"
    );
    assert!(
        !fixture
            .draw(egui::vec2(600.0, 450.0), Vec::new())
            .controls
            .queue
    );
    fixture.focus_editor();
    let drawn = fixture.draw(size, Vec::new());
    drawn.controls.buttons[0].1.request_focus();
    assert_eq!(
        fixture.ctx.memory(|memory| memory.focused()),
        Some(drawn.controls.buttons[0].1.id)
    );
    assert!(
        !fixture
            .draw(size, vec![enter(egui::Modifiers::CTRL)])
            .controls
            .queue,
        "Ctrl+Enter while a feature button is focused must not submit the editor"
    );
}

#[test]
fn actual_paste_event_updates_preview_without_queue_or_popup_intent() {
    let mut fixture = Harness::new("");
    fixture.focus_editor();
    let text =
        "https://example.invalid/a\nhttps://example.invalid/b\nhttps://example.invalid/a\nfix this";
    let result = fixture.draw(
        egui::vec2(600.0, 450.0),
        vec![egui::Event::Paste(text.into())],
    );
    assert!(!result.controls.queue && !result.controls.review);
    assert_eq!(fixture.input.text, text);
    let parsed = fixture.input.preview.as_ref().unwrap();
    assert_eq!(parsed.urls.len(), 2);
    assert_eq!(parsed.duplicate_count, 1);
    assert_eq!(parsed.remaining_text, "fix this");
}

#[test]
fn current_default_quality_remains_visible_during_invalid_duplicate_and_feedback_states() {
    for text in [
        "",
        "invalid line",
        "https://example.invalid/a\nhttps://example.invalid/a",
    ] {
        for feedback in [None, Some("Queued 1 link; invalid text remains".to_owned())] {
            let mut fixture = Harness::new(text);
            fixture.input.feedback = feedback;
            fixture.draw(egui::vec2(480.0, 420.0), Vec::new());
            let drawn = fixture.draw(egui::vec2(480.0, 420.0), Vec::new());
            let (_, rect) = drawn.labels.iter().find(|(label, _)| label.contains("Best video + audio"))
                .expect("The current default quality must remain visible beside changing input feedback");
            assert!(drawn.body.contains_rect(*rect));
        }
    }
}

#[test]
fn queue_requires_valid_input_and_editor_focus_for_the_keyboard_shortcut() {
    let size = egui::vec2(480.0, 420.0);
    for text in ["", "fix this invalid line"] {
        let mut fixture = Harness::new(text);
        fixture.focus_editor();
        let result = fixture.draw(size, vec![enter(egui::Modifiers::CTRL)]);
        assert!(!result.controls.queue && !result.controls.review);
        assert!(!result.controls.queue_button.enabled());
        assert!(!result.controls.review_button.enabled());
    }
    let mut fixture = Harness::new("https://example.invalid/a");
    fixture.draw(size, Vec::new());
    assert!(
        !fixture
            .draw(size, vec![enter(egui::Modifiers::CTRL)])
            .controls
            .queue
    );
}

#[test]
fn oversized_actual_egui_paste_keeps_existing_focused_text_and_never_submits() {
    let max = yttraydl::url_detect::MAX_BATCH_BYTES;
    for pasted in ["é".repeat(max), "x".repeat(max - 8)] {
        let mut fixture = Harness::new("https://example.invalid/keep-me");
        fixture.focus_editor();
        let before = fixture.input.text.clone();
        let result = fixture.draw(egui::vec2(480.0, 420.0), vec![egui::Event::Paste(pasted)]);
        assert_eq!(
            fixture.input.text, before,
            "Reject the whole oversized paste, without truncation or losing the previous draft"
        );
        assert!(!result.controls.queue && !result.controls.review);
        assert_eq!(fixture.input.preview.as_ref().unwrap().urls.len(), 1);
        assert!(fixture.input.feedback.is_some());
    }
}

#[test]
fn rejected_paste_atomically_restores_draft_and_preview_for_the_entire_input_frame() {
    let mut fixture = Harness::new("https://example.invalid/keep-me");
    fixture.focus_editor();
    let before = fixture.input.text.clone();
    let result = fixture.draw(
        egui::vec2(480.0, 420.0),
        vec![
            egui::Event::Paste("x".repeat(yttraydl::url_detect::MAX_BATCH_BYTES + 1)),
            egui::Event::Text("x".into()),
        ],
    );
    assert_eq!(fixture.input.text, before);
    assert_eq!(
        fixture.input.preview,
        yttraydl::url_detect::parse_batch_input(&fixture.input.text)
    );
    assert!(!result.controls.queue && !result.controls.review);
    assert!(fixture.input.feedback.is_some());
}

#[test]
fn rejected_paste_and_ctrl_enter_in_one_frame_cannot_submit_the_previous_draft() {
    let mut fixture = Harness::new("https://example.invalid/do-not-submit-old-draft");
    fixture.focus_editor();
    let before = fixture.input.text.clone();
    let result = fixture.draw(
        egui::vec2(480.0, 420.0),
        vec![
            egui::Event::Paste("x".repeat(yttraydl::url_detect::MAX_BATCH_BYTES + 1)),
            enter(egui::Modifiers::CTRL),
        ],
    );
    assert_eq!(fixture.input.text, before);
    assert!(
        !result.controls.queue && !result.controls.review,
        "A rejected paste must not cause Ctrl+Enter to queue stale previous input"
    );
    assert!(fixture.input.feedback.is_some());
}

#[test]
fn append_and_undo_clear_preserve_drafts_and_limit_errors_never_replace_text() {
    let mut input = MainInput::default();
    input.append_paste("https://example.invalid/a");
    input.append_paste("https://example.invalid/b");
    assert_eq!(
        input.text,
        "https://example.invalid/a\nhttps://example.invalid/b"
    );
    let original = input.text.clone();
    input.append_paste(&"x".repeat(yttraydl::url_detect::MAX_BATCH_BYTES));
    assert_eq!(input.text, original);
    assert!(input.feedback.is_some());
    input.clear();
    assert!(input.text.is_empty() && input.can_undo_clear());
    input.undo_clear();
    assert_eq!(input.text, original);
    assert!(!input.can_undo_clear());
    input.clear();
    input.append_paste("new draft");
    input.undo_clear();
    assert_eq!(
        input.text, "new draft",
        "Undo must not overwrite subsequent typing"
    );
    input.accepted(String::new(), "Queued with defaults".into());
    assert!(
        !input.can_undo_clear(),
        "Successful admission must discard the stale cleared URLs"
    );
}

#[test]
fn queue_action_has_a_button_role_and_only_queues_when_activated() {
    let size = egui::vec2(480.0, 420.0);
    let mut fixture = Harness::new("https://example.invalid/queue-test");
    fixture.draw(size, Vec::new());
    let drawn = fixture.draw(size, Vec::new());
    assert!(drawn
        .roles
        .iter()
        .any(|(name, role)| name == "Queue downloads" && role == "Button"));
    assert!(!drawn.controls.queue && !drawn.controls.download_now);
    drawn.controls.queue_button.request_focus();
    let activated = fixture.draw(size, vec![enter(egui::Modifiers::NONE)]);
    assert!(
        activated.controls.queue && !activated.controls.download_now && !activated.controls.review
    );
    assert_eq!(fixture.input.text, "https://example.invalid/queue-test");
}

#[test]
fn main_footer_exposes_quit_but_not_tray_visibility() {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let output = ctx.run(Default::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let rect = egui::Rect::from_min_size(ui.cursor().min, egui::vec2(480.0, 38.0));
            let mut footer = ui.new_child(egui::UiBuilder::new().max_rect(rect));
            assert!(!panel_footer(&mut footer, rect));
        });
    });
    let update = output.platform_output.accesskit_update.unwrap();
    let labels: Vec<_> = update
        .nodes
        .iter()
        .filter_map(|(_, node)| node.label())
        .collect();
    assert!(labels.contains(&"Exit ytTrayDL"), "{labels:?}");
    assert!(!labels.contains(&"Hide tray icon"), "{labels:?}");
}

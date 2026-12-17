//! Additional Settings chrome/selection tests. Existing exhaustive page coverage
//! remains in the parent test module and uses the same production renderer.
use super::*;

struct PolishFixture {
    ctx: egui::Context,
    settings: Settings,
    tab: usize,
    sections: [usize; 4],
    anchors: [usize; 4],
    pages: [usize; 6],
    drafts: [String; 6],
    first: ToolOperation,
    second: ToolOperation,
}

struct PolishFrame {
    names: Vec<(String, egui::Rect)>,
    bounds: egui::Rect,
    available: egui::Rect,
    chrome: SettingsChrome,
    controls: Vec<egui::Rect>,
}

impl PolishFixture {
    fn new() -> Self {
        let ctx = context(1.0);
        ctx.enable_accesskit();
        let mut settings = settings_fixture();
        settings.audio_quality = AudioQuality::Kbps192;
        for section in 0..6 {
            populate_collection(&mut settings, section, 1);
        }
        Self {
            ctx,
            settings,
            tab: 0,
            sections: [0; 4],
            anchors: [0; 4],
            pages: [0; 6],
            drafts: std::array::from_fn(|index| format!("preserved-settings-draft-{index}")),
            first: operation(1),
            second: operation(2),
        }
    }

    fn draw(&mut self, size: egui::Vec2, events: Vec<egui::Event>, progress: usize) -> PolishFrame {
        let mut bounds = egui::Rect::NOTHING;
        let mut available = egui::Rect::NOTHING;
        let output = self.ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
                events,
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    available = ui.available_rect_before_wrap();
                    let [a, b, c, d, e, f] = &mut self.drafts;
                    bounds = ui
                        .scope(|ui| {
                            render(
                                ui,
                                &mut self.tab,
                                &mut self.sections,
                                &mut self.anchors,
                                &mut self.pages,
                                &mut self.settings,
                                &mut SettingsOutcome::default(),
                                false,
                                &None,
                                &tools_fixture(),
                                false,
                                &mut false,
                                &mut [a, b, c, d, e, f],
                                &mut Preset::Custom,
                                &mut Preset::Custom,
                                [
                                    if progress > 0 {
                                        Some(&mut self.first)
                                    } else {
                                        None
                                    },
                                    if progress > 1 {
                                        Some(&mut self.second)
                                    } else {
                                        None
                                    },
                                ],
                            );
                        })
                        .response
                        .rect;
                });
            },
        );
        let mut controls = Vec::new();
        let names = output
            .platform_output
            .accesskit_update
            .unwrap()
            .nodes
            .into_iter()
            .filter_map(|(_, node)| {
                let r = node.bounds()?;
                let rect = egui::Rect::from_min_max(
                    egui::pos2(r.x0 as f32, r.y0 as f32),
                    egui::pos2(r.x1 as f32, r.y1 as f32),
                );
                if matches!(
                    format!("{:?}", node.role()).as_str(),
                    "Button" | "TextInput" | "CheckBox" | "RadioButton" | "Slider"
                ) {
                    controls.push(rect);
                }
                let text = node.label().or_else(|| node.value())?.to_owned();
                Some((text, rect))
            })
            .collect();
        PolishFrame {
            names,
            bounds,
            available,
            chrome: self
                .ctx
                .data(|data| data.get_temp::<SettingsChrome>(egui::Id::new("settings-chrome")))
                .unwrap(),
            controls,
        }
    }

    fn click(&mut self, size: egui::Vec2, label: &str, progress: usize) -> PolishFrame {
        let snapshot = self.draw(size, Vec::new(), progress);
        let point = snapshot
            .names
            .iter()
            .find(|(name, _)| name == label)
            .unwrap_or_else(|| panic!("Missing Settings action {label}: {:?}", snapshot.names))
            .1
            .center();
        self.draw(
            size,
            vec![
                egui::Event::PointerMoved(point),
                egui::Event::PointerButton {
                    pos: point,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
            progress,
        );
        self.draw(
            size,
            vec![egui::Event::PointerButton {
                pos: point,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            }],
            progress,
        )
    }
}

#[test]
fn real_tab_navigation_preserves_all_46_fields_schema_legacy_and_six_drafts() {
    for size in [egui::vec2(600.0, 640.0), egui::vec2(480.0, 420.0)] {
        for progress in 0..=2 {
            let mut fixture = PolishFixture::new();
            let before = serde_json::to_value(&fixture.settings).unwrap();
            assert_eq!(
                before.as_object().unwrap().len(),
                48,
                "46 active fields plus schema/legacy"
            );
            let drafts = fixture.drafts.clone();
            fixture.draw(size, Vec::new(), progress);
            for (tab, label) in [(1, "Downloads"), (2, "Rules"), (3, "Tools"), (0, "General")] {
                let snapshot = fixture.click(size, label, progress);
                assert_eq!(fixture.tab, tab, "Actual tab button must navigate");
                assert!(snapshot
                    .available
                    .expand(0.5)
                    .contains_rect(snapshot.bounds));
                assert_eq!(serde_json::to_value(&fixture.settings).unwrap(), before);
                assert_eq!(fixture.drafts, drafts);
                assert_eq!(fixture.settings.audio_quality, AudioQuality::Kbps192);
            }
        }
    }
}

#[test]
fn inset_cards_reserve_padding_for_actual_controls_and_keep_footer_separate() {
    for size in [egui::vec2(600.0, 640.0), egui::vec2(480.0, 420.0)] {
        for progress in 0..=2 {
            let mut fixture = PolishFixture::new();
            for tab in 0..4 {
                fixture.tab = tab;
                fixture.draw(size, Vec::new(), progress);
                let frame = fixture.draw(size, Vec::new(), progress);
                let c = &frame.chrome;
                for rect in [c.header, c.tabs, c.section, c.card, c.footer] {
                    if rect.is_positive() {
                        assert!(
                            frame.available.expand(0.5).contains_rect(rect),
                            "Chrome outside viewport: {rect:?}"
                        );
                    }
                }
                assert!(
                    c.card.contains_rect(c.inner),
                    "size={size:?} tab={tab} progress={progress} chrome={c:?}"
                );
                assert!(c.inner.left() > c.card.left() && c.inner.top() > c.card.top());
                assert!(c.inner.right() < c.card.right() && c.inner.bottom() < c.card.bottom());
                assert!(c.tabs.bottom() <= c.card.top());
                assert!(c.card.bottom() <= c.footer.top());
                for control in frame.controls {
                    if c.card.contains(control.center()) {
                        assert!(
                            c.inner.expand(0.5).contains_rect(control),
                            "Actual control {control:?} spills into padding around {:?}",
                            c.inner
                        );
                    }
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum ChoiceKind {
    Preset,
    Browser,
    Section,
}
struct ChoiceFixture {
    ctx: egui::Context,
    settings: Settings,
    section: usize,
    kind: ChoiceKind,
    top: f32,
}
struct ChoiceFrame {
    names: Vec<(String, egui::Rect)>,
    options: Vec<(usize, egui::Rect)>,
    popup: Option<egui::Rect>,
    option_ids: Vec<(usize, egui::Id)>,
}
impl ChoiceFixture {
    fn draw(&mut self, events: Vec<egui::Event>) -> ChoiceFrame {
        let output = self.ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(480.0, 420.0),
                )),
                events,
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    ui.add_space(self.top);
                    match self.kind {
                        ChoiceKind::Preset => render_row(
                            ui,
                            "preset",
                            &mut self.settings,
                            &mut SettingsOutcome::default(),
                            false,
                            &None,
                            &tools_fixture(),
                            false,
                            &mut false,
                        ),
                        ChoiceKind::Browser => render_row(
                            ui,
                            "cookies",
                            &mut self.settings,
                            &mut SettingsOutcome::default(),
                            false,
                            &None,
                            &tools_fixture(),
                            false,
                            &mut false,
                        ),
                        ChoiceKind::Section => {
                            let options = SECTIONS[1]
                                .iter()
                                .enumerate()
                                .map(|(index, label)| (index, *label))
                                .collect::<Vec<_>>();
                            paged_choice(ui, "Section", &mut self.section, &options);
                        }
                    }
                });
            },
        );
        let names = output
            .platform_output
            .accesskit_update
            .unwrap()
            .nodes
            .into_iter()
            .filter_map(|(_, node)| {
                let name = node.label().or_else(|| node.value())?.to_owned();
                let r = node.bounds()?;
                Some((
                    name,
                    egui::Rect::from_min_max(
                        egui::pos2(r.x0 as f32, r.y0 as f32),
                        egui::pos2(r.x1 as f32, r.y1 as f32),
                    ),
                ))
            })
            .collect();
        ChoiceFrame {
            option_ids: self
                .ctx
                .data(|data| data.get_temp(egui::Id::new("settings-choice-option-ids")))
                .unwrap_or_default(),
            names,
            options: self
                .ctx
                .data(|data| data.get_temp(egui::Id::new("settings-choice-options")))
                .unwrap_or_default(),
            popup: self
                .ctx
                .data(|data| data.get_temp(egui::Id::new("settings-choice-popup"))),
        }
    }
    fn click(&mut self, label: &str) -> ChoiceFrame {
        let state = self.draw(Vec::new());
        let pos = state
            .names
            .iter()
            .find(|(name, _)| name == label)
            .unwrap_or_else(|| panic!("Missing popup action {label}: {:?}", state.names))
            .1
            .center();
        self.draw(vec![
            egui::Event::PointerMoved(pos),
            egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
        ]);
        self.draw(vec![egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        }]);
        self.draw(Vec::new())
    }
    fn key(&mut self, key: egui::Key) -> ChoiceFrame {
        self.draw(vec![
            egui::Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            },
            egui::Event::Key {
                key,
                physical_key: None,
                pressed: false,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            },
        ])
    }
}

#[test]
fn long_preset_browser_and_section_choices_page_without_scroll_and_select_by_keyboard() {
    for kind in [ChoiceKind::Preset, ChoiceKind::Browser, ChoiceKind::Section] {
        for dpi in [1.0, 2.0] {
            for top in [0.0, 240.0] {
                let ctx = context(1.0);
                ctx.set_pixels_per_point(dpi);
                ctx.enable_accesskit();
                let mut settings = settings_fixture();
                settings.default_preset = Preset::Best;
                settings.cookies_from_browser = String::new();
                let before = serde_json::to_value(&settings).unwrap();
                let mut fixture = ChoiceFixture {
                    ctx,
                    settings,
                    section: 0,
                    kind,
                    top,
                };
                fixture.draw(Vec::new());
                let (trigger, count) = match kind {
                    ChoiceKind::Preset => (Preset::Best.label(), Preset::ALL.len()),
                    ChoiceKind::Browser => ("Off", 9),
                    ChoiceKind::Section => (SECTIONS[1][0], SECTIONS[1].len()),
                };
                let mut state = fixture.click(trigger);
                assert!(egui::Popup::is_any_open(&fixture.ctx));
                let mut seen = Vec::new();
                for _ in 0..20 {
                    let popup = state.popup.expect("Actual bounded popup must be present");
                    assert!(
                        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(480.0, 420.0))
                            .expand(0.5)
                            .contains_rect(popup),
                        "Popup outside viewport: {popup:?}"
                    );
                    for (index, rect) in &state.options {
                        assert!(popup.expand(0.5).contains_rect(*rect),"kind={kind:?} top={top} dpi={dpi} option={index} rect={rect:?} popup={popup:?}");
                        seen.push(*index);
                    }
                    assert_eq!(
                        serde_json::to_value(&fixture.settings).unwrap(),
                        before,
                        "Paging alone must not change settings"
                    );
                    if state
                        .options
                        .last()
                        .is_some_and(|(index, _)| *index == count - 1)
                    {
                        break;
                    }
                    state = fixture.click("Next Choices");
                }
                seen.sort_unstable();
                seen.dedup();
                assert_eq!(seen, (0..count).collect::<Vec<_>>());
                let last_page_indices = state
                    .options
                    .iter()
                    .map(|(index, _)| *index)
                    .collect::<Vec<_>>();
                if last_page_indices[0] > 0 {
                    let previous = fixture.click("Previous Choices");
                    assert!(previous.options[0].0 < last_page_indices[0]);
                    assert_eq!(serde_json::to_value(&fixture.settings).unwrap(), before);
                    state = fixture.click("Next Choices");
                    assert_eq!(
                        state
                            .options
                            .iter()
                            .map(|(index, _)| *index)
                            .collect::<Vec<_>>(),
                        last_page_indices
                    );
                }
                fixture.key(egui::Key::Escape);
                assert!(!egui::Popup::is_any_open(&fixture.ctx));
                assert_eq!(serde_json::to_value(&fixture.settings).unwrap(), before);
                state = fixture.click(trigger);
                for _ in 0..20 {
                    if state
                        .options
                        .last()
                        .is_some_and(|(index, _)| *index == count - 1)
                    {
                        break;
                    }
                    state = fixture.click("Next Choices");
                }
                let last_id = state
                    .option_ids
                    .iter()
                    .find(|(index, _)| *index == count - 1)
                    .expect("Actual last option ID")
                    .1;
                let mut keyboard_reached = false;
                for _ in 0..40 {
                    fixture.key(egui::Key::Tab);
                    if fixture.ctx.memory(|memory| memory.focused()) == Some(last_id) {
                        keyboard_reached = true;
                        break;
                    }
                }
                assert!(keyboard_reached, "Last option must be reachable with Tab");
                fixture.key(egui::Key::Enter);
                match kind {
                    ChoiceKind::Preset => {
                        assert_eq!(fixture.settings.default_preset, Preset::Custom)
                    }
                    ChoiceKind::Browser => {
                        assert_eq!(fixture.settings.cookies_from_browser, "custom")
                    }
                    ChoiceKind::Section => assert_eq!(fixture.section, count - 1),
                }
                assert!(!egui::Popup::is_any_open(&fixture.ctx));
            }
        }
    }
}

#[test]
fn everyday_view_hides_power_controls_but_keeps_custom_formats_and_tool_paths() {
    let settings = settings_fixture();
    for tab in [0, 1, 3] {
        let everyday = visible_flat_rows(tab, &settings, false);
        let advanced = flat_rows(tab, &settings);
        assert!(!everyday.is_empty() && everyday.len() < advanced.len());
        assert!(everyday.iter().all(|row| advanced.contains(row)));
    }
    let general = visible_flat_rows(0, &settings, false);
    for row in [
        "monitor",
        "action",
        "startup",
        "notify-complete",
        "notify-error",
    ] {
        assert!(general.iter().any(|(_, value)| *value == row));
    }
    let advanced = flat_rows(0, &settings);
    for row in ["tray", "close"] {
        assert!(!general.iter().any(|(_, value)| *value == row));
        assert!(advanced.iter().any(|(_, value)| *value == row));
    }
    assert!(!general.iter().any(|(_, value)| *value == "dock"));
    assert_eq!(
        advanced.iter().any(|(_, value)| *value == "dock"),
        cfg!(windows),
        "Docking belongs in Advanced Settings on Windows only"
    );
    let download_rows = visible_flat_rows(1, &settings, false);
    for row in ["folder", "preset", "format", "container", "subtitles"] {
        assert!(download_rows.iter().any(|(_, value)| *value == row));
    }
    for row in [
        "extra",
        "cookies",
        "hook",
        "rate",
        "audio-quality",
        "languages",
        "playlists",
    ] {
        assert!(!download_rows.iter().any(|(_, value)| *value == row));
        assert!(flat_rows(1, &settings)
            .iter()
            .any(|(_, value)| *value == row));
    }
    assert_eq!(visible_sections(3, &settings, false), vec![0, 1]);
    let tools = visible_flat_rows(3, &settings, false);
    for row in [
        "ytdlp-install",
        "ytdlp-clear",
        "ffmpeg-install",
        "ffmpeg-clear",
    ] {
        assert!(tools.iter().any(|(_, value)| *value == row));
    }
    assert!(visible_sections(2, &settings, false).is_empty());
    assert_eq!(visible_sections(2, &settings, true).len(), 7);
}

#[test]
fn default_tool_paths_fit_together_without_invisible_clear_rows() {
    let size = egui::vec2(600.0, 640.0);
    let mut fixture = PolishFixture::new();
    set_advanced_mode(&fixture.ctx, false);
    fixture.tab = 3;
    fixture.settings.ytdlp_path.clear();
    fixture.settings.ffmpeg_path.clear();
    fixture.draw(size, Vec::new(), 0);
    let frame = fixture.draw(size, Vec::new(), 0);
    assert!(frame.names.iter().all(|(name, _)| name != "Jump to"));
    assert!(
        frame
            .names
            .iter()
            .all(|(name, _)| !name.starts_with("Page ")),
        "a single Settings page needs no pager"
    );
    assert!(frame
        .names
        .iter()
        .any(|(name, _)| name == "Copy custom yt-dlp path"));
    assert!(frame
        .names
        .iter()
        .any(|(name, _)| name == "Copy custom ffmpeg path"));
    let automatic: Vec<_> = frame
        .names
        .iter()
        .filter(|(name, _)| name == "Automatic (no custom path)")
        .map(|(_, rect)| rect.center().y)
        .collect();
    assert!(
        automatic
            .iter()
            .any(|first| automatic.iter().any(|second| (first - second).abs() > 1.0)),
        "both tool paths should show automatic selection: {automatic:?}"
    );
    assert!(!frame
        .names
        .iter()
        .any(|(name, _)| name.starts_with("Clear custom ")));
}

#[test]
fn clearing_one_custom_tool_path_preserves_the_other() {
    let size = egui::vec2(900.0, 900.0);
    let mut fixture = PolishFixture::new();
    set_advanced_mode(&fixture.ctx, false);
    fixture.tab = 3;
    let ffmpeg = fixture.settings.ffmpeg_path.clone();
    fixture.draw(size, Vec::new(), 0);
    fixture.draw(size, Vec::new(), 0);
    fixture.click(size, "Clear custom yt-dlp path", 0);
    let frame = fixture.draw(size, Vec::new(), 0);
    assert!(fixture.settings.ytdlp_path.as_os_str().is_empty());
    assert_eq!(fixture.settings.ffmpeg_path, ffmpeg);
    assert!(!frame
        .names
        .iter()
        .any(|(name, _)| name == "Clear custom yt-dlp path"));
    assert!(frame
        .names
        .iter()
        .any(|(name, _)| name == "Clear custom ffmpeg path"));
}

#[test]
fn adding_one_tool_override_keeps_focus_on_the_other_tool() {
    for size in [egui::vec2(600.0, 640.0), egui::vec2(480.0, 420.0)] {
        for advanced in [false, true] {
            let mut fixture = PolishFixture::new();
            set_advanced_mode(&fixture.ctx, advanced);
            fixture.tab = 3;
            fixture.settings.ytdlp_path.clear();
            fixture.anchors[3] = visible_flat_rows(3, &fixture.settings, advanced)
                .iter()
                .position(|(_, row)| *row == "ffmpeg-path")
                .unwrap();
            fixture.draw(size, Vec::new(), 0);
            let frame = fixture.draw(size, Vec::new(), 0);
            let copy = frame
                .names
                .iter()
                .find(|(name, _)| name == "Copy custom ffmpeg path")
                .expect("initial ffmpeg path copy control")
                .1;
            let mut reached_copy = false;
            for _ in 0..32 {
                fixture.draw(
                    size,
                    vec![egui::Event::Key {
                        key: egui::Key::Tab,
                        physical_key: None,
                        pressed: true,
                        repeat: false,
                        modifiers: egui::Modifiers::NONE,
                    }],
                    0,
                );
                let focused = fixture
                    .ctx
                    .memory(|memory| memory.focused())
                    .and_then(|id| fixture.ctx.read_response(id));
                if focused.is_some_and(|response| copy.contains(response.rect.center())) {
                    reached_copy = true;
                    break;
                }
            }
            assert!(
                reached_copy,
                "could not focus ffmpeg copy at {size:?}, advanced={advanced}"
            );
            let focus = fixture.ctx.memory(|memory| memory.focused());
            let ffmpeg = fixture.settings.ffmpeg_path.clone();
            fixture.settings.ytdlp_path = "C:/fixtures/new-yt-dlp.exe".into();
            let frame = fixture.draw(size, Vec::new(), 0);
            let rect = frame
                .names
                .iter()
                .find(|(name, _)| name == "Copy custom ffmpeg path")
                .expect("focused ffmpeg control must stay on the visible page")
                .1;
            assert_eq!(fixture.ctx.memory(|memory| memory.focused()), focus);
            assert!(frame.chrome.inner.expand(0.5).contains_rect(rect));
            assert_eq!(fixture.settings.ffmpeg_path, ffmpeg);
        }
    }
}

#[test]
fn actual_mode_switches_preserve_preferences_and_all_rule_drafts() {
    for size in [egui::vec2(600.0, 640.0), egui::vec2(480.0, 420.0)] {
        for progress in 0..=2 {
            let mut fixture = PolishFixture::new();
            set_advanced_mode(&fixture.ctx, false);
            let before = serde_json::to_value(&fixture.settings).unwrap();
            let drafts = fixture.drafts.clone();
            fixture.draw(size, Vec::new(), progress);
            let initial = fixture.draw(size, Vec::new(), progress);
            assert!(initial.names.iter().any(|(name, _)| name == "Advanced"));
            assert!(initial.names.iter().any(|(name, _)| name == "Everyday"));
            assert!(initial.names.iter().any(|(name, _)| name == "Rules"));
            assert!(initial.names.iter().all(|(name, _)| name != "Jump to"));
            fixture.click(size, "Advanced", progress);
            assert!(advanced_mode(&fixture.ctx));
            fixture.draw(size, Vec::new(), progress);
            fixture.click(size, "Rules", progress);
            assert_eq!(fixture.tab, 2);
            assert_eq!(fixture.drafts, drafts);
            fixture.click(size, "Everyday", progress);
            assert!(!advanced_mode(&fixture.ctx));
            assert_eq!(fixture.tab, 0, "Rules is not a simple-view tab");
            assert_eq!(serde_json::to_value(&fixture.settings).unwrap(), before);
            assert_eq!(fixture.drafts, drafts);
        }
    }
}

#[test]
fn rules_can_be_opened_directly_from_everyday_without_editing_preferences() {
    let size = egui::vec2(480.0, 420.0);
    let mut fixture = PolishFixture::new();
    set_advanced_mode(&fixture.ctx, false);
    let before = serde_json::to_value(&fixture.settings).unwrap();
    fixture.draw(size, Vec::new(), 0);
    fixture.click(size, "Rules", 0);
    assert!(advanced_mode(&fixture.ctx));
    assert_eq!(fixture.tab, 2);
    fixture.draw(size, Vec::new(), 0);
    for index in 1..SECTIONS[2].len() {
        fixture.click(size, "Next rule group", 0);
        assert_eq!(fixture.sections[2], index);
    }
    for index in (0..SECTIONS[2].len() - 1).rev() {
        fixture.click(size, "Previous rule group", 0);
        assert_eq!(fixture.sections[2], index);
    }
    assert_eq!(serde_json::to_value(&fixture.settings).unwrap(), before);
}

#[test]
fn everyday_pages_fit_default_and_minimum_sizes_during_tool_operations() {
    for size in [egui::vec2(600.0, 640.0), egui::vec2(480.0, 420.0)] {
        for progress in [0, 2] {
            for tab in [0, 1, 3] {
                let seed = settings_fixture();
                for anchor in 0..visible_flat_rows(tab, &seed, false).len() {
                    let mut fixture = PolishFixture::new();
                    set_advanced_mode(&fixture.ctx, false);
                    fixture.tab = tab;
                    fixture.anchors[tab] = anchor;
                    let before = serde_json::to_value(&fixture.settings).unwrap();
                    let drafts = fixture.drafts.clone();
                    fixture.draw(size, Vec::new(), progress);
                    let frame = fixture.draw(size, Vec::new(), progress);
                    assert!(frame.available.expand(0.5).contains_rect(frame.bounds),
                        "size={size:?} progress={progress} tab={tab} anchor={anchor} bounds={:?} available={:?}", frame.bounds, frame.available);
                    assert!(frame.chrome.card.bottom() <= frame.chrome.footer.top());
                    assert_eq!(serde_json::to_value(&fixture.settings).unwrap(), before);
                    assert_eq!(fixture.drafts, drafts);
                }
            }
        }
    }
}

#[test]
fn missing_tool_shortcut_targets_the_correct_section_in_both_modes() {
    for advanced in [false, true] {
        for family in [ToolFamily::YtDlp, ToolFamily::FFmpeg] {
            for size in [egui::vec2(600.0, 640.0), egui::vec2(480.0, 420.0)] {
                let mut fixture = PolishFixture::new();
                set_advanced_mode(&fixture.ctx, advanced);
                let before = serde_json::to_value(&fixture.settings).unwrap();
                let drafts = fixture.drafts.clone();
                select_tool(
                    &fixture.ctx,
                    &mut fixture.tab,
                    &mut fixture.sections,
                    &mut fixture.anchors,
                    &fixture.settings,
                    family,
                );
                let section = if family == ToolFamily::YtDlp { 0 } else { 1 };
                assert_eq!(fixture.tab, 3);
                assert_eq!(fixture.sections[3], section);
                assert_eq!(
                    visible_flat_rows(3, &fixture.settings, advanced)[fixture.anchors[3]].0,
                    section
                );
                fixture.draw(size, Vec::new(), 0);
                let frame = fixture.draw(size, Vec::new(), 0);
                assert_eq!(fixture.sections[3], section);
                let expected = if family == ToolFamily::YtDlp {
                    "yt-dlp is required"
                } else {
                    "custom ffmpeg path is missing"
                };
                assert!(
                    frame.names.iter().any(|(name, _)| name.contains(expected)),
                    "Missing {expected:?} for {family:?} at {size:?}: {:?}",
                    frame.names
                );
                assert_eq!(serde_json::to_value(&fixture.settings).unwrap(), before);
                assert_eq!(fixture.drafts, drafts);
            }
        }
    }
}

#[test]
fn setup_shortcut_overrides_a_previously_focused_tool_row() {
    for size in [
        egui::vec2(480.0, 420.0),
        egui::vec2(600.0, 640.0),
        egui::vec2(900.0, 900.0),
    ] {
        for advanced in [false, true] {
            let mut fixture = PolishFixture::new();
            set_advanced_mode(&fixture.ctx, advanced);
            fixture.tab = 3;
            fixture.draw(size, Vec::new(), 0);
            let frame = fixture.draw(size, Vec::new(), 0);
            let copy = frame
                .names
                .iter()
                .find(|(name, _)| name == "Copy custom yt-dlp path")
                .expect("yt-dlp path copy control")
                .1;
            let mut focused_copy = false;
            for _ in 0..24 {
                fixture.draw(
                    size,
                    vec![egui::Event::Key {
                        key: egui::Key::Tab,
                        physical_key: None,
                        pressed: true,
                        repeat: false,
                        modifiers: egui::Modifiers::NONE,
                    }],
                    0,
                );
                let focused = fixture
                    .ctx
                    .memory(|memory| memory.focused())
                    .and_then(|id| fixture.ctx.read_response(id));
                if focused.is_some_and(|response| copy.contains(response.rect.center())) {
                    focused_copy = true;
                    break;
                }
            }
            assert!(
                focused_copy,
                "The earlier yt-dlp row must actually have focus (size={size:?}, advanced={advanced})"
            );
            select_tool(
                &fixture.ctx,
                &mut fixture.tab,
                &mut fixture.sections,
                &mut fixture.anchors,
                &fixture.settings,
                ToolFamily::FFmpeg,
            );
            fixture.draw(size, Vec::new(), 0);
            let frame = fixture.draw(size, Vec::new(), 0);
            assert_eq!(fixture.sections[3], 1, "size={size:?}, advanced={advanced}");
            assert!(frame
                .names
                .iter()
                .any(|(name, _)| name.contains("custom ffmpeg path is missing")));
            let tools_tab = frame
                .names
                .iter()
                .find(|(name, _)| name == "Tools")
                .expect("Tools navigation tab")
                .1;
            let focused = fixture
                .ctx
                .memory(|memory| memory.focused())
                .and_then(|id| fixture.ctx.read_response(id))
                .expect("setup leaves keyboard focus on a control");
            assert!(tools_tab.contains(focused.rect.center()));
        }
    }
}

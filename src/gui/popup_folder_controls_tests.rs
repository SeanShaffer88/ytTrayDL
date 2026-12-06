//! Exercise the production row with a fake folder picker and headless egui.
use super::*;

#[derive(Debug)]
struct Node {
    label: String,
    role: String,
    rect: egui::Rect,
    toggled: String,
}

#[derive(Debug)]
struct Frame {
    nodes: Vec<Node>,
    available: egui::Rect,
    row: egui::Rect,
    interacted: bool,
}

impl Frame {
    fn node(&self, label: &str, role: &str) -> &Node {
        self.nodes
            .iter()
            .find(|node| node.label == label && node.role == role)
            .unwrap_or_else(|| panic!("Missing {role} {label}: {:?}", self.nodes))
    }

    fn has_checkbox(&self) -> bool {
        self.nodes
            .iter()
            .any(|node| node.label == "Set as Default" && node.role == "CheckBox")
    }
}

struct Harness {
    ctx: egui::Context,
    choice: DownloadFolderChoice,
    default: PathBuf,
    next_pick: Option<PathBuf>,
    picker_starts: Vec<PathBuf>,
}

impl Harness {
    fn new(dpi: f32) -> Self {
        let ctx = egui::Context::default();
        crate::gui::apply_theme(&ctx);
        ctx.set_pixels_per_point(dpi);
        ctx.enable_accesskit();
        Self {
            ctx,
            choice: DownloadFolderChoice::default(),
            default: PathBuf::from("fixtures/default"),
            next_pick: None,
            picker_starts: Vec::new(),
        }
    }

    fn draw(&mut self, events: Vec<egui::Event>) -> Frame {
        let mut available = egui::Rect::NOTHING;
        let mut row = egui::Rect::NOTHING;
        let mut interacted = false;
        let output = self.ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(430.0, 80.0),
                )),
                events,
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    available = ui.available_rect_before_wrap();
                    row = ui
                        .scope(|ui| {
                            interacted = show(ui, &mut self.choice, &self.default, |start| {
                                self.picker_starts.push(start.to_path_buf());
                                self.next_pick.take()
                            });
                        })
                        .response
                        .rect;
                });
            },
        );
        let nodes = output
            .platform_output
            .accesskit_update
            .unwrap()
            .nodes
            .into_iter()
            .filter_map(|(_, node)| {
                let label = node.label().or_else(|| node.value())?.to_owned();
                let bounds = node.bounds()?;
                Some(Node {
                    label,
                    role: format!("{:?}", node.role()),
                    rect: egui::Rect::from_min_max(
                        egui::pos2(bounds.x0 as f32, bounds.y0 as f32),
                        egui::pos2(bounds.x1 as f32, bounds.y1 as f32),
                    ),
                    toggled: format!("{:?}", node.toggled()),
                })
            })
            .collect();
        Frame {
            nodes,
            available,
            row,
            interacted,
        }
    }

    fn snapshot(&mut self) -> Frame {
        self.draw(Vec::new());
        self.draw(Vec::new())
    }

    fn click(&mut self, label: &str, role: &str) -> Frame {
        let pos = self.snapshot().node(label, role).rect.center();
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
        }])
    }

    fn key(&mut self, key: egui::Key) -> Frame {
        self.draw(vec![egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }])
    }
}

#[test]
fn selecting_a_folder_reveals_an_unchecked_accessible_checkbox_beside_change() {
    let mut h = Harness::new(1.0);
    let initial = h.snapshot();
    assert!(!initial.has_checkbox());
    initial.node("Change…", "Button");

    let selected = PathBuf::from("fixtures/alternate");
    h.next_pick = Some(selected.clone());
    assert!(h.click("Change…", "Button").interacted);
    assert_eq!(h.picker_starts, [h.default.clone()]);
    assert_eq!(h.choice.selected(), Some(selected.as_path()));
    let row = h.snapshot();
    let change = row.node("Change…", "Button").rect;
    let checkbox = row.node("Set as Default", "CheckBox");
    assert_eq!(checkbox.toggled, "Some(False)");
    assert!(change.right() <= checkbox.rect.left());
    assert!(change.intersects(checkbox.rect.expand2(egui::vec2(10.0, 0.0))));
    assert!(!h.choice.set_as_default_requested());

    assert!(h.click("Set as Default", "CheckBox").interacted);
    assert!(h.choice.set_as_default_requested());
    assert_eq!(
        h.snapshot().node("Set as Default", "CheckBox").toggled,
        "Some(True)"
    );
    assert!(h.click("Set as Default", "CheckBox").interacted);
    assert!(!h.choice.set_as_default_requested());
    assert_eq!(h.default, PathBuf::from("fixtures/default"));
}

#[test]
fn cancelled_picker_keeps_selection_but_a_new_folder_or_reset_clears_opt_in() {
    let mut h = Harness::new(1.0);
    let first = PathBuf::from("fixtures/first");
    h.next_pick = Some(first.clone());
    h.click("Change…", "Button");
    h.click("Set as Default", "CheckBox");
    assert!(h.choice.set_as_default_requested());

    h.next_pick = None; // native picker was cancelled
    h.click("Change…", "Button");
    assert_eq!(h.choice.selected(), Some(first.as_path()));
    assert!(h.choice.set_as_default_requested());
    assert_eq!(h.picker_starts.last(), Some(&first));

    let second = PathBuf::from("fixtures/second");
    h.next_pick = Some(second.clone());
    h.click("Change…", "Button");
    assert_eq!(h.choice.selected(), Some(second.as_path()));
    assert!(!h.choice.set_as_default_requested());
    h.click("Set as Default", "CheckBox");
    h.click("Reset", "Button");
    assert_eq!(h.choice.selected(), None);
    assert!(!h.choice.set_as_default_requested());
    assert!(!h.snapshot().has_checkbox());
    assert_eq!(h.default, PathBuf::from("fixtures/default"));
}

#[test]
fn choosing_the_existing_default_or_an_external_change_hides_and_clears_checkbox() {
    let mut h = Harness::new(1.0);
    h.next_pick = Some(h.default.clone());
    h.click("Change…", "Button");
    assert!(!h.snapshot().has_checkbox());

    let other = PathBuf::from("fixtures/other");
    h.next_pick = Some(other.clone());
    h.click("Change…", "Button");
    h.click("Set as Default", "CheckBox");
    h.default = other;
    assert!(!h.snapshot().has_checkbox());
    assert!(!h.choice.set_as_default_requested());
    h.default = PathBuf::from("fixtures/third");
    assert!(h.snapshot().has_checkbox());
    assert!(!h.choice.set_as_default_requested());
}

#[test]
fn long_folder_names_keep_all_actions_on_the_popup_row_at_common_scales() {
    for dpi in [1.0, 1.25, 1.5, 2.0] {
        let mut h = Harness::new(dpi);
        h.choice.choose(
            Some(PathBuf::from(format!(
                "fixtures/{}",
                "Long café folder ".repeat(18)
            ))),
            &h.default,
        );
        let frame = h.snapshot();
        let reset = frame.node("Reset", "Button").rect;
        let change = frame.node("Change…", "Button").rect;
        let checkbox = frame.node("Set as Default", "CheckBox").rect;
        for rect in [reset, change, checkbox] {
            assert!(
                frame.available.contains_rect(rect),
                "clipped at scale {dpi}: {frame:?}"
            );
            assert!(
                frame.row.contains_rect(rect),
                "outside row at scale {dpi}: {frame:?}"
            );
        }
        assert!(reset.right() <= change.left());
        assert!(change.right() <= checkbox.left());
        assert!((checkbox.center().y - change.center().y).abs() < 1.0);
        assert!(
            frame.row.height() <= 26.0,
            "wrapped at scale {dpi}: {frame:?}"
        );
    }
}

#[test]
fn checkbox_is_keyboard_focusable_and_space_toggles_it() {
    let mut h = Harness::new(1.0);
    h.choice
        .choose(Some(PathBuf::from("fixtures/other")), &h.default);
    let checkbox = h.snapshot().node("Set as Default", "CheckBox").rect;
    let mut reached = false;
    for _ in 0..6 {
        h.key(egui::Key::Tab);
        let focused = h
            .ctx
            .memory(|memory| memory.focused())
            .and_then(|id| h.ctx.read_response(id));
        if focused.is_some_and(|response| checkbox.contains(response.rect.center())) {
            reached = true;
            break;
        }
    }
    assert!(reached, "keyboard focus did not reach Set as Default");
    assert!(h.key(egui::Key::Space).interacted);
    assert!(h.choice.set_as_default_requested());
    assert_eq!(h.default, PathBuf::from("fixtures/default"));
}

//! Browser tree: body count, rename, colour, hide, and selection (1.x `#tree` / `#browser-count`).

use egui::{Color32, Context, RichText, Ui};

use crate::engine_link::{BodyView, Command, ParamView, PlaneView, SketchView};
use crate::icons;
use crate::theme::Tokens;
use crate::ui::UiEvent;

/// The swatch colour of the body at `index`: exactly what the viewport draws for it. That is the
/// user's colour, else the feature's (`BodyView.color` carries whichever the engine resolved), else
/// the default body colour for that position; a body that isn't watertight is drawn `NOT_SOLID` pink.
pub fn swatch_rgb(b: &BodyView, index: usize) -> [u8; 3] {
    crate::viewport::body_color(b, index)
}

/// 1.x's `num()` (app.js:33): rounded to three decimals, no trailing zeros.
pub fn fmt_num(v: f64) -> String {
    format!("{}", (v * 1000.0).round() / 1000.0)
}

/// The text of a Parameters row in the tree: `dx = 5`, or `dx = ?` when the value has an error.
pub fn param_row_text(q: &ParamView) -> String {
    match (&q.error, q.value) {
        (Some(_), _) | (None, None) => format!("{} = ?", q.name),
        (None, Some(v)) => format!("{} = {}", q.name, fmt_num(v)),
    }
}

/// Local UI state for rename and colour pickers.
#[derive(Clone, Debug, Default)]
pub struct Browser {
    rename_id: Option<String>,
    rename_text: String,
    colour_id: Option<String>,
    colour: [u8; 3],
    /// Toggled by the Origin eye; app turns base planes on/off in the viewport (`app.js:2435`).
    pub origin_toggle: Option<bool>,
    /// Clicking the Parameters folder (app opens the params panel).
    pub open_params: bool,
    /// Narrow windows only: the browser drawer is open (1.x `html.browser-open`). Starts closed;
    /// it keeps its value if the window is widened and narrowed again, as in 1.x.
    pub drawer_open: bool,
    /// The folders that are folded shut, by title ("Bodies", "Sketches"...).
    pub closed: std::collections::BTreeSet<&'static str>,
    /// The panel hides itself down to its title until the pointer is over it (the pin is out).
    pub unpinned: bool,
    /// The pin was clicked this frame: the app saves the new choice.
    pub pin_changed: bool,
    /// Where the panel was drawn last frame, to tell whether the pointer is over it.
    last_rect: Option<egui::Rect>,
    /// Unpinned and the pointer is elsewhere: only the title shows.
    tucked: bool,
}

/// The pointer has to be this close to the hidden panel's title to bring it out, and may stray
/// this far from the open panel before it hides again.
const UNPIN_MARGIN: f32 = 8.0;

/// The arrow in front of a folder's title: a click folds the folder shut or opens it again.
fn fold_btn(ui: &mut Ui, tokens: &Tokens, closed: &mut std::collections::BTreeSet<&'static str>, title: &'static str) {
    let open = !closed.contains(title);
    let (r, resp) = ui.allocate_exact_size(egui::vec2(14.0, 14.0), egui::Sense::click());
    resp.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::Role::Button,
            true,
            format!("{} {title}", if open { "Collapse" } else { "Expand" }),
        )
    });
    let c = r.center();
    let col = if resp.hovered() { tokens.text } else { tokens.muted };
    let pts = if open {
        vec![
            c + egui::vec2(-3.5, -2.0),
            c + egui::vec2(3.5, -2.0),
            c + egui::vec2(0.0, 2.5),
        ]
    } else {
        vec![
            c + egui::vec2(-2.0, -3.5),
            c + egui::vec2(2.5, 0.0),
            c + egui::vec2(-2.0, 3.5),
        ]
    };
    ui.painter()
        .add(egui::Shape::convex_polygon(pts, col, egui::Stroke::NONE));
    if resp.clicked() {
        if open {
            closed.insert(title);
        } else {
            closed.remove(title);
        }
    }
}

/// The pin at the right of the panel's title: in, the panel stays; out, it hides down to its
/// title until the pointer comes back.
fn pin_btn(ui: &mut Ui, tokens: &Tokens, state: &mut Browser) {
    let (r, resp) = ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::click());
    let tip = if state.unpinned {
        "Pin the Model Tree so it stays open"
    } else {
        "Unpin the Model Tree: it hides until you point at it"
    };
    resp.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::Role::Button,
            true,
            if state.unpinned {
                "Pin Model Tree"
            } else {
                "Unpin Model Tree"
            },
        )
    });
    let col = if resp.hovered() { tokens.text } else { tokens.muted };
    let c = r.center();
    let p = ui.painter();
    let stroke = egui::Stroke::new(1.3, col);
    if state.unpinned {
        // lying on its side: not holding anything
        p.line_segment([c + egui::vec2(-5.0, 0.0), c + egui::vec2(-1.0, 0.0)], stroke);
        p.line_segment([c + egui::vec2(-1.0, -3.5), c + egui::vec2(-1.0, 3.5)], stroke);
        p.rect_stroke(
            egui::Rect::from_min_max(c + egui::vec2(-1.0, -2.0), c + egui::vec2(4.5, 2.0)),
            0.0,
            stroke,
            egui::StrokeKind::Middle,
        );
    } else {
        // upright, pushed in
        p.rect_filled(
            egui::Rect::from_min_max(c + egui::vec2(-2.0, -5.0), c + egui::vec2(2.0, 0.5)),
            0.0,
            col,
        );
        p.line_segment([c + egui::vec2(-3.5, 0.5), c + egui::vec2(3.5, 0.5)], stroke);
        p.line_segment([c + egui::vec2(0.0, 0.5), c + egui::vec2(0.0, 5.0)], stroke);
    }
    if resp.clone().on_hover_text(tip).clicked() {
        state.unpinned = !state.unpinned;
        state.pin_changed = true;
    }
}

impl Browser {
    /// How many rows of the folder `title` to draw: all of them, or none when it is folded shut.
    fn rows(&self, title: &'static str) -> usize {
        if self.closed.contains(title) { 0 } else { usize::MAX }
    }

    /// The pin was clicked since the last call: `Some(pinned now)`.
    pub fn take_pin_change(&mut self) -> Option<bool> {
        std::mem::take(&mut self.pin_changed).then_some(!self.unpinned)
    }

    pub fn with_rename(id: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            rename_id: Some(id.into()),
            rename_text: text.into(),
            ..Default::default()
        }
    }

    /// The Rename or Colour window is open.
    pub fn is_editing(&self) -> bool {
        self.rename_id.is_some() || self.colour_id.is_some()
    }

    /// The Rename window for a body (the body menu's Rename…).
    pub fn begin_rename(&mut self, id: &str, name: &str) {
        self.rename_id = Some(id.to_owned());
        self.rename_text = name.to_owned();
    }

    /// The Colour window for a body (the body menu's Colour…).
    pub fn begin_colour(&mut self, id: &str, rgb: [u8; 3]) {
        self.colour_id = Some(id.to_owned());
        self.colour = rgb;
    }

    pub fn take_origin_toggle(&mut self) -> Option<bool> {
        self.origin_toggle.take()
    }

    pub fn take_open_params(&mut self) -> bool {
        std::mem::take(&mut self.open_params)
    }
}

/// What to draw this frame.
pub struct BrowserView<'a> {
    pub doc_name: &'a str,
    pub bodies: &'a [BodyView],
    pub selection: &'a [String],
    pub origin_visible: bool,
    pub planes: &'a [PlaneView],
    pub sketches: &'a [SketchView],
    /// The project's steps. The ones that are not a sketch or a plane (those have their own
    /// folders) are listed under Features.
    pub steps: &'a [crate::engine_link::TimelineItem],
    /// The sketch or plane that is selected (the app's selected step), drawn as a selected row.
    pub selected_step: Option<&'a str>,
    /// Listed under the Parameters folder, always expanded (1.x `renderTree`).
    pub params: &'a [ParamView],
}

fn fmt_triangles(n: usize) -> String {
    if n >= 1_000_000 {
        format!("{:.1}M", n as f64 / 1_000_000.0)
    } else if n >= 1_000 {
        format!("{}k", (n as f64 / 1_000.0).round() as u32)
    } else {
        n.to_string()
    }
}

/// `.panel-title` and `.tnode.folder` are `font-weight: 600`. egui's `strong()` only
/// changes the colour, so the weight is the bold family (Selawik Bold stands in for Semibold).
fn bold(text: impl Into<String>, color: Color32, size: f32) -> RichText {
    RichText::new(text)
        .color(color)
        .size(size)
        .font(egui::FontId::new(size, egui::FontFamily::Name("bold".into())))
}

/// `.tnode .nm { flex: 1 }` pushes `.tag` to the right, 8 px in from the row's edge.
fn row_tag(ui: &mut Ui, text: &str, color: Color32, bad: bool) {
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.add_space(8.0);
        let label = if bad {
            bold(text, color, 10.5)
        } else {
            RichText::new(text).color(color).size(10.5)
        };
        ui.label(label);
    });
}

fn eye_btn(
    ui: &mut Ui,
    ctx: &Context,
    tokens: &Tokens,
    salt: &str,
    hidden: bool,
    tip_show: &str,
    tip_hide: &str,
) -> egui::Response {
    let eye_name = if hidden { "eye_off" } else { "eye" };
    let tip = if hidden { tip_show } else { tip_hide };
    // `push_id(..).response` is the scope's own hover-only response; the button is `.inner`.
    let response = ui
        .push_id(salt, |ui| {
            ui.add(egui::Button::image(icons::icon(ctx, eye_name, 15.0, tokens.muted)).frame(false))
        })
        .inner;
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tip));
    response.on_hover_text(tip)
}

/// A click on a whole tree row (spec 2.12): read from the pointer, so the row takes clicks on its
/// empty side while the buttons inside it (eye, swatch, name) keep their own.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct RowPick {
    /// Where the pointer was released, when a row click ended there.
    at: Option<egui::Pos2>,
    click: bool,
    double: bool,
    secondary: bool,
}

/// Reads this frame's clicks in `row` (the row's rect), ignoring any that land on `buttons`.
fn row_pick(ui: &Ui, row: egui::Rect, buttons: &[egui::Rect]) -> RowPick {
    let (click, double, secondary, at) = ui.input(|i| {
        (
            i.pointer.button_clicked(egui::PointerButton::Primary),
            i.pointer.button_double_clicked(egui::PointerButton::Primary),
            i.pointer.button_clicked(egui::PointerButton::Secondary),
            i.pointer.interact_pos(),
        )
    });
    let on_row = |p: egui::Pos2| row.contains(p) && !buttons.iter().any(|b| b.contains(p));
    match at.filter(|p| on_row(*p)) {
        Some(p) if click || double || secondary => RowPick {
            at: Some(p),
            click,
            double,
            secondary,
        },
        _ => RowPick::default(),
    }
}

fn body_row(
    ui: &mut Ui,
    ctx: &Context,
    tokens: &Tokens,
    state: &mut Browser,
    b: &BodyView,
    selected: bool,
    index: usize,
    selection: &[String],
    commands: &mut Vec<Command>,
    events: &mut Vec<UiEvent>,
) {
    let indent = 8.0 + 14.0 * 2.0;
    let solid = b.solid;
    // `.tnode.selected` paints the whole row, not a chip behind the name.
    let width = ui.available_width();
    let (row, name, buttons) = egui::Frame::new()
        .fill(if selected { tokens.sel } else { Color32::TRANSPARENT })
        .show(ui, |ui| {
            ui.set_width(width);
            ui.spacing_mut().button_padding = egui::vec2(0.0, 0.0);
            let mut buttons: Vec<egui::Rect> = Vec::new();
            let hz = ui.horizontal(|ui| {
                ui.set_min_width(width);
                // padding-left is the indent; the 6 px is `.tnode { gap: 6px }` before the eye
                ui.spacing_mut().item_spacing.x = 6.0;
                ui.add_space(if indent > 6.0 { indent - 6.0 } else { 0.0 });

                let (show_tip, hide_tip) = (format!("Show {}", b.name), format!("Hide {}", b.name));
                let eye = eye_btn(
                    ui,
                    ctx,
                    tokens,
                    &format!("browser_eye_{}", b.id),
                    b.hidden,
                    &show_tip,
                    &hide_tip,
                );
                buttons.push(eye.rect);
                if eye.clicked() {
                    commands.push(Command::BodyProps {
                        id: b.id.clone(),
                        name: None,
                        color: None,
                        hidden: Some(!b.hidden),
                    });
                }

                let rgb = swatch_rgb(b, index);
                let swatch = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
                let sw_resp = ui
                    .push_id(format!("browser_swatch_{}", b.id), |ui| {
                        // a flat 11 px square (app.css:236); the 3 px corner is the radius 1.x uses there
                        let (rect, resp) = ui.allocate_exact_size(egui::vec2(11.0, 11.0), egui::Sense::click());
                        ui.painter().rect_filled(rect, 3.0, swatch);
                        ui.painter().rect_stroke(
                            rect,
                            3.0,
                            egui::Stroke::new(1.0, Color32::from_black_alpha(64)), // rgba(0,0,0,.25), app.css:236
                            egui::StrokeKind::Inside,
                        );
                        resp
                    })
                    .inner
                    .on_hover_text("Colour");
                sw_resp.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::Role::Button, true, format!("Colour of {}", b.name))
                });
                buttons.push(sw_resp.rect);
                if sw_resp.clicked() {
                    state.colour_id = Some(b.id.clone());
                    state.colour = rgb;
                }

                let tag = if solid {
                    fmt_triangles(b.mesh.triangles.len() / 3)
                } else {
                    "needs repair".to_string()
                };
                let tag_colour = if solid { tokens.muted } else { tokens.warn };
                let response = ui
                    .push_id(format!("browser_body_{}", b.id), |ui| {
                        ui.add(
                            egui::Button::new(RichText::new(&b.name).color(if selected {
                                tokens.sel_text
                            } else {
                                tokens.text
                            }))
                            .fill(Color32::TRANSPARENT)
                            .stroke(egui::Stroke::NONE)
                            .frame(false),
                        )
                    })
                    .inner
                    .on_hover_text(&b.name);
                // 1.x `.tnode .tag` keeps `--muted`, and `.tag.bad` keeps `--warn`, on a selected row.
                row_tag(ui, &tag, tag_colour, !solid);
                response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &b.name));
                buttons.push(response.rect);
                response
            });
            (hz.response.rect, hz.inner, buttons)
        })
        .inner;
    // the whole row is the click target (spec 2.12): the empty side too; the eye, swatch and name keep their own
    let pick = row_pick(ui, row, &buttons);
    if name.clicked() || pick.click {
        let multi = ui.input(|i| i.modifiers.shift || i.modifiers.command || i.modifiers.ctrl);
        let next = if multi {
            if selection.contains(&b.id) {
                selection.iter().filter(|x| *x != &b.id).cloned().collect()
            } else {
                let mut v = selection.to_vec();
                v.push(b.id.clone());
                v
            }
        } else {
            vec![b.id.clone()]
        };
        events.push(UiEvent::Select(next));
    }
    if name.double_clicked() {
        state.rename_id = Some(b.id.clone());
        state.rename_text = b.name.clone();
    }
    // the menu is the app's (`app_bodymenu.rs`): the same rows as 1.x's body menu
    let menu_at = if pick.secondary {
        pick.at
    } else if name.secondary_clicked() {
        Some(name.interact_pointer_pos().unwrap_or_else(|| name.rect.left_bottom()))
    } else {
        None
    };
    if let Some(at) = menu_at {
        events.push(UiEvent::BodyMenu(b.id.clone(), at));
    }
}

/// A sketch or plane row: the eye, the name and a tag. The whole row is the click target, and a
/// selected row is painted like a selected body's. Returns the clicks on the row.
#[allow(clippy::too_many_arguments)]
fn step_row(
    ui: &mut Ui,
    ctx: &Context,
    tokens: &Tokens,
    width: f32,
    selected: bool,
    what: &str,
    id: &str,
    name: &str,
    hidden: bool,
    tag: Option<&str>,
    commands: &mut Vec<Command>,
) -> RowPick {
    let (row, eye) = egui::Frame::new()
        .fill(if selected { tokens.sel } else { Color32::TRANSPARENT })
        .show(ui, |ui| {
            ui.set_width(width);
            let hz = ui.horizontal(|ui| {
                ui.set_min_width(width);
                ui.add_space(8.0 + 14.0 * 2.0);
                let eye = eye_btn(
                    ui,
                    ctx,
                    tokens,
                    &format!("browser_eye_{what}_{id}"),
                    hidden,
                    &format!("Show {name}"),
                    &format!("Hide {name}"),
                );
                if eye.clicked() {
                    commands.push(Command::BodyProps {
                        id: id.to_owned(),
                        name: None,
                        color: None,
                        hidden: Some(!hidden),
                    });
                }
                ui.label(RichText::new(name).color(if selected { tokens.sel_text } else { tokens.text }));
                if let Some(tag) = tag {
                    row_tag(ui, tag, tokens.muted, false);
                }
                eye.rect
            });
            (hz.response.rect, hz.inner)
        })
        .inner;
    row_pick(ui, row, &[eye])
}

/// A feature row (an extrude, a sweep, a hole...): its name, red when the step failed and grey
/// when it is switched off or past the history marker. Returns the clicks on the row.
fn feature_row(
    ui: &mut Ui,
    tokens: &Tokens,
    width: f32,
    selected: bool,
    f: &crate::engine_link::TimelineItem,
) -> RowPick {
    let row = egui::Frame::new()
        .fill(if selected { tokens.sel } else { Color32::TRANSPARENT })
        .show(ui, |ui| {
            ui.set_width(width);
            ui.horizontal(|ui| {
                ui.set_min_width(width);
                ui.add_space(8.0 + 14.0 * 2.0);
                let colour = if f.error.is_some() {
                    tokens.danger
                } else if f.suppressed || !f.active {
                    tokens.muted
                } else if selected {
                    tokens.sel_text
                } else {
                    tokens.text
                };
                let r = ui.label(RichText::new(&f.label).color(colour));
                if let Some(e) = f.error.as_deref().or(f.warning.as_deref()) {
                    r.on_hover_text(e);
                }
                if f.suppressed {
                    row_tag(ui, "off", tokens.muted, false);
                }
            })
            .response
            .rect
        })
        .inner;
    row_pick(ui, row, &[])
}

/// Draw the browser panel; append commands and `UiEvent`s to the vectors.
pub fn show(
    ui: &mut Ui,
    ctx: &Context,
    tokens: &Tokens,
    state: &mut Browser,
    view: BrowserView<'_>,
    commands: &mut Vec<Command>,
    events: &mut Vec<UiEvent>,
) {
    let planes = view.planes;
    let sketches = view.sketches;
    let params = view.params;
    ui.horizontal(|ui| {
        ui.label(bold("Model Tree", tokens.strong, 12.0));
        let n = view.bodies.len();
        let count = if n == 0 {
            String::new()
        } else {
            format!("{n} bod{}", if n > 1 { "ies" } else { "y" })
        };
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            pin_btn(ui, tokens, state);
            ui.push_id("browser_count", |ui| {
                ui.label(RichText::new(count).color(tokens.muted).size(11.0))
            });
        });
    });
    if state.tucked {
        return;
    }
    ui.add_space(4.0);

    egui::ScrollArea::vertical().show(ui, |ui| {
        let row_w = ui.available_width();
        ui.horizontal(|ui| {
            ui.set_min_width(row_w);
            ui.add_space(8.0);
            ui.label(bold(view.doc_name, tokens.label, 12.0));
        });
        ui.horizontal(|ui| {
            ui.set_min_width(row_w);
            ui.add_space(8.0);
            if eye_btn(
                ui,
                ctx,
                tokens,
                "browser_eye_origin",
                !view.origin_visible,
                "Show origin planes",
                "Hide origin planes",
            )
            .clicked()
            {
                state.origin_toggle = Some(!view.origin_visible);
            }
            ui.label(bold("Origin", tokens.label, 12.0));
        });
        ui.horizontal(|ui| {
            ui.set_min_width(row_w);
            ui.add_space(8.0);
            fold_btn(ui, tokens, &mut state.closed, "Bodies");
            ui.label(bold("Bodies", tokens.label, 12.0));
            row_tag(ui, &view.bodies.len().to_string(), tokens.muted, false);
        });
        for (index, b) in view.bodies.iter().enumerate().take(state.rows("Bodies")) {
            let selected = view.selection.contains(&b.id);
            body_row(
                ui,
                ctx,
                tokens,
                state,
                b,
                selected,
                index,
                view.selection,
                commands,
                events,
            );
        }

        if !planes.is_empty() {
            ui.horizontal(|ui| {
                ui.set_min_width(row_w);
                ui.add_space(8.0);
                fold_btn(ui, tokens, &mut state.closed, "Planes");
                ui.label(bold("Planes", tokens.label, 12.0));
            });
            for p in planes.iter().take(state.rows("Planes")) {
                let selected = view.selected_step == Some(p.id.as_str());
                let pick = step_row(
                    ui, ctx, tokens, row_w, selected, "plane", &p.id, &p.name, !p.visible, None, commands,
                );
                if pick.secondary {
                    events.push(UiEvent::StepMenu(p.id.clone(), pick.at.unwrap_or_default()));
                } else if pick.double {
                    events.push(UiEvent::EditFeature(p.id.clone()));
                } else if pick.click {
                    events.push(UiEvent::SelectFeature(p.id.clone()));
                }
            }
        }

        if !params.is_empty() {
            ui.horizontal(|ui| {
                ui.set_min_width(row_w);
                ui.add_space(8.0);
                fold_btn(ui, tokens, &mut state.closed, "Parameters");
                let r = ui.add(egui::Label::new(bold("Parameters", tokens.label, 12.0)).sense(egui::Sense::click()));
                row_tag(ui, &params.len().to_string(), tokens.muted, false);
                if r.clicked() {
                    state.open_params = true;
                }
            });
            // always expanded, `name = value` (1.x lists them under the folder); a click opens the table
            for q in params.iter().take(state.rows("Parameters")) {
                ui.horizontal(|ui| {
                    ui.add_space(8.0 + 14.0 * 2.0);
                    let colour = if q.error.is_some() { tokens.danger } else { tokens.text };
                    let r = ui.push_id(format!("browser_param_{}", q.name), |ui| {
                        ui.add(
                            egui::Label::new(RichText::new(param_row_text(q)).color(colour))
                                .sense(egui::Sense::click()),
                        )
                    });
                    let tip = q.error.as_deref().unwrap_or(q.note.as_str());
                    let r = r.inner;
                    if !tip.is_empty() {
                        r.clone().on_hover_text(tip);
                    }
                    if r.clicked() {
                        state.open_params = true;
                    }
                });
            }
        }

        if !sketches.is_empty() {
            ui.horizontal(|ui| {
                ui.set_min_width(row_w);
                ui.add_space(8.0);
                fold_btn(ui, tokens, &mut state.closed, "Sketches");
                ui.label(bold("Sketches", tokens.label, 12.0));
            });
            for s in sketches.iter().take(state.rows("Sketches")) {
                // the whole row is the click target (spec 2.12): a click selects the sketch and
                // highlights it in the viewport, a double-click edits it; the eye keeps its own click
                let selected = view.selected_step == Some(s.id.as_str());
                // `<span class="tag">${k.entities.length}</span>`: how many shapes it holds
                let tag = s.outlines.len().to_string();
                let pick = step_row(
                    ui,
                    ctx,
                    tokens,
                    row_w,
                    selected,
                    "sketch",
                    &s.id,
                    &s.name,
                    s.hidden,
                    Some(&tag),
                    commands,
                );
                if pick.secondary {
                    events.push(UiEvent::StepMenu(s.id.clone(), pick.at.unwrap_or_default()));
                } else if pick.double {
                    events.push(UiEvent::EditFeature(s.id.clone()));
                } else if pick.click {
                    events.push(UiEvent::SelectSketch(s.id.clone()));
                }
            }
        }

        let features: Vec<&crate::engine_link::TimelineItem> = view
            .steps
            .iter()
            .filter(|f| f.kind != "sketch" && f.kind != "plane")
            .collect();
        if !features.is_empty() {
            ui.horizontal(|ui| {
                ui.add_space(8.0);
                fold_btn(ui, tokens, &mut state.closed, "Features");
                ui.label(bold("Features", tokens.label, 12.0));
            });
            for f in features.into_iter().take(state.rows("Features")) {
                // as a sketch row: a click selects the step, a double-click edits it, a right-click
                // opens its menu
                let selected = view.selected_step == Some(f.id.as_str());
                let pick = feature_row(ui, tokens, row_w, selected, f);
                if pick.secondary {
                    events.push(UiEvent::StepMenu(f.id.clone(), pick.at.unwrap_or_default()));
                } else if pick.double {
                    events.push(UiEvent::EditFeature(f.id.clone()));
                } else if pick.click {
                    events.push(UiEvent::SelectFeature(f.id.clone()));
                }
            }
        }
    });

    if let Some(id) = state.rename_id.clone() {
        let mut open = true;
        egui::Window::new("Rename body")
            .collapsible(false)
            .resizable(false)
            .open(&mut open)
            .show(ctx, |ui| {
                let te = ui.add(egui::TextEdit::singleline(&mut state.rename_text).desired_width(200.0));
                te.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, "Body name"));
                ui.horizontal(|ui| {
                    if ui.button("Cancel").clicked() {
                        state.rename_id = None;
                    }
                    if ui.button("OK").clicked() {
                        let name = state.rename_text.trim().to_string();
                        if !name.is_empty() {
                            commands.push(Command::BodyProps {
                                id: id.clone(),
                                name: Some(name),
                                color: None,
                                hidden: None,
                            });
                        }
                        state.rename_id = None;
                    }
                });
            });
        if !open {
            state.rename_id = None;
        }
    }

    if let Some(id) = state.colour_id.clone() {
        let mut srgb = state.colour;
        let mut keep = true;
        egui::Window::new("Colour")
            .collapsible(false)
            .resizable(false)
            .open(&mut keep)
            .show(ctx, |ui| {
                if ui.color_edit_button_srgb(&mut srgb).changed() {
                    state.colour = srgb;
                }
                ui.horizontal(|ui| {
                    if ui.button("Cancel").clicked() {
                        state.colour_id = None;
                    }
                    if ui.button("OK").clicked() {
                        let hex = format!("#{:02x}{:02x}{:02x}", srgb[0], srgb[1], srgb[2]);
                        commands.push(Command::BodyProps {
                            id: id.clone(),
                            name: None,
                            color: Some(hex),
                            hidden: None,
                        });
                        state.colour_id = None;
                    }
                });
            });
        if !keep {
            state.colour_id = None;
        }
    }
}

/// `@media (max-width: 760px), (max-height: 520px)` in 1.x's `app.css`: below these the browser
/// is a drawer. Phones in portrait and landscape; tablets keep the floating panel.
pub const NARROW_MAX_WIDTH: f32 = 760.0;
pub const NARROW_MAX_HEIGHT: f32 = 520.0;
/// `#browser { width: min(280px, 85vw) }` on a narrow window.
const DRAWER_MAX_WIDTH: f32 = 280.0;
/// `transition: transform .18s ease`.
const DRAWER_SECS: f32 = 0.18;
/// `.panel` padding (9 px each side) and border (1 px each side) around the content.
const PANEL_CHROME_X: f32 = 20.0;

/// CSS `ease`, `cubic-bezier(.25, .1, .25, 1)`: the progress (0..=1) for a linear time `t` (0..=1).
pub fn css_ease(t: f32) -> f32 {
    const BEZIER: (f32, f32, f32, f32) = (0.25, 0.1, 0.25, 1.0);
    let (x1, y1, x2, y2) = BEZIER;
    let coord = |u: f32, a: f32, b: f32| 3.0 * (1.0 - u).powi(2) * u * a + 3.0 * (1.0 - u) * u * u * b + u * u * u;
    let t = t.clamp(0.0, 1.0);
    // solve x(u) = t by bisection; x is monotonic for these control points
    let (mut lo, mut hi) = (0.0f32, 1.0f32);
    for _ in 0..24 {
        let mid = 0.5 * (lo + hi);
        if coord(mid, x1, x2) < t {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    coord(0.5 * (lo + hi), y1, y2)
}

/// Is a window of this size (points) narrow enough for the drawer?
pub fn is_narrow(window: egui::Vec2) -> bool {
    window.x <= NARROW_MAX_WIDTH || window.y <= NARROW_MAX_HEIGHT
}

/// The drawer's outer width: `min(280px, 85vw)`.
pub fn drawer_outer_width(window_width: f32) -> f32 {
    DRAWER_MAX_WIDTH.min(window_width * 0.85)
}

/// The browser over the model (1.x `#browser`, and `#browser-toggle` on narrow windows).
///
/// Wide windows: the floating panel, 240 wide, 8 px from the top left of the viewport `ws`.
/// Narrow windows: a drawer that slides in from the left over everything else, opened by the
/// button over the model (labelled "Bodies", "Close" while open) as 1.x's `setupDrawer`. The button
/// is the only way to close it, as in 1.x.
pub fn show_panel(
    ctx: &Context,
    tokens: &Tokens,
    ws: egui::Rect,
    state: &mut Browser,
    view: BrowserView<'_>,
    commands: &mut Vec<Command>,
    events: &mut Vec<UiEvent>,
) {
    use egui::{Area, Frame, Id, Margin, Order, Pos2, Stroke, Vec2};
    let frame = || {
        Frame::new()
            .fill(tokens.panel)
            .stroke(Stroke::new(1.0, tokens.line))
            .corner_radius(egui::CornerRadius::same(tokens.radius as u8))
            .shadow(tokens.shadow)
    };
    let max_h = (ws.height() - 60.0).max(40.0);
    let window = ctx.content_rect().size();

    if !is_narrow(window) {
        // 240 wide in all, like `#browser` (220 + the 9 px margins + the 1 px borders). Not inside a
        // `ui.horizontal`: that gives its content one row of height and clips the tree.
        // unpinned, it shows only its title until the pointer is over it; it stays out while
        // its Rename or Colour window is up
        let over = ctx
            .input(|i| i.pointer.latest_pos())
            .is_some_and(|p| state.last_rect.is_some_and(|r| r.expand(UNPIN_MARGIN).contains(p)));
        state.tucked = state.unpinned && !over && !state.is_editing();
        let shown = Area::new(Id::unique("browser-panel"))
            .order(Order::Middle)
            .fixed_pos(ws.min + Vec2::new(8.0, 8.0))
            .show(ctx, |ui| {
                frame().inner_margin(Margin::symmetric(9, 6)).show(ui, |ui| {
                    ui.set_width(220.0);
                    ui.set_max_height(max_h);
                    show(ui, ctx, tokens, state, view, commands, events);
                });
            });
        state.last_rect = Some(shown.response.rect);
        if state.unpinned {
            // the pointer coming or going is noticed without waiting for another event
            ctx.request_repaint_after(std::time::Duration::from_millis(120));
        }
        return;
    }

    let outer = drawer_outer_width(window.x);
    // the button sits at the top left; when open it moves to the drawer's right edge
    let toggle_x = if state.drawer_open { outer + 16.0 } else { 8.0 };
    let t = ctx.animate_bool_with_time(Id::unique("browser-drawer-slide"), state.drawer_open, DRAWER_SECS);
    let eased = css_ease(t);
    if t > 0.0 {
        // closed it sits `-100% - 16px` to the left, off the window; the slide is CSS `ease`
        let x = ws.min.x + 8.0 - (1.0 - eased) * (outer + 16.0);
        Area::new(Id::unique("browser-panel"))
            .order(Order::Foreground)
            .fixed_pos(Pos2::new(x, ws.min.y + 8.0))
            .show(ctx, |ui| {
                frame().inner_margin(Margin::symmetric(9, 6)).show(ui, |ui| {
                    ui.set_width(outer - PANEL_CHROME_X);
                    ui.set_max_height(max_h);
                    show(ui, ctx, tokens, state, view, commands, events);
                });
            });
    }
    Area::new(Id::unique("browser-toggle"))
        .order(Order::Foreground)
        .fixed_pos(Pos2::new(ws.min.x + toggle_x, ws.min.y + 8.0))
        .show(ctx, |ui| {
            // `#browser-toggle`: 12 px text, 5 px 10 px padding, panel fill, line border, shadow. Foreground, not
            // 1.x's z-index 6: 2.0's tool panel is not a bottom sheet on phones yet and would cover it.
            frame().show(ui, |ui| {
                ui.spacing_mut().button_padding = egui::vec2(10.0, 5.0);
                let label = if state.drawer_open { "Close" } else { "Bodies" };
                let text = RichText::new(label).size(12.0).color(tokens.text);
                let button = egui::Button::new(text)
                    .fill(tokens.panel)
                    .stroke(Stroke::NONE)
                    .corner_radius(egui::CornerRadius::same(tokens.radius as u8));
                if ui.add(button).clicked() {
                    state.drawer_open = !state.drawer_open;
                }
            });
        });
}

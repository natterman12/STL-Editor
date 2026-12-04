//! The sketch's Select tool with a real pointer: what is under the pointer lights up, and a drag
//! ends when the button comes up (Nathan, 2026-12-04).
#![cfg(not(target_arch = "wasm32"))]

use super::harness::{click_at, empty_harness, enter_sketch_plane, sketch_uv_screen};
use egui::{Event, Modifiers, PointerButton, Pos2};
use egui_kittest::Harness;
use serde_json::json;
use stl_app::app::StlApp;
use stl_app::sketch::view;
use stl_app::sketch::{Entity, Ref};

/// An open sketch on XY holding one sloping line `L` from (0, 0) to (20, 10), Select in use.
fn line_sketch() -> Harness<'static, StlApp> {
    let (mut h, link) = empty_harness();
    enter_sketch_plane(&mut h, &link, json!("XY"));
    let m = h.state_mut().sketch_mode_mut().expect("sketch open");
    m.s.entities.push(
        serde_json::from_value(json!({"id": "L", "type": "line", "p1": [0.0, 0.0], "p2": [20.0, 10.0]})).unwrap(),
    );
    h.state_mut().sketch_set_tool("select");
    h.state_mut().viewport.flush();
    h.run_steps(3);
    h
}

fn p2(h: &Harness<'static, StlApp>) -> [f64; 2] {
    match &h.state().sketch().unwrap().entities[0] {
        Entity::Line(l) => l.p2,
        e => panic!("not a line: {e:?}"),
    }
}

fn move_to(h: &mut Harness<'static, StlApp>, at: Pos2) {
    h.event(Event::PointerMoved(at));
    h.step();
}

fn button(h: &mut Harness<'static, StlApp>, at: Pos2, pressed: bool, modifiers: Modifiers) {
    h.event(Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed,
        modifiers,
    });
    h.step();
}

/// Press at `from`, move to `to` in steps, release.
fn drag(h: &mut Harness<'static, StlApp>, from: Pos2, to: Pos2) {
    move_to(h, from);
    button(h, from, true, Modifiers::NONE);
    for i in 1..=8 {
        move_to(h, from + (to - from) * (i as f32 / 8.0));
    }
    button(h, to, false, Modifiers::NONE);
    h.run_steps(2);
}

/// The dot painted on the point under the pointer, if this frame drew one: its centre.
fn hover_dot(h: &Harness<'static, StlApp>) -> Option<Pos2> {
    fn find(s: &egui::Shape, want: egui::Color32) -> Option<Pos2> {
        match s {
            egui::Shape::Circle(c) if c.fill == want => Some(c.center),
            egui::Shape::Vec(v) => v.iter().find_map(|s| find(s, want)),
            _ => None,
        }
    }
    let c = view::COL_HOVER;
    let want = egui::Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8);
    h.output().shapes.iter().find_map(|s| find(&s.shape, want))
}

/// This frame drew the glow under a hovered shape.
fn hover_glow(h: &Harness<'static, StlApp>) -> bool {
    fn find(s: &egui::Shape) -> bool {
        match s {
            egui::Shape::Path(p) => p.stroke.width == view::HOVER_GLOW_PX,
            egui::Shape::LineSegment { stroke, .. } => stroke.width == view::HOVER_GLOW_PX,
            egui::Shape::Vec(v) => v.iter().any(find),
            _ => false,
        }
    }
    h.output().shapes.iter().any(|s| find(&s.shape))
}

#[test]
fn drag_of_an_endpoint_ends_on_release() {
    let mut h = line_sketch();
    let from = sketch_uv_screen(&h, [20.0, 10.0]);
    let to = sketch_uv_screen(&h, [30.0, 25.0]);
    drag(&mut h, from, to);
    let dropped = p2(&h);
    assert!(
        (dropped[0] - 30.0).abs() < 1.5 && (dropped[1] - 25.0).abs() < 1.5,
        "the end went where it was dropped: {dropped:?}"
    );
    // the button is up: moving on must not carry the point along
    let on = sketch_uv_screen(&h, [45.0, -5.0]);
    for i in 1..=6 {
        move_to(&mut h, to + (on - to) * (i as f32 / 6.0));
    }
    h.run_steps(2);
    assert_eq!(p2(&h), dropped, "the point stays where the button came up");
    let s = h.state().sketch().unwrap();
    assert!(s.locks.is_empty(), "no drag lock is left");
    assert!(
        !h.state().sketch_mode().unwrap().down,
        "the sketch knows the button is up"
    );
}

#[test]
fn drag_of_a_whole_shape_ends_on_release() {
    let mut h = line_sketch();
    let from = sketch_uv_screen(&h, [10.0, 5.0]);
    let to = sketch_uv_screen(&h, [10.0, 15.0]);
    drag(&mut h, from, to);
    let dropped = p2(&h);
    assert!(
        (dropped[0] - 20.0).abs() < 1.5 && (dropped[1] - 20.0).abs() < 1.5,
        "the line moved up by 10: {dropped:?}"
    );
    let on = sketch_uv_screen(&h, [40.0, 40.0]);
    move_to(&mut h, on);
    h.run_steps(2);
    assert_eq!(p2(&h), dropped, "the line stays where the button came up");
}

#[test]
fn click_selects_and_shift_click_takes_away() {
    let mut h = line_sketch();
    let mid = sketch_uv_screen(&h, [10.0, 5.0]);
    click_at(&mut h, mid);
    assert!(
        h.state().sketch().unwrap().sel.contains("L"),
        "a click selects the line"
    );
    assert_eq!(p2(&h), [20.0, 10.0], "a click moves nothing");
    button(&mut h, mid, true, Modifiers::SHIFT);
    button(&mut h, mid, false, Modifiers::SHIFT);
    assert!(h.state().sketch().unwrap().sel.is_empty(), "Shift-click takes it away");
    button(&mut h, mid, true, Modifiers::SHIFT);
    button(&mut h, mid, false, Modifiers::SHIFT);
    assert!(h.state().sketch().unwrap().sel.contains("L"), "Shift-click adds it");
}

#[test]
fn shape_and_point_under_the_pointer_light_up() {
    let mut h = line_sketch();
    // away from everything: nothing
    let off = sketch_uv_screen(&h, [-20.0, 30.0]);
    move_to(&mut h, off);
    h.run_steps(2);
    let m = h.state().sketch_mode().unwrap();
    assert_eq!((m.hover(), m.hover_point()), (None, None));
    assert_eq!(hover_dot(&h), None);
    assert!(!hover_glow(&h), "nothing is lit with the pointer on nothing");

    // on the line, between grid points (the pointer's own place counts, not the snapped one)
    let on = sketch_uv_screen(&h, [9.3, 4.65]);
    move_to(&mut h, on);
    h.run_steps(2);
    let m = h.state().sketch_mode().unwrap();
    assert_eq!(m.hover(), Some("L"), "the line under the pointer is the hovered shape");
    assert_eq!(m.hover_point(), None);
    assert_eq!(hover_dot(&h), None, "no point dot on the middle of a line");
    assert!(hover_glow(&h), "the hovered line is drawn lit");

    // near its end: the point wins, and a dot is painted on it
    let end = sketch_uv_screen(&h, [20.0, 10.0]);
    move_to(&mut h, end + egui::vec2(3.0, -2.0));
    h.run_steps(2);
    let m = h.state().sketch_mode().unwrap();
    assert_eq!(m.hover_point(), Some(&Ref::pt("L", "p2")), "the end under the pointer");
    assert_eq!(m.hover(), None, "the point wins over its line");
    let dot = hover_dot(&h).expect("a dot on the hovered end");
    assert!(dot.distance(end) < 0.5, "the dot is on the end: {dot:?} vs {end:?}");

    // what lit up is what a press takes: a drag from here moves that end only
    let grab = end + egui::vec2(3.0, -2.0);
    drag(&mut h, grab, grab + egui::vec2(0.0, -60.0));
    let s = h.state().sketch().unwrap();
    let Entity::Line(l) = &s.entities[0] else {
        panic!("not a line")
    };
    assert_eq!(l.p1, [0.0, 0.0], "the other end stays");
    assert!(l.p2[1] > 12.0, "the hovered end moved up: {:?}", l.p2);

    // off again: the light goes out
    move_to(&mut h, off);
    h.run_steps(2);
    let m = h.state().sketch_mode().unwrap();
    assert_eq!((m.hover(), m.hover_point()), (None, None));
    assert_eq!(hover_dot(&h), None);
}

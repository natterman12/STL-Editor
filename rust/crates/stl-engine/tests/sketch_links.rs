//! A sketch lined up with another sketch follows it (Nathan 2026-12-04: "line it up with the top,
//! middle, and bottom of what I drew on the other sketch"): the other sketch's points are offered
//! as reference points, and relations to them are worked out again when that sketch changes.

use serde_json::{Map, Value, json};
use stl_engine::{Document, Registry, RollbackAfter};
use stl_sketch::entities::Entity;

fn obj(v: Value) -> Map<String, Value> {
    v.as_object().unwrap().clone()
}

fn front(h: f64) -> Value {
    json!({"plane": "XZ", "entities": [{"type": "rect", "id": "e1", "x": 5.0, "y": 10.0, "w": 20.0, "h": h}], "refs": [], "constraints": []})
}

/// A rectangle on the front plane (f1), 30 tall from Z 10, and on the side plane (f2) a level
/// line drawn at the height of its top and tied to it.
fn doc() -> Document {
    let mut d = Document::new(Registry::builtin());
    d.add_feature("sketch", obj(front(30.0)), None).unwrap();
    let frame = d.state.sketches["f1"].frame;
    assert!(frame.y[2].abs() > 0.99, "the front plane's Y is the world's Z");
    d
}

/// The side plane, as the app sends it with `refs`.
fn side_frame() -> Value {
    let mut probe = Document::new(Registry::builtin());
    probe
        .add_feature(
            "sketch",
            obj(json!({"plane": "YZ", "entities": [], "refs": [], "constraints": []})),
            None,
        )
        .unwrap();
    let f = probe.state.sketches["f1"].frame;
    json!([f.o, f.x, f.y, f.n])
}

#[test]
fn the_other_sketchs_points_are_offered_and_a_tied_line_follows() {
    let mut d = doc();
    let refs = d
        .sketch_op("refs", &json!({"op": "refs", "frame": side_frame(), "entities": []}))
        .unwrap();
    let refs = refs["refs"].as_array().unwrap().clone();
    // no part yet: only the rectangle's 4 corners, centre and 4 side midpoints
    assert_eq!(refs.len(), 9);
    let top = refs.iter().find(|r| r["id"] == "k:f1:e1:c2").unwrap().clone();
    assert!((top["y"].as_f64().unwrap().abs() - 40.0).abs() < 1e-9, "{top}");
    let y = top["y"].as_f64().unwrap();
    d.add_feature(
        "sketch",
        obj(
            json!({"plane": "YZ", "entities": [{"type": "line", "id": "l", "p1": [3.0, y], "p2": [12.0, y]}],
            "refs": [top],
            "constraints": [
                {"type": "horizontal", "a": {"e": "l"}},
                {"type": "horizontal", "a": {"e": "l", "k": "p1"}, "b": {"e": "k:f1:e1:c2", "k": "p"}}
            ]}),
        ),
        None,
    )
    .unwrap();
    let line = |d: &Document| match &d.state.sketches["f2"].entities[0] {
        Entity::Line(l) => (l.p1, l.p2),
        e => panic!("{e:?}"),
    };
    assert_eq!(line(&d), ([3.0, y], [12.0, y]), "used exactly as drawn");
    // the rectangle gets 20 taller: the line goes with its top, and keeps its ends' places along
    d.edit_feature("f1", Some(obj(front(50.0))), None, None, RollbackAfter::Keep)
        .unwrap();
    let (p1, p2) = line(&d);
    let want = y / 40.0 * 60.0;
    assert!(
        (p1[1] - want).abs() < 1e-6 && (p2[1] - want).abs() < 1e-6,
        "{p1:?} {p2:?}"
    );
    assert!(
        (p1[0] - 3.0).abs() < 1e-6 && (p2[0] - 12.0).abs() < 1e-6,
        "{p1:?} {p2:?}"
    );
    // hidden, the other sketch offers nothing new, but a point already used is still found
    d.ui.insert("hidden".into(), json!(["f1"]));
    let frame = side_frame();
    // (the sketch being edited never offers its own points)
    let none = d
        .sketch_op(
            "refs",
            &json!({"op": "refs", "frame": frame, "entities": [], "self": "f2"}),
        )
        .unwrap();
    assert_eq!(none["refs"].as_array().unwrap().len(), 0);
    let kept = d
        .sketch_op(
            "refs",
            &json!({"op": "refs", "frame": frame, "entities": [], "self": "f2", "keep": ["k:f1:e1:c2", "k:f1:gone:c", "k:f2:l:p1"]}),
        )
        .unwrap();
    assert_eq!(kept["refs"].as_array().unwrap().len(), 1);
}

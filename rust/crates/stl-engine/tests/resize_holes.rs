//! Resize Hole on several holes at once (Nathan 2026-12-04, from a Reddit comment: filament
//! shrinks more or less than the designer allowed for, so every hole needs the same change).

use serde_json::{Map, Value, json};
use stl_engine::{Document, Registry};

fn obj(v: Value) -> Map<String, Value> {
    v.as_object().unwrap().clone()
}

const PI: f64 = std::f64::consts::PI;

/// A 60 x 20 x 10 plate (corner at the origin) with holes through it: Ø4 at x 10, 20 and 30,
/// Ø6 at x 45.
fn plate() -> Document {
    let mut d = Document::new(Registry::builtin());
    d.add_feature(
        "primitive",
        obj(json!({"shape":"box","length":60,"width":20,"height":10,"anchor":"corner","plane":"XY","operation":"new"})),
        None,
    )
    .unwrap();
    d.add_feature(
        "sketch",
        obj(json!({"plane":{"origin":[0,0,10],"normal":[0,0,1]},"entities":[
        {"type":"circle","id":"a","cx":10,"cy":10,"r":2},
        {"type":"circle","id":"b","cx":20,"cy":10,"r":2},
        {"type":"circle","id":"c","cx":30,"cy":10,"r":2},
        {"type":"circle","id":"d","cx":45,"cy":10,"r":3}]})),
        None,
    )
    .unwrap();
    d.add_feature(
        "extrude",
        obj(json!({"sketch":"f2","operation":"cut","direction":"one","distance":10,"through_all":true,"targets":["f1"]})),
        None,
    )
    .unwrap();
    d
}

fn volume(d: &mut Document, params: Value) -> (f64, Value) {
    let (st, res) = d.preview("resizehole", obj(params), None);
    assert_eq!(res.error, None);
    let v = st
        .bodies
        .values()
        .filter_map(|b| b.solid.as_ref())
        .map(|s| s.volume())
        .sum();
    (v, res.extra.get("info").cloned().unwrap_or(Value::Null))
}

/// The plate with holes of these diameters (round holes are many-sided, so a little under).
fn expect(ds: [f64; 4]) -> f64 {
    12000.0 - ds.iter().map(|d| PI * d * d / 4.0 * 10.0).sum::<f64>()
}

fn close(got: f64, want: f64) {
    assert!((got - want).abs() < want * 0.002, "{got} vs {want}");
}

#[test]
fn the_plate_is_what_the_tests_assume() {
    let mut d = plate();
    d.evaluate();
    let v: f64 = d
        .state
        .bodies
        .values()
        .filter_map(|b| b.solid.as_ref())
        .map(|s| s.volume())
        .sum();
    close(v, expect([4.0, 4.0, 4.0, 6.0]));
}

#[test]
fn two_clicked_holes_get_the_new_diameter() {
    let mut d = plate();
    let (v, info) = volume(
        &mut d,
        json!({"body":"f1","points":[[12.0,10.0,5.0],[22.0,10.0,5.0]],"mode":"resize","diameter":5.0}),
    );
    close(v, expect([5.0, 5.0, 4.0, 6.0]));
    assert_eq!(info["count"], json!(2));
}

#[test]
fn a_hole_clicked_twice_is_changed_once() {
    let mut d = plate();
    let (v, info) = volume(
        &mut d,
        json!({"body":"f1","points":[[12.0,10.0,5.0],[8.0,10.0,2.0]],"mode":"clearance","clearance":0.4}),
    );
    close(v, expect([4.4, 4.0, 4.0, 6.0]));
    assert_eq!(info["count"], json!(1));
}

#[test]
fn all_holes_of_the_same_size_follow_one_click() {
    let mut d = plate();
    let (v, info) = volume(
        &mut d,
        json!({"body":"f1","points":[[12.0,10.0,5.0]],"all_same":true,"mode":"resize","diameter":5.0}),
    );
    close(v, expect([5.0, 5.0, 5.0, 6.0]));
    assert_eq!(info["count"], json!(3));
}

#[test]
fn clearance_loosens_holes_of_different_sizes_by_the_same_amount() {
    let mut d = plate();
    let (v, _) = volume(
        &mut d,
        json!({"body":"f1","points":[[12.0,10.0,5.0],[48.0,10.0,5.0]],"all_same":true,"mode":"clearance","clearance":0.3}),
    );
    close(v, expect([4.3, 4.3, 4.3, 6.3]));
    // a minus amount tightens
    let (v, _) = volume(
        &mut d,
        json!({"body":"f1","points":[[48.0,10.0,5.0]],"mode":"clearance","clearance":-0.5}),
    );
    close(v, expect([4.0, 4.0, 4.0, 5.5]));
}

#[test]
fn the_old_single_point_still_works_and_a_click_at_the_rim_finds_the_hole() {
    let mut d = plate();
    // 0.2 below the top face, on the wall: nearer the centre of a top-face triangle than of
    // any wall triangle
    let (v, info) = volume(
        &mut d,
        json!({"body":"f1","point":[12.0,10.0,9.8],"mode":"resize","diameter":5.0}),
    );
    close(v, expect([5.0, 4.0, 4.0, 6.0]));
    assert_eq!(info["diameter"], json!(4.0));
    assert!(info.get("count").is_none());
}

#[test]
fn messages() {
    let mut d = plate();
    let run = |d: &mut Document, p: Value| d.preview("resizehole", obj(p), None).1.error;
    assert_eq!(
        run(
            &mut d,
            json!({"body":"f1","points":[[12.0,10.0,5.0]],"mode":"clearance","clearance":0})
        ),
        Some("Enter the tolerance: a plus number makes the hole bigger, a minus number smaller.".into())
    );
    assert_eq!(
        run(
            &mut d,
            json!({"body":"f1","points":[[12.0,10.0,5.0]],"mode":"clearance","clearance":-5})
        ),
        Some("That would close the Ø4 hole. Use a smaller amount.".into())
    );
    let e = run(
        &mut d,
        json!({"body":"f1","points":[[12.0,10.0,5.0],[55.0,0.0,5.0]],"mode":"resize","diameter":5}),
    )
    .unwrap();
    assert!(e.starts_with("Hole 2: "), "{e}");
}

//! A sweep cut that starts and ends on the part's faces opens both faces (Nathan 2026-12-04: a
//! round profile on the side of a box, swept along an arc to the top, "left half the face
//! surface").

use serde_json::{Map, Value, json};
use stl_engine::{Document, Registry};

fn obj(v: Value) -> Map<String, Value> {
    v.as_object().unwrap().clone()
}

/// Nathan's project: a 20 mm box, a 6 mm circle on the +X face, and an arc on the midplane
/// from the middle of that face to the middle of the top. The face planes were saved a hair
/// inside the box, as picking a face gives.
fn doc() -> Document {
    let mut d = Document::new(Registry::builtin());
    d.add_feature("primitive", obj(json!({"shape":"box","length":20.0,"width":20.0,"height":20.0,"plane":"XY","offset":[0,0,0],"rotate":[0,0,0],"anchor":"base","operation":"new","targets":[],"body_name":"Box"})), None).unwrap();
    d.add_feature("sketch", obj(json!({"plane":{"origin":[9.999999999999998,0.0,0.0],"normal":[1.0,0.0,0.0],"xdir":[-0.0,1.0,0.0],"label":"Face of Box","body":"f1"},"entities":[{"type":"circle","id":"c","cx":0.0,"cy":10.0,"r":3.0}],"refs":[],"constraints":[]})), None).unwrap();
    d.add_feature("plane", obj(json!({"mode":"midplane","base":{"origin":[0.0,9.999999999999998,0.0],"normal":[0.0,1.0,0.0],"xdir":[-1.0,0.0,0.0],"label":"Face of Box","body":"f1"},"base2":{"origin":[0.0,-9.999999999999998,0.0],"normal":[0.0,-1.0,0.0],"xdir":[1.0,0.0,0.0],"label":"Face of Box","body":"f1"},"name":""})), None).unwrap();
    d.add_feature("sketch", obj(json!({"plane":"f3","entities":[{"type":"arc","id":"a","cx":-10.0,"cy":20.0,"r":10.0,"a0":-90.0,"a1":0.0}],"refs":[],"constraints":[]})), None).unwrap();
    d
}

#[test]
fn a_sweep_cut_between_two_faces_opens_both() {
    let mut d = doc();
    let (st, res) = d.preview(
        "sweep",
        obj(json!({"profile":"f2","path":"f4","operation":"cut","targets":[]})),
        None,
    );
    assert_eq!(res.error, None);
    let solids: Vec<_> = st.bodies.values().filter_map(|b| b.solid.as_ref()).collect();
    assert_eq!(solids.len(), 1, "the cut leaves one body");
    let s = solids[0];
    // a quarter of a torus (R 10, r 3) is gone: 2 pi^2 R r^2 / 4 = 444.1, a little less as facets
    let cut = 8000.0 - s.volume();
    assert!((cut - 444.1).abs() < 8.0, "the cut removed {cut} mm3");
    let m = s.to_mesh();
    let p = |i: u32| {
        let k = i as usize * 3;
        [
            f64::from(m.positions[k]),
            f64::from(m.positions[k + 1]),
            f64::from(m.positions[k + 2]),
        ]
    };
    // what is left of the +X face and of the top: 20 x 20 less the 6 mm opening (28.2 as drawn).
    // Half of each opening used to stay covered, as each end of the cut was tilted.
    let (mut side, mut top) = (0.0, 0.0);
    for t in m.triangles.chunks_exact(3) {
        let (a, b, c) = (p(t[0]), p(t[1]), p(t[2]));
        let (u, w) = (
            [b[0] - a[0], b[1] - a[1], b[2] - a[2]],
            [c[0] - a[0], c[1] - a[1], c[2] - a[2]],
        );
        let n = [
            u[1] * w[2] - u[2] * w[1],
            u[2] * w[0] - u[0] * w[2],
            u[0] * w[1] - u[1] * w[0],
        ];
        let area = 0.5 * (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        if [a[0], b[0], c[0]].iter().all(|x| (x - 10.0).abs() < 1e-3) {
            side += area;
        }
        if [a[2], b[2], c[2]].iter().all(|z| (z - 20.0).abs() < 1e-3) {
            top += area;
        }
    }
    assert!((side - 371.8).abs() < 0.2, "the +X face has {side} mm2");
    assert!((top - 371.8).abs() < 0.2, "the top has {top} mm2");
}

/// The area of the body's triangles lying on `x = 10` and on `z = 20`.
fn faces(s: &stl_kernel::Solid) -> (f64, f64) {
    let m = s.to_mesh();
    let p = |i: u32| {
        let k = i as usize * 3;
        [
            f64::from(m.positions[k]),
            f64::from(m.positions[k + 1]),
            f64::from(m.positions[k + 2]),
        ]
    };
    let (mut side, mut top) = (0.0, 0.0);
    for t in m.triangles.chunks_exact(3) {
        let (a, b, c) = (p(t[0]), p(t[1]), p(t[2]));
        let (u, w) = (
            [b[0] - a[0], b[1] - a[1], b[2] - a[2]],
            [c[0] - a[0], c[1] - a[1], c[2] - a[2]],
        );
        let n = [
            u[1] * w[2] - u[2] * w[1],
            u[2] * w[0] - u[0] * w[2],
            u[0] * w[1] - u[1] * w[0],
        ];
        let area = 0.5 * (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        if [a[0], b[0], c[0]].iter().all(|x| (x - 10.0).abs() < 1e-3) {
            side += area;
        }
        if [a[2], b[2], c[2]].iter().all(|z| (z - 20.0).abs() < 1e-3) {
            top += area;
        }
    }
    (side, top)
}

/// The box with the bent hole cut, then Resize Hole with a click on the hole's wall half way
/// along (Nathan 2026-12-04: "the sweep holes are not detected as holes so those dont resize").
fn resized(params: Value) -> (Result<(f64, f64, f64), String>, Value) {
    let mut d = doc();
    d.add_feature(
        "sweep",
        obj(json!({"profile":"f2","path":"f4","operation":"cut","targets":[]})),
        None,
    )
    .unwrap();
    let mut p = obj(params);
    p.insert("body".into(), json!("f1"));
    // the path's middle is at (2.929, 0, 12.929); the wall is 3 to the side of it
    p.insert("points".into(), json!([[2.929, 3.0, 12.929]]));
    let (st, res) = d.preview("resizehole", p, None);
    let info = res.extra.get("info").cloned().unwrap_or(Value::Null);
    if let Some(e) = res.error {
        return (Err(e), info);
    }
    let s = st.bodies["f1"].solid.as_ref().unwrap();
    let (side, top) = faces(s);
    (Ok((8000.0 - s.volume(), side, top)), info)
}

const PI: f64 = std::f64::consts::PI;
/// The length of the path: a quarter of a circle of radius 10.
const ARC: f64 = 5.0 * PI;

#[test]
fn a_bent_hole_is_measured() {
    let (r, info) = resized(json!({"mode":"resize","diameter":6.0}));
    r.unwrap();
    assert_eq!(info["kind"], "hole");
    assert!((info["diameter"].as_f64().unwrap() - 6.0).abs() < 0.01, "{info}");
    assert!((info["length"].as_f64().unwrap() - ARC).abs() < 0.05, "{info}");
}

#[test]
fn a_bent_hole_is_made_wider() {
    for params in [
        json!({"mode":"resize","diameter":8.0}),
        json!({"mode":"clearance","clearance":2.0}),
    ] {
        let (cut, side, top) = resized(params).0.unwrap();
        // a bar of radius 4 along the path, a little less as it is drawn in straight steps
        assert!((cut - PI * 16.0 * ARC).abs() < 8.0, "{cut}");
        assert!((side - (400.0 - PI * 16.0)).abs() < 0.3, "the +X face has {side} mm2");
        assert!((top - (400.0 - PI * 16.0)).abs() < 0.3, "the top has {top} mm2");
    }
}

#[test]
fn a_bent_hole_is_made_narrower_and_filled() {
    let (cut, side, top) = resized(json!({"mode":"resize","diameter":4.0})).0.unwrap();
    assert!((cut - PI * 4.0 * ARC).abs() < 2.0, "{cut}");
    assert!((side - (400.0 - PI * 4.0)).abs() < 0.1, "the +X face has {side} mm2");
    assert!((top - (400.0 - PI * 4.0)).abs() < 0.1, "the top has {top} mm2");
    // filled: the box again, with both faces whole
    let (cut, side, top) = resized(json!({"mode":"fill"})).0.unwrap();
    assert!(cut.abs() < 0.05, "{cut}");
    assert!(
        (side - 400.0).abs() < 0.01 && (top - 400.0).abs() < 0.01,
        "{side} {top}"
    );
}

#[test]
fn a_bent_hole_cannot_be_wider_than_its_bend() {
    let e = resized(json!({"mode":"resize","diameter":25.0})).0.unwrap_err();
    assert!(e.starts_with("This hole bends too tightly for that size."), "{e}");
}

/// Nathan's second project (2026-12-04, "the surface is not cut fully again"): an 8 mm hole from
/// the top of a 20 x 80 x 20 box to its +X face, along an arc that meets the top 1.3 degrees off
/// square and the side 17.6 degrees off square.
fn tilted_doc() -> Document {
    let mut d = Document::new(Registry::builtin());
    d.add_feature("primitive", obj(json!({"shape":"box","length":20.0,"width":80.0,"height":20.0,"plane":"XY","offset":[0,0,0],"rotate":[0,0,0],"anchor":"base","operation":"new","targets":[],"body_name":"Box"})), None).unwrap();
    d.add_feature("sketch", obj(json!({"plane":{"origin":[0.0,0.0,19.999999999999996],"normal":[0.0,0.0,1.0],"xdir":[1.0,0.0,0.0],"label":"Face of Box","body":"f1"},"entities":[{"type":"circle","id":"c","cx":0.0,"cy":0.0,"r":4.0}],"refs":[],"constraints":[]})), None).unwrap();
    d.add_feature("sketch", obj(json!({"plane":"XZ","entities":[{"type":"arc","id":"a","cx":14.333333333333337,"cy":19.66666666666667,"r":14.337208778404383,"a0":178.66778014613038,"a1":-107.59242456218162}],"refs":[],"constraints":[]})), None).unwrap();
    d.add_feature(
        "sweep",
        obj(json!({"profile":"f2","path":"f3","operation":"cut","targets":[]})),
        None,
    )
    .unwrap();
    d
}

#[test]
fn a_sweep_cut_that_meets_a_face_at_a_slant_opens_it_fully() {
    let d = tilted_doc();
    let s = d.state.bodies["f1"].solid.as_ref().unwrap();
    let (side, top) = faces(s);
    // the opening in a face the hole meets at an angle is an ellipse: pi r^2 / cos(angle)
    let open = |deg: f64| PI * 16.0 / deg.to_radians().cos();
    assert!((top - (1600.0 - open(1.33))).abs() < 0.3, "the top has {top} mm2");
    assert!(
        (side - (1600.0 - open(17.58))).abs() < 0.4,
        "the +X face has {side} mm2"
    );
}

#[test]
fn a_slanted_bent_hole_is_resized() {
    let mut d = tilted_doc();
    // on the wall, half way along: the path's middle is 14.337 from (14.333, 19.667) at 215.5 degrees
    let (cx, cz, r) = (14.333333333333337_f64, 19.66666666666667_f64, 14.337208778404383_f64);
    let a = 215.54_f64.to_radians();
    let p = [cx + r * a.cos(), 4.0, cz + r * a.sin()];
    let (st, res) = d.preview(
        "resizehole",
        obj(json!({"body":"f1","points":[p],"mode":"resize","diameter":10.0})),
        None,
    );
    assert_eq!(res.error, None);
    let info = &res.extra["info"];
    assert!((info["diameter"].as_f64().unwrap() - 8.0).abs() < 0.02, "{info}");
    let s = st.bodies["f1"].solid.as_ref().unwrap();
    let (side, top) = faces(s);
    // the faces are opened as a 10 mm sweep along the same path opens them
    let (want_side, want_top) = faces(&swept_at(5.0));
    assert!((top - want_top).abs() < 0.2, "the top has {top} mm2, not {want_top}");
    assert!(
        (side - want_side).abs() < 0.2,
        "the +X face has {side} mm2, not {want_side}"
    );
    // filled, both faces are whole again
    let (st, res) = d.preview("resizehole", obj(json!({"body":"f1","points":[p],"mode":"fill"})), None);
    assert_eq!(res.error, None);
    let s = st.bodies["f1"].solid.as_ref().unwrap();
    let (side, top) = faces(s);
    assert!(
        (side - 1600.0).abs() < 0.05 && (top - 1600.0).abs() < 0.05,
        "{side} {top}"
    );
    assert!((s.volume() - 32000.0).abs() < 0.5, "{}", s.volume());
}

/// Nathan's Resize Hole on that hole (2026-12-04, 8 to 8.2 mm: "weird artifacts left behind"):
/// no skin of the old wall is left inside the new one.
#[test]
fn a_bent_hole_made_a_little_wider_leaves_nothing_behind() {
    let mut d = tilted_doc();
    let (st, res) = d.preview(
        "resizehole",
        obj(json!({"body":"f1","point":[-1.2665, 3.7246, 17.2763],"diameter":8.2,"mode":"resize","measured":8.001,"kind":"hole"})),
        None,
    );
    assert_eq!(res.error, None);
    let s = st.bodies["f1"].solid.as_ref().unwrap();
    let (cx, cz, r) = (14.333333333333337_f64, 19.66666666666667_f64, 14.337208778404383_f64);
    let m = s.to_mesh();
    let mut nearest = f64::INFINITY;
    for p in m.positions.chunks_exact(3) {
        let (x, y, z) = (f64::from(p[0]), f64::from(p[1]), f64::from(p[2]));
        nearest = nearest.min(((x - cx).hypot(z - cz) - r).hypot(y));
    }
    assert!(
        nearest > 4.1 - 0.07,
        "something is left {nearest} mm from the middle of the hole"
    );
    // one clean wall: the hole's volume is that of the wider bar (the arc is 20.43 long inside the part)
    let cut = 32000.0 - s.volume();
    let a0 =
        PI * 4.1 * 4.1 * 14.337208778404383 * (178.66778014613038_f64 + 107.59242456218162 - 360.0).abs().to_radians();
    assert!((cut - a0).abs() < 0.03 * a0, "{cut} against {a0}");
}

/// The same part with the hole swept at `r` from the start: what a resize should come to.
fn swept_at(r: f64) -> stl_kernel::Solid {
    let mut i = Document::new(Registry::builtin());
    i.add_feature("primitive", obj(json!({"shape":"box","length":20.0,"width":80.0,"height":20.0,"plane":"XY","offset":[0,0,0],"rotate":[0,0,0],"anchor":"base","operation":"new","targets":[],"body_name":"Box"})), None).unwrap();
    i.add_feature("sketch", obj(json!({"plane":{"origin":[0.0,0.0,19.999999999999996],"normal":[0.0,0.0,1.0],"xdir":[1.0,0.0,0.0],"label":"Face of Box","body":"f1"},"entities":[{"type":"circle","id":"c","cx":0.0,"cy":0.0,"r":r}],"refs":[],"constraints":[]})), None).unwrap();
    i.add_feature("sketch", obj(json!({"plane":"XZ","entities":[{"type":"arc","id":"a","cx":14.333333333333337,"cy":19.66666666666667,"r":14.337208778404383,"a0":178.66778014613038,"a1":-107.59242456218162}],"refs":[],"constraints":[]})), None).unwrap();
    i.add_feature(
        "sweep",
        obj(json!({"profile":"f2","path":"f3","operation":"cut","targets":[]})),
        None,
    )
    .unwrap();
    i.state.bodies["f1"].solid.as_ref().unwrap().clone()
}

/// Nathan 2026-12-04, after the first fix: "I filled the hole and there are still artifacts.
/// There were still artifacts before I filled the hole." Resized, the part is the one the wider
/// sweep would have made, with no skin on the lip of the slanted end; then filled, it is the
/// plain box again, with no crumb left outside it.
#[test]
fn a_slanted_bent_hole_is_resized_then_filled_cleanly() {
    let mut d = tilted_doc();
    let at = json!([-1.2665, 3.7246, 17.2763]);
    d.add_feature(
        "resizehole",
        obj(json!({"body":"f1","point":at,"diameter":8.2,"mode":"resize","measured":8.001,"kind":"hole"})),
        None,
    )
    .unwrap();
    let got = d.state.bodies["f1"].solid.as_ref().unwrap().clone();
    let want = swept_at(4.1);
    // (the two are faceted differently, which alone is a few hundredths of a mm3)
    let left = got.difference(&want).volume();
    assert!(left < 0.03, "{left} mm3 of the old wall is left");
    assert!(
        (got.surface_area() - want.surface_area()).abs() < 0.3,
        "{} against {}",
        got.surface_area(),
        want.surface_area()
    );
    assert_eq!(got.decompose().len(), 1);
    d.add_feature("resizehole", obj(json!({"body":"f1","point":at,"mode":"fill"})), None)
        .unwrap();
    let f = d.state.bodies["f1"].solid.as_ref().unwrap();
    assert_eq!(f.decompose().len(), 1, "one piece");
    assert!((f.volume() - 32000.0).abs() < 1e-3, "{}", f.volume());
    assert!((f.surface_area() - 7200.0).abs() < 1e-3, "{}", f.surface_area());
}

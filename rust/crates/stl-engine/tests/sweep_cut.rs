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

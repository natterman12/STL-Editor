//! Points of other sketches a sketch can line up with (Nathan 2026-12-04: "line it up with the
//! top, middle, and bottom of what I drew on the other sketch"): each shape's ends, midpoints and
//! centre, dropped straight onto the plane of the sketch being drawn. Each is a fixed reference
//! point with the id `k:<sketch step>:<shape id>:<point>`, so a relation to it can be worked
//! out again when the other sketch changes.

use indexmap::IndexMap;
use serde_json::{Value, json};
use stl_kernel::Frame;
use stl_sketch::entities::{Entity, parse_entities, point, point_keys};
use stl_sketch::solver::{Constraint, solve};

use super::SketchRec;

/// What the id of every such point starts with.
pub const PREFIX: &str = "k:";

/// A link point has moved when it is this far (mm) from where the sketch stored it.
const MOVED: f64 = 1e-9;

const AXIS: f64 = 1e5;

/// The points of `e` beyond `point_keys`: the middle of each side of a rectangle, and the four
/// quarter points of a circle.
fn more_keys(e: &Entity) -> &'static [&'static str] {
    match e {
        Entity::Rect(_) => &["mb", "mr", "mt", "ml"],
        Entity::Circle(_) => &["q0", "q1", "q2", "q3"],
        _ => &[],
    }
}

fn point_of(e: &Entity, k: &str) -> Option<[f64; 2]> {
    match (e, k) {
        (Entity::Rect(r), "mb") => Some([r.x + r.w / 2.0, r.y]),
        (Entity::Rect(r), "mr") => Some([r.x + r.w, r.y + r.h / 2.0]),
        (Entity::Rect(r), "mt") => Some([r.x + r.w / 2.0, r.y + r.h]),
        (Entity::Rect(r), "ml") => Some([r.x, r.y + r.h / 2.0]),
        (Entity::Circle(c), "q0") => Some([c.cx + c.r, c.cy]),
        (Entity::Circle(c), "q1") => Some([c.cx, c.cy + c.r]),
        (Entity::Circle(c), "q2") => Some([c.cx - c.r, c.cy]),
        (Entity::Circle(c), "q3") => Some([c.cx, c.cy - c.r]),
        // `point` falls back to a midpoint or an end for a key it does not know
        _ if point_keys(e).iter().any(|x| x == k) => point(e, k),
        _ => None,
    }
}

/// A point `q` of the sketch `from`, dropped straight onto the plane `onto`.
fn drop_onto(from: &Frame, q: [f64; 2], onto: &Frame) -> [f64; 2] {
    let mut d = [0.0; 3];
    for (i, v) in d.iter_mut().enumerate() {
        *v = from.o[i] + q[0] * from.x[i] + q[1] * from.y[i] - onto.o[i];
    }
    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    [dot(d, onto.x), dot(d, onto.y)]
}

fn link_id(sketch: &str, shape: &str, key: &str) -> String {
    format!("{PREFIX}{sketch}:{shape}:{key}")
}

/// `(sketch step, shape id, point)` of a link point's id.
fn parts(id: &str) -> Option<(&str, &str, &str)> {
    let rest = id.strip_prefix(PREFIX)?;
    let (sketch, rest) = rest.split_once(':')?;
    let (shape, key) = rest.rsplit_once(':')?;
    Some((sketch, shape, key))
}

fn point_json(id: &str, p: [f64; 2]) -> Value {
    json!({"type": "point", "id": id, "x": p[0], "y": p[1], "ref": "sketch"})
}

/// Every link point the sketches offer a sketch on `frame`, as reference entities. `skip` says
/// which sketches to leave out (the hidden ones).
pub fn link_points(sketches: &IndexMap<String, SketchRec>, frame: &Frame, skip: impl Fn(&str) -> bool) -> Vec<Value> {
    let mut out = Vec::new();
    for (sid, s) in sketches {
        if skip(sid) {
            continue;
        }
        for e in &s.entities {
            let Some(eid) = e.id() else { continue };
            let keys = point_keys(e);
            let all = keys.iter().map(String::as_str).chain(more_keys(e).iter().copied());
            for k in all {
                if let Some(q) = point_of(e, k) {
                    out.push(point_json(&link_id(sid, eid, k), drop_onto(&s.frame, q, frame)));
                }
            }
        }
    }
    out
}

/// Where the link point `id` is now on `frame`; `None` when its sketch or shape is gone.
pub fn resolve(sketches: &IndexMap<String, SketchRec>, frame: &Frame, id: &str) -> Option<[f64; 2]> {
    let (sid, eid, key) = parts(id)?;
    let s = sketches.get(sid)?;
    let e = s.entities.iter().find(|e| e.id() == Some(eid))?;
    Some(drop_onto(&s.frame, point_of(e, key)?, frame))
}

/// What a sketch's stored link points lead to when the sketches they point at have changed.
pub struct Followed {
    pub entities: Vec<Entity>,
    pub refs: Vec<Value>,
    /// The relations could not all be met with the points where they are now.
    pub failed: bool,
}

/// Move the stored link points in `refs` to where they are now and solve the sketch's relations
/// again, so shapes tied to another sketch follow it. `None` when no link point has moved (the
/// sketch is used exactly as stored).
pub fn follow(
    sketches: &IndexMap<String, SketchRec>,
    frame: &Frame,
    entities: &[Entity],
    refs: &[Value],
    constraints: Option<&Value>,
) -> Option<Followed> {
    let mut refs = refs.to_vec();
    let mut moved = false;
    for r in refs.iter_mut() {
        let Some(id) = r.get("id").and_then(Value::as_str) else {
            continue;
        };
        let Some(now) = resolve(sketches, frame, id) else {
            continue;
        };
        let was = [
            r.get("x").and_then(Value::as_f64).unwrap_or(f64::NAN),
            r.get("y").and_then(Value::as_f64).unwrap_or(f64::NAN),
        ];
        if (was[0] - now[0]).abs() > MOVED || (was[1] - now[1]).abs() > MOVED || was[0].is_nan() || was[1].is_nan() {
            *r = point_json(id, now);
            moved = true;
        }
    }
    if !moved {
        return None;
    }
    let constraints: Vec<Constraint> = constraints
        .cloned()
        .and_then(|v| serde_json::from_value(v).ok())
        .unwrap_or_default();
    let mut fixed: Vec<Value> = vec![
        json!({"id": "_o", "type": "point", "x": 0, "y": 0, "ref": "origin"}),
        json!({"id": "_h", "type": "line", "p1": [-AXIS, 0], "p2": [AXIS, 0], "ref": "axis"}),
        json!({"id": "_v", "type": "line", "p1": [0, -AXIS], "p2": [0, AXIS], "ref": "axis"}),
    ];
    fixed.extend(refs.iter().filter(|v| v.is_object()).cloned());
    let Ok(fixed) = parse_entities(&fixed) else {
        return Some(Followed {
            entities: entities.to_vec(),
            refs,
            failed: true,
        });
    };
    let r = solve(entities, &constraints, &[], &fixed);
    Some(Followed {
        entities: if r.ok { r.entities } else { entities.to_vec() },
        refs,
        failed: !r.ok,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rec(frame: Frame, ents: Value) -> SketchRec {
        SketchRec {
            name: "s".into(),
            frame,
            entities: serde_json::from_value(ents).unwrap(),
            refs: Vec::new(),
            body: None,
        }
    }

    /// The front plane (X right, Z up) and the side plane (Y right, Z up).
    fn planes() -> (Frame, Frame) {
        (
            Frame {
                o: [0.0; 3],
                x: [1.0, 0.0, 0.0],
                y: [0.0, 0.0, 1.0],
                n: [0.0, -1.0, 0.0],
            },
            Frame {
                o: [0.0; 3],
                x: [0.0, 1.0, 0.0],
                y: [0.0, 0.0, 1.0],
                n: [1.0, 0.0, 0.0],
            },
        )
    }

    #[test]
    fn a_rectangle_on_the_front_gives_its_heights_to_the_side() {
        let (front, side) = planes();
        let mut sk = IndexMap::new();
        sk.insert(
            "f1".to_string(),
            rec(front, json!([{"id":"e1","type":"rect","x":5,"y":10,"w":20,"h":30}])),
        );
        let pts = link_points(&sk, &side, |_| false);
        // 4 corners, the centre and the middle of each side
        assert_eq!(pts.len(), 9);
        let at = |k: &str| resolve(&sk, &side, &format!("k:f1:e1:{k}")).unwrap();
        // seen from the side every point sits on the plane's own vertical, at its height
        assert_eq!(at("c0"), [0.0, 10.0]);
        assert_eq!(at("c"), [0.0, 25.0]);
        assert_eq!(at("c2"), [0.0, 40.0]);
        assert_eq!(at("ml"), [0.0, 25.0]);
        assert!(resolve(&sk, &side, "k:f1:gone:c").is_none());
        assert!(resolve(&sk, &side, "k:f1:e1:nope").is_none());
        assert!(link_points(&sk, &side, |id| id == "f1").is_empty());
    }

    #[test]
    fn a_tied_line_follows_the_other_sketch() {
        let (front, side) = planes();
        let mut sk = IndexMap::new();
        // the rectangle was 30 tall when the line was drawn; it is 50 tall now
        sk.insert(
            "f1".to_string(),
            rec(front, json!([{"id":"e1","type":"rect","x":5,"y":10,"w":20,"h":50}])),
        );
        let ents: Vec<Entity> =
            serde_json::from_value(json!([{"id":"l","type":"line","p1":[3,40],"p2":[12,40]}])).unwrap();
        let refs = vec![json!({"type":"point","id":"k:f1:e1:c2","x":0.0,"y":40.0,"ref":"sketch"})];
        let cons = json!([
            {"type":"horizontal","a":{"e":"l","k":"p1"},"b":{"e":"k:f1:e1:c2","k":"p"}},
            {"type":"horizontal","a":{"e":"l"}}
        ]);
        let f = follow(&sk, &side, &ents, &refs, Some(&cons)).unwrap();
        assert!(!f.failed);
        let Entity::Line(l) = &f.entities[0] else { panic!() };
        assert!((l.p1[1] - 60.0).abs() < 1e-6 && (l.p2[1] - 60.0).abs() < 1e-6, "{l:?}");
        assert_eq!(f.refs[0]["y"], 60.0);
        // nothing moved: the sketch is used as stored
        assert!(follow(&sk, &side, &f.entities, &f.refs, Some(&cons)).is_none());
    }
}

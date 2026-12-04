//! Resize Hole (1.x `f_resizehole`): change round holes or pins to a new diameter, loosen or
//! tighten them by an amount, or fill holes. One hole per step in 1.x; 2.0 takes several
//! (`points`) and can add every other hole of the same size (`all_same`).

use serde_json::{Map, Value, json};
use stl_mesh::fit::{CylKind, Cylinder, Fitter, nearest_triangle};

use super::common::round::resize_round;
use super::common::{float, truthy};
use crate::state::Body;
use crate::{Ctx, FeatureError, FeatureResult, Registry, State};

/// Holes within this much of a picked hole's diameter count as "the same size".
const SAME_SIZE: f64 = 0.05;

fn xyz(v: &Value) -> Option<[f64; 3]> {
    let a = v.as_array()?;
    Some([a.first()?.as_f64()?, a.get(1)?.as_f64()?, a.get(2)?.as_f64()?])
}

/// The clicked spots: `points` (2.0, several holes) or `point` (one).
fn clicked(p: &Map<String, Value>) -> Result<Vec<[f64; 3]>, FeatureError> {
    let bad = || FeatureError("point must be a number.".into());
    if let Some(list) = p.get("points").and_then(Value::as_array)
        && !list.is_empty()
    {
        return list.iter().map(|v| xyz(v).ok_or_else(bad)).collect();
    }
    Ok(vec![p.get("point").and_then(xyz).ok_or_else(bad)?])
}

fn what(c: &Cylinder) -> &'static str {
    if c.kind == CylKind::Hole { "hole" } else { "pin" }
}

/// Python round(x, 3): formatting rounds the exact binary value, ties to even.
fn r3(x: f64) -> f64 {
    format!("{x:.3}").parse::<f64>().unwrap_or(x)
}

fn resizehole(
    state: &mut State,
    _fid: &str,
    p: &Map<String, Value>,
    res: &mut FeatureResult,
    _ctx: &Ctx<'_>,
) -> Result<(), FeatureError> {
    let bid = p.get("body").and_then(Value::as_str).unwrap_or("");
    let has_points = p.get("points").and_then(Value::as_array).is_some_and(|a| !a.is_empty());
    if bid.is_empty() || !(has_points || truthy(p.get("point"))) {
        return Err(FeatureError("Click the wall of a round hole or pin.".into()));
    }
    let b = state.body(bid)?.clone();
    let s = b.require_solid()?;
    let points = clicked(p)?;
    let m = s.to_mesh();
    let v: Vec<[f32; 3]> = m.positions.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect();
    let f: Vec<[u32; 3]> = m.triangles.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect();
    if f.is_empty() {
        return Err(FeatureError("Click the curved wall of a round hole or pin.".into()));
    }
    let fitter = Fitter::new(&v, &f);
    // each clicked hole once, in click order
    let mut taken = vec![false; f.len()];
    let mut cyls: Vec<Cylinder> = Vec::new();
    for (i, pt) in points.iter().enumerate() {
        let tri = nearest_triangle(&v, &f, *pt);
        let cyl = fitter.fit(tri, 35.0).map_err(|e| {
            if points.len() > 1 {
                FeatureError(format!("Hole {}: {e}", i + 1))
            } else {
                FeatureError(e.to_string())
            }
        })?;
        if cyl.tris.iter().any(|&t| taken[t]) {
            continue;
        }
        for &t in &cyl.tris {
            taken[t] = true;
        }
        cyls.push(cyl);
    }
    let picked = cyls.len();
    if truthy(p.get("all_same")) {
        for c in fitter.find_all() {
            let like = cyls[..picked]
                .iter()
                .any(|k| k.kind == c.kind && (2.0 * (k.radius - c.radius)).abs() <= SAME_SIZE);
            if like && !c.tris.iter().any(|&t| taken[t]) {
                for &t in &c.tris {
                    taken[t] = true;
                }
                cyls.push(c);
            }
        }
    }
    let first = &cyls[0];
    let holes: Vec<Value> = cyls
        .iter()
        .map(|c| json!({"kind": what(c), "diameter": r3(2.0 * c.radius), "length": r3(c.z1 - c.z0)}))
        .collect();
    let mut info = json!({
        "kind": what(first),
        "diameter": r3(2.0 * first.radius),
        "length": r3(first.z1 - first.z0),
    });
    if cyls.len() > 1 || has_points {
        info["count"] = json!(cyls.len());
        info["holes"] = Value::Array(holes);
    }
    res.extra.insert("info".into(), info);
    let mode = p.get("mode").and_then(Value::as_str).unwrap_or("resize");
    let fill = mode == "fill";
    if fill && cyls.iter().any(|c| c.kind != CylKind::Hole) {
        return Err(FeatureError(
            "Fill works on holes. To remove a pin, cut it off with Split or Extrude › Cut.".into(),
        ));
    }
    // the new diameter of each: one size for all, or each loosened by the same amount (a hole
    // grows, a pin shrinks)
    let mut targets: Vec<Option<f64>> = Vec::with_capacity(cyls.len());
    if fill {
        targets.resize(cyls.len(), None);
    } else if mode == "clearance" {
        let c = float(p, "clearance", Some(0.0))?;
        if c == 0.0 {
            return Err(FeatureError(
                "Enter the tolerance: a plus number makes the hole bigger, a minus number smaller.".into(),
            ));
        }
        for k in &cyls {
            let d0 = 2.0 * k.radius;
            let d = if k.kind == CylKind::Hole { d0 + c } else { d0 - c };
            if d < 0.01 {
                return Err(FeatureError(format!(
                    "That would close the Ø{} {}. Use a smaller amount.",
                    r3(d0),
                    what(k)
                )));
            }
            targets.push(Some(d));
        }
    } else {
        let d = float(p, "diameter", Some(2.0 * first.radius))?;
        if d.is_nan() || d <= 0.0 {
            return Err(FeatureError("Enter the new diameter.".into()));
        }
        targets.resize(cyls.len(), Some(d));
    }
    let mut out = s.clone();
    for (c, d) in cyls.iter().zip(&targets) {
        out = resize_round(&out, c, *d, fill)?;
    }
    if out.is_empty() {
        return Err(FeatureError("The result is empty.".into()));
    }
    state.bodies.insert(
        bid.to_string(),
        Body {
            name: b.name,
            solid: Some(out),
            mesh: None,
        },
    );
    res.modified.push(bid.to_string());
    Ok(())
}

pub fn register(r: Registry) -> Registry {
    r.with("resizehole", resizehole)
}

//! The `cylface` field: the walls of round holes or pins (1.x `'cylface'` took one), each
//! measured with `fit_cylinder`.

use egui::Ui;
use serde_json::Value;
use stl_mesh::fit::{CylKind, Cylinder, Fitter, nearest_triangle};

use super::bodies::{PickOut, ShowOut, handle_box, pt4, sel_box};
use crate::engine_link::Level;
use crate::theme::Tokens;
use crate::tools::{Ctx, Field, Values};
use crate::viewport::pick::Hit;

/// The picked holes: `values[key].items`, one `{label, d, kind}` each, beside `values.points`.
fn items(values: &Values, key: &str) -> Vec<Value> {
    values
        .get(key)
        .and_then(|v| v.get("items"))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

fn points(values: &Values) -> Vec<Value> {
    values
        .get("points")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

fn store(values: &mut Values, key: &str, items: Vec<Value>, points: Vec<Value>) {
    if let Some(first) = items.first() {
        values.insert("measured".to_owned(), first.get("d").cloned().unwrap_or(Value::Null));
        values.insert("kind".to_owned(), first.get("kind").cloned().unwrap_or(Value::Null));
        values.insert(key.to_owned(), serde_json::json!({ "items": items }));
    } else {
        values.insert(key.to_owned(), Value::Null);
        values.remove("measured");
        values.remove("kind");
    }
    values.insert("points".to_owned(), Value::Array(points));
}

pub fn show(
    ui: &mut Ui,
    tk: &Tokens,
    f: &Field,
    values: &mut Values,
    active: &mut Option<String>,
    _ctx: &Ctx,
) -> ShowOut {
    let list = items(values, f.key);
    let chips: Vec<String> = list
        .iter()
        .map(|i| i.get("label").and_then(Value::as_str).unwrap_or("Picked").to_owned())
        .collect();
    let b = sel_box(
        ui,
        tk,
        egui::Id::unique(("pick", f.key)),
        active.as_deref() == Some(f.key),
        &chips,
        "Click the wall of a round hole or pin",
    );
    let mut out = ShowOut::default();
    handle_box(&b, f.key, active, &mut out, |i| {
        let (mut list, mut pts) = (list.clone(), points(values));
        if i < list.len() {
            list.remove(i);
        }
        if i < pts.len() {
            pts.remove(i);
        }
        store(values, f.key, list, pts);
        true
    });
    out.clear_face = out.changed;
    out
}

/// `U.fmt(mm)` in millimetre mode: rounded to 3 places, no trailing zeros.
pub fn fmt_mm(x: f64) -> String {
    let r = (x * 1e3).round() / 1e3;
    format!("{r}")
}

/// `U.str(mm)`: the length in the display unit with its suffix ("5 mm", "0.1969 in").
pub fn u_str(mm: f64, inch: bool) -> String {
    format!(
        "{} {}",
        super::number::fmt_len(mm, None, inch),
        super::number::unit_name(inch)
    )
}

/// Is `pt` on the wall of `cyl`?
fn on_wall(cyl: &Cylinder, pt: [f64; 3]) -> bool {
    if let Some(bend) = &cyl.bend {
        let tol = 0.1_f64.max(0.06 * cyl.radius);
        return (stl_mesh::fit::dist_to_path(&bend.path, pt) - cyl.radius).abs() <= tol;
    }
    let ax = cyl.axis;
    let h = pt[0] * ax[0] + pt[1] * ax[1] + pt[2] * ax[2];
    let r = [
        pt[0] - h * ax[0] - cyl.center[0],
        pt[1] - h * ax[1] - cyl.center[1],
        pt[2] - h * ax[2] - cyl.center[2],
    ];
    let radial = (r[0] * r[0] + r[1] * r[1] + r[2] * r[2]).sqrt();
    let tol = 0.1_f64.max(0.06 * cyl.radius);
    (radial - cyl.radius).abs() <= tol && h >= cyl.z0 - tol && h <= cyl.z1 + tol
}

/// A click on a body: measure the round feature under it and add it to the picked holes; a
/// click on one already picked takes it off again. No cylinder there: the engine's message as
/// an error line.
pub fn feed_pick(f: &Field, values: &mut Values, hit: &Hit, ctx: &Ctx) -> PickOut {
    let Hit::Body { id, face, point, .. } = hit else {
        return PickOut::used();
    };
    let Some(b) = ctx.bodies.iter().find(|b| &b.id == id) else {
        return PickOut::used();
    };
    let m = &b.mesh;
    let v: Vec<[f32; 3]> = m.positions.chunks_exact(3).map(|p| [p[0], p[1], p[2]]).collect();
    let t: Vec<[u32; 3]> = m.triangles.chunks_exact(3).map(|p| [p[0], p[1], p[2]]).collect();
    let fitter = Fitter::new(&v, &t);
    let cyl = match fitter.fit(*face as usize, 35.0) {
        Ok(c) => c,
        Err(e) => return PickOut::said(Level::Error, e.to_string()),
    };
    let pin = cyl.kind == CylKind::Pin;
    let what = if pin { "Pin" } else { "Hole" };
    let bent = cyl.bend.is_some();
    let diameter = ((2.0 * cyl.radius) * 1e3).round() / 1e3;
    let length = ((cyl.z1 - cyl.z0) * 1e3).round() / 1e3;
    // holes are changed on one part at a time: a click on another part starts over
    let same_body = values.get("body").and_then(Value::as_str) == Some(id.as_str());
    let (mut list, mut pts) = if same_body {
        (items(values, f.key), points(values))
    } else {
        (Vec::new(), Vec::new())
    };
    pts.truncate(list.len());
    let again = pts
        .iter()
        .position(|p| super::bodies::pt_from(p).is_some_and(|p| on_wall(&cyl, p)));
    let removed = again.is_some();
    if let Some(i) = again {
        list.remove(i);
        pts.remove(i);
    } else {
        // app.js: `${what} Ø${U.str(cyl.diameter)} × ${U.str(cyl.length)} deep`
        list.push(serde_json::json!({
            "label": if bent {
                format!("Bent {} Ø{} × {} long", what.to_lowercase(), u_str(diameter, ctx.inch), u_str(length, ctx.inch))
            } else {
                format!("{what} Ø{} × {} deep", u_str(diameter, ctx.inch), u_str(length, ctx.inch))
            },
            "d": diameter,
            "kind": if pin { "pin" } else { "hole" },
        }));
        pts.push(pt4(*point));
    }
    let first = list.len() == 1 && !removed;
    let count = list.len();
    // every picked hole stays lit
    let mut tris: Vec<u32> = Vec::new();
    for p in pts.iter().filter_map(super::bodies::pt_from) {
        if let Ok(c) = fitter.fit(nearest_triangle(&v, &t, p), 35.0) {
            tris.extend(c.tris.iter().map(|&t| t as u32));
        }
    }
    tris.truncate(400_000);
    store(values, f.key, list, pts);
    values.insert("body".to_owned(), Value::from(id.clone()));
    values.remove("point");
    if first && !values.get("_sized").and_then(Value::as_bool).unwrap_or(false) {
        values.insert("diameter".to_owned(), Value::from(diameter));
        values.insert("size".to_owned(), Value::from("custom"));
    }
    let mut out = PickOut::changed();
    out.clear_face = true;
    if count > 0 {
        out.highlight = Some((id.clone(), tris));
    }
    let text = if removed {
        format!("Took that {} off the list.", what.to_lowercase())
    } else if count == 1 {
        format!(
            "Measured {} Ø{}. Type the new diameter{}, or click more holes.",
            what.to_lowercase(),
            u_str(diameter, ctx.inch),
            if pin { "" } else { " or choose Fill" }
        )
    } else {
        format!("{count} picked. Click more, or click one again to take it off.")
    };
    out.message = Some((Level::Info, text));
    // the field stays open, so the next click adds another hole
    out
}

/// What a preview of several holes says: "Changes 5 holes: 3 × Ø4 mm, 2 × Ø6 mm".
pub fn summary(info: &Value, inch: bool) -> Option<String> {
    let holes = info.get("holes")?.as_array()?;
    if holes.len() < 2 {
        return None;
    }
    let mut groups: Vec<(String, usize)> = Vec::new();
    for h in holes {
        let d = h.get("diameter")?.as_f64()?;
        let name = format!("Ø{}", u_str((d * 100.0).round() / 100.0, inch));
        match groups.iter_mut().find(|g| g.0 == name) {
            Some(g) => g.1 += 1,
            None => groups.push((name, 1)),
        }
    }
    let pins = holes
        .iter()
        .all(|h| h.get("kind").and_then(Value::as_str) == Some("pin"));
    let list: Vec<String> = groups.iter().map(|(n, c)| format!("{c} × {n}")).collect();
    Some(format!(
        "Changes {} {}: {}.",
        holes.len(),
        if pins { "pins" } else { "holes" },
        list.join(", ")
    ))
}

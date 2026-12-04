//! Fit Test: a plate with a row of holes at stepped clearances, each with its clearance cut
//! into the plate beside it, and one loose peg to try in them. (1.x `f_fittest` made the pegs
//! part of the plate, with nothing to say which hole was which: Nathan 2026-12-04.)

use serde_json::{Map, Value};
use stl_kernel::Solid;

use super::common::{apply_tool, float};
use crate::state::Body;
use crate::{Ctx, FeatureError, FeatureResult, Registry, State};

/// The numbers on the plate: block digits a 0.4 mm nozzle prints, cut `ENGRAVE` deep.
const DIGIT_W: f64 = 2.4;
const DIGIT_H: f64 = 4.4;
const STROKE: f64 = 0.7;
const ENGRAVE: f64 = 0.6;
/// The height of the peg's grip.
const GRIP_H: f64 = 3.0;

/// The clearances as they are written on the plate: all with the same number of decimals, as
/// few as show every one of them exactly (three at most).
fn labels(clearances: &[f64]) -> Vec<String> {
    let places = (0..3)
        .find(|&k| {
            let m = 10f64.powi(k);
            clearances.iter().all(|c| ((c * m).round() - c * m).abs() < 1e-6)
        })
        .unwrap_or(3) as usize;
    clearances.iter().map(|c| format!("{c:.places$}")).collect()
}

fn label_width(label: &str) -> f64 {
    let n = label.chars().count() as f64;
    let dots = label.chars().filter(|c| *c == '.').count() as f64;
    (n - dots) * DIGIT_W + dots * STROKE + (n - 1.0).max(0.0) * STROKE
}

/// The bars of a label, each `[x0, y0, x1, y1]` from the label's bottom left corner. A digit
/// is seven bars: top, middle, bottom, and an upper and a lower bar on each side.
fn label_bars(label: &str) -> Vec<[f64; 4]> {
    let (w, h, s) = (DIGIT_W, DIGIT_H, STROKE);
    let (lo, hi) = ((h - s) / 2.0, (h + s) / 2.0);
    let bar = |name: char| -> [f64; 4] {
        match name {
            'a' => [0.0, h - s, w, h],
            'g' => [0.0, lo, w, hi],
            'd' => [0.0, 0.0, w, s],
            'f' => [0.0, lo, s, h],
            'b' => [w - s, lo, w, h],
            'e' => [0.0, 0.0, s, hi],
            _ => [w - s, 0.0, w, hi],
        }
    };
    let mut out = Vec::new();
    let mut x = 0.0;
    for ch in label.chars() {
        if ch == '.' {
            out.push([x, 0.0, x + s, s]);
            x += s + s;
            continue;
        }
        let bars = match ch {
            '0' => "abcdef",
            '1' => "bc",
            '2' => "abged",
            '3' => "abgcd",
            '4' => "fgbc",
            '5' => "afgcd",
            '6' => "afgecd",
            '7' => "abc",
            '8' => "abcdefg",
            _ => "abcdfg",
        };
        for name in bars.chars() {
            let r = bar(name);
            out.push([x + r[0], r[1], x + r[2], r[3]]);
        }
        x += w + s;
    }
    out
}

/// Python's `f"{x:g}"`.
fn fmt_g(x: f64) -> String {
    if x == 0.0 {
        return if x.is_sign_negative() { "-0".into() } else { "0".into() };
    }
    let e = format!("{:.5e}", x);
    let (mant, exp) = e.split_once('e').unwrap();
    let exp: i32 = exp.parse().unwrap();
    if !(-4..6).contains(&exp) {
        let mant = if mant.contains('.') {
            mant.trim_end_matches('0').trim_end_matches('.')
        } else {
            mant
        };
        return format!("{}e{}{:02}", mant, if exp < 0 { '-' } else { '+' }, exp.abs());
    }
    let s = format!("{:.*}", (5 - exp).max(0) as usize, x);
    if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        s
    }
}

/// Python's `int(p.get("count", 6))`.
fn count_of(p: &Map<String, Value>) -> Result<i64, FeatureError> {
    let bad = || FeatureError("count must be a whole number.".into());
    match p.get("count") {
        None => Ok(6),
        Some(Value::Number(n)) => n.as_f64().map(|x| x.trunc() as i64).ok_or_else(bad),
        Some(Value::Bool(b)) => Ok(*b as i64),
        Some(Value::String(s)) => s.trim().parse::<i64>().map_err(|_| bad()),
        _ => Err(bad()),
    }
}

fn fittest(
    state: &mut State,
    fid: &str,
    p: &Map<String, Value>,
    res: &mut FeatureResult,
    _ctx: &Ctx<'_>,
) -> Result<(), FeatureError> {
    let d = float(p, "diameter", Some(8.0))?;
    let start = float(p, "start", Some(0.05))?;
    let step = float(p, "step", Some(0.05))?;
    let count = count_of(p)?;
    let t = float(p, "thickness", Some(3.0))?;
    let gap = float(p, "gap", Some(4.0))?;
    if !(d > 0.0) {
        return Err(FeatureError("Peg diameter must be more than zero.".into()));
    }
    if start < 0.0 {
        return Err(FeatureError("Clearance start can't be negative.".into()));
    }
    if !(step > 0.0) {
        return Err(FeatureError("Clearance step must be more than zero.".into()));
    }
    if count < 1 {
        return Err(FeatureError("Count must be at least 1.".into()));
    }
    if !(t > 0.0) {
        return Err(FeatureError("Plate thickness must be more than zero.".into()));
    }
    if !(gap > 0.0) {
        return Err(FeatureError("Gap must be more than zero.".into()));
    }
    let clearances: Vec<f64> = (0..count).map(|i| start + i as f64 * step).collect();
    let labels = labels(&clearances);
    let text_w = labels.iter().map(|l| label_width(l)).fold(0.0, f64::max);
    let max_hole = d + clearances[clearances.len() - 1];
    let cf = count as f64;
    // each hole has its number in front of it, so a pair is as wide as the wider of the two
    let pitch = (max_hole + gap).max(text_w + 2.0);
    let l = cf * pitch + gap;
    let w = gap + DIGIT_H + 2.0 + max_hole + gap;
    let seg = 64;
    let y_text = -w / 2.0 + gap;
    let y_hole = y_text + DIGIT_H + 2.0 + max_hole / 2.0;
    let deep = ENGRAVE.min(t / 2.0);
    let mut plate = Solid::cube([l, w, t], false).translate([-l / 2.0, -w / 2.0, 0.0]);
    let mut marks: Vec<Solid> = Vec::new();
    for (i, c) in clearances.iter().enumerate() {
        let x = -l / 2.0 + gap / 2.0 + pitch * (i as f64 + 0.5);
        let hr = (d + c) / 2.0;
        plate = plate.difference(&Solid::cylinder(t + 2.0, hr, hr, seg, false).translate([x, y_hole, -1.0]));
        let x0 = x - label_width(&labels[i]) / 2.0;
        for [ax, ay, bx, by] in label_bars(&labels[i]) {
            marks.push(Solid::cube([bx - ax, by - ay, deep + 1.0], false).translate([x0 + ax, y_text + ay, t - deep]));
        }
    }
    let plate = plate.difference(&Solid::union_all(&marks));
    // one loose peg, standing on a six-sided grip beside the plate: it prints upright, as the
    // holes do, and its tip is eased so it starts in a snug hole
    let grip_r = d / 2.0 + 3.5;
    let pin = t + 2.0;
    let ease = 0.3_f64.min(d / 8.0);
    let peg = Solid::union_all(&[
        Solid::cylinder(GRIP_H, grip_r, grip_r, 6, false),
        Solid::cylinder(pin - 0.5, d / 2.0, d / 2.0, seg, false).translate([0.0, 0.0, GRIP_H]),
        Solid::cylinder(0.5, d / 2.0, d / 2.0 - ease, seg, false).translate([0.0, 0.0, GRIP_H + pin - 0.5]),
    ])
    .translate([0.0, w / 2.0 + gap + grip_r, 0.0]);
    let name = p
        .get("body_name")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .unwrap_or("Fit Test");
    apply_tool(state, fid, plate, "new", None, name, res)?;
    let peg_id = format!("{fid}.peg");
    state.bodies.insert(
        peg_id.clone(),
        Body {
            name: format!("{name} peg"),
            solid: Some(peg),
            mesh: None,
        },
    );
    res.created.push(peg_id);
    res.info = Some(format!(
        "{count} hole{} for the \u{00d8}{} mm peg, clearances {} mm. Print both, try the peg in each hole, and read the number beside the loosest snug one.",
        if count != 1 { "s" } else { "" },
        fmt_g(d),
        clearances.iter().map(|c| fmt_g(*c)).collect::<Vec<_>>().join(", ")
    ));
    Ok(())
}

pub fn register(r: Registry) -> Registry {
    r.with("fittest", fittest)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::collections::BTreeMap;
    use stl_mesh::fit::{CylKind, Fitter};

    fn run(p: Value) -> (State, FeatureResult) {
        let mut st = State::default();
        let src = BTreeMap::new();
        let ctx = Ctx {
            sources: &src,
            preview: false,
            fins: &crate::NullHost,
        };
        let mut res = FeatureResult::default();
        fittest(&mut st, "f1", p.as_object().unwrap(), &mut res, &ctx).unwrap();
        (st, res)
    }

    /// The round holes and pins of a body, as (is it a hole, diameter) in order of size.
    fn rounds(s: &Solid) -> Vec<(bool, f64)> {
        let m = s.to_mesh();
        let v: Vec<[f32; 3]> = m.positions.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect();
        let f: Vec<[u32; 3]> = m.triangles.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect();
        let mut out: Vec<(bool, f64)> = Fitter::new(&v, &f)
            .find_all()
            .iter()
            .map(|c| (c.kind == CylKind::Hole, (c.radius * 2e3).round() / 1e3))
            .collect();
        out.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
        out
    }

    #[test]
    fn a_plate_of_numbered_holes_and_a_loose_peg() {
        let (st, res) = run(json!({"diameter":8,"start":0.05,"step":0.05,"count":3,"thickness":3,"gap":4}));
        assert_eq!(res.created, vec!["f1", "f1.peg"]);
        let plate = st.bodies["f1"].solid.as_ref().unwrap();
        let peg = st.bodies["f1.peg"].solid.as_ref().unwrap();
        assert_eq!(st.bodies["f1.peg"].name, "Fit Test peg");
        // the holes are the peg's 8 mm plus each clearance; the peg is 8 mm
        assert_eq!(rounds(plate), vec![(true, 8.05), (true, 8.1), (true, 8.15)]);
        assert_eq!(rounds(peg), vec![(false, 8.0)]);
        // three pairs 12.15 wide (hole 8.15 + gap 4) and a 4 mm margin; the plate is the gap,
        // the numbers (4.4), 2, the hole (8.15) and the gap deep
        let (l, w) = (3.0 * 12.15 + 4.0, 4.0 + 4.4 + 2.0 + 8.15 + 4.0);
        let poly = |d: f64| 32.0 * (d / 2.0) * (d / 2.0) * (std::f64::consts::TAU / 64.0).sin();
        let holes: f64 = [8.05, 8.1, 8.15].iter().map(|d| poly(*d) * 3.0).sum();
        // "0.05", "0.10" and "0.15" cut 0.6 deep: a 0 covers 7.56 mm2, a 1 3.08, a 5 6.65 and
        // the point 0.49
        let marks = (3.0 * (7.56 + 0.49) + (7.56 + 6.65) + (3.08 + 7.56) + (3.08 + 6.65)) * 0.6;
        let want = l * w * 3.0 - holes - marks;
        assert!((plate.volume() - want).abs() < 0.01, "{} vs {want}", plate.volume());
        // the two don't touch, and both sit on the bed
        let (pb, gb) = (plate.bounding_box(), peg.bounding_box());
        assert!(gb.min[1] > pb.max[1] + 3.9, "{gb:?} {pb:?}");
        assert!(pb.min[2].abs() < 1e-9 && gb.min[2].abs() < 1e-9);
        // the peg's pin stands 2 mm taller than the plate is thick, on its 3 mm grip
        assert!((gb.max[2] - 8.0).abs() < 1e-6, "{gb:?}");
        assert!(
            res.info
                .unwrap()
                .starts_with("3 holes for the \u{00d8}8 mm peg, clearances 0.05, 0.1, 0.15 mm.")
        );
    }

    #[test]
    fn the_numbers_have_as_few_decimals_as_they_need() {
        assert_eq!(labels(&[0.1, 0.2, 0.30000000000000004]), vec!["0.1", "0.2", "0.3"]);
        assert_eq!(labels(&[0.05, 0.1]), vec!["0.05", "0.10"]);
        assert_eq!(labels(&[0.0, 1.0]), vec!["0", "1"]);
        assert_eq!(labels(&[0.0125]), vec!["0.013"]);
        // a wide number spreads the holes apart: "0.05" is 3 digits, a point and 3 spaces
        assert!((label_width("0.05") - (3.0 * 2.4 + 0.7 + 3.0 * 0.7)).abs() < 1e-9);
        let (st, _) = run(json!({"diameter":3,"start":0.05,"step":0.05,"count":2,"thickness":2,"gap":2}));
        let b = st.bodies["f1"].solid.as_ref().unwrap().bounding_box();
        assert!((b.max[0] - b.min[0] - (2.0 * 12.0 + 2.0)).abs() < 1e-6, "{b:?}");
    }
}

//! Change the diameter of a fitted round hole or pin, or fill a hole (1.x
//! `meshtools.resize_round`). The checks that give messages (fill on a pin, no diameter) are
//! the caller's; here those cases return the solid unchanged.

use stl_kernel::{Frame, Solid};
use stl_mesh::fit::{Bend, CylKind, Cylinder};

use super::frames::{cross, dot};
use super::profiles::frame_matrix;
use crate::FeatureError;

type V3 = [f64; 3];

fn unit(a: V3) -> V3 {
    let n = dot(a, a).sqrt();
    [a[0] / n, a[1] / n, a[2] / n]
}

fn at(c: V3, ax: V3, d: f64) -> V3 {
    [c[0] + ax[0] * d, c[1] + ax[1] * d, c[2] + ax[2] * d]
}

/// 1.x `_inside`: is a point inside the solid (a tiny cube probe overlaps it).
fn inside(s: &Solid, pt: V3) -> bool {
    let eps = 0.05_f64;
    let probe = Solid::cube([eps; 3], true).translate(pt);
    s.intersection(&probe).volume() > 0.5 * eps.powi(3)
}

/// 1.x `_tube`: a pipe (or rod, when `r_in` is tiny) along `axis` from `z0` to `z1`.
fn tube(center: V3, axis: V3, z0: f64, z1: f64, r_in: f64, r_out: f64) -> Solid {
    let h = z1 - z0;
    if h <= 1e-6 || r_out <= 1e-6 {
        return Solid::union_all(&[]);
    }
    let mut t = Solid::cylinder(h, r_out, r_out, 128, false);
    if r_in > 1e-6 {
        t = t.difference(&Solid::cylinder(h + 2.0, r_in, r_in, 128, false).translate([0.0, 0.0, -1.0]));
    }
    let axis = unit(axis);
    let rf = if axis[0].abs() < 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let ex = unit(cross(axis, rf));
    let ey = cross(axis, ex);
    let o = at(center, axis, z0);
    t.transform(frame_matrix(&Frame {
        o,
        x: ex,
        y: ey,
        n: axis,
    }))
}

/// A round bar of radius `r` along `path`, carried on past each end by `ext`.
fn bar(path: &[V3], bend: &Bend, r: f64, ext: [f64; 2]) -> Result<Solid, FeatureError> {
    let (out0, out1) = (bend.ends[0].tangent, bend.ends[1].tangent);
    let mut pts = path.to_vec();
    if ext[0] > 0.0 {
        pts.insert(0, at(path[0], out0, ext[0]));
    }
    if ext[1] > 0.0 {
        pts.push(at(path[path.len() - 1], out1, ext[1]));
    }
    let lp: Vec<[f64; 2]> = (0..128)
        .map(|k| {
            let a = k as f64 / 128.0 * std::f64::consts::TAU;
            [r * a.cos(), r * a.sin()]
        })
        .collect();
    let t0 = [-out0[0], -out0[1], -out0[2]];
    let rf = if t0[0].abs() < 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let x = unit(cross(t0, rf));
    crate::features::sweep::tube(&lp, &pts, t0, out1, x, t0)
        .map_err(|_| FeatureError("That size doesn't fit round the bends of this one. Try a smaller change.".into()))
}

/// The tightest the path turns, as the radius of the turn.
fn tightest_turn(path: &[V3], span: f64) -> f64 {
    let dir = |i: usize| {
        let d = [
            path[i + 1][0] - path[i][0],
            path[i + 1][1] - path[i][1],
            path[i + 1][2] - path[i][2],
        ];
        (unit(d), dot(d, d).sqrt())
    };
    let mut best = f64::INFINITY;
    for i in 0..path.len() - 1 {
        let (d0, l0) = dir(i);
        let mut run = l0 / 2.0;
        for j in i + 1..path.len() - 1 {
            let (d1, l1) = dir(j);
            run += l1 / 2.0;
            if run >= span {
                let turn = dot(d0, d1).clamp(-1.0, 1.0).acos();
                if turn > 1e-6 {
                    best = best.min(run / turn);
                }
                break;
            }
            run += l1 / 2.0;
        }
    }
    best
}

/// A bent hole or pin (a sweep): the same changes as a straight one, with bars that follow its
/// path. Material is added up to the flat faces the wall stops on, and cut on past an open end.
fn resize_bent(
    s: &Solid,
    cyl: &Cylinder,
    bend: &Bend,
    diameter: Option<f64>,
    fill: bool,
) -> Result<Solid, FeatureError> {
    let path = &bend.path;
    let r0 = cyl.radius;
    let delta = 0.02_f64.max(r0 * 0.01);
    let hole = cyl.kind == CylKind::Hole;
    let what = if hole { "hole" } else { "pin" };
    let r1 = match diameter {
        _ if fill => 0.0,
        Some(d) if d > 0.0 => d / 2.0,
        _ => return Ok(s.clone()),
    };
    if fill && !hole {
        return Ok(s.clone());
    }
    if !fill && (r1 - r0).abs() < 1e-4 {
        return Ok(s.clone());
    }
    // the outside and the inside of the ring of material to add or to cut away
    // The path is read back from the wall and can be a few hundredths of a millimetre out, more
    // near an end that meets a face at a slant. So a wider hole is cut as the whole new bore
    // (a ring would leave a skin of the old wall where the path is out), and added material
    // reaches `lap` into the old wall so no gap is left between the two.
    let lap = delta.max(0.1);
    let (r_out, r_in, cutting) = match (hole, fill, r1 < r0) {
        (true, true, _) => (r0 + lap, 0.0, false),
        (true, false, true) => (r0 + lap, r1, false),
        (true, false, false) => (r1, 0.0, true),
        (false, _, true) => (r0 + lap + 0.5, r1, true),
        (false, _, false) => (r1, (r0 - lap).max(0.0), false),
    };
    let room = tightest_turn(path, r0.max(0.5));
    if r_out >= 0.95 * room {
        return Err(FeatureError(format!(
            "This {what} bends too tightly for that size. The most it can be is about Ø{:.1}.",
            (1.8 * room - if hole { 0.0 } else { 2.0 * (delta + 0.5) }).max(0.0)
        )));
    }
    let ends = [(path[0], &bend.ends[0]), (path[path.len() - 1], &bend.ends[1])];
    // how far the ring runs past each end, and whether it is then cut back to the face there
    let mut ext = [0.0; 2];
    let mut flush = [false; 2];
    for (k, (pt, e)) in ends.iter().enumerate() {
        let open = !inside(s, at(*pt, e.tangent, e.reach + 0.3));
        if cutting && open {
            ext[k] = e.reach + 0.5;
        } else if e.plane.is_some() {
            ext[k] = e.reach + 0.5;
            flush[k] = true;
        } else if !cutting {
            ext[k] = e.reach;
        }
    }
    let mut ring = bar(path, bend, r_out, ext)?;
    if r_in > 1e-6 {
        ring = ring.difference(&bar(path, bend, r_in, [ext[0] + 1.0, ext[1] + 1.0])?);
    }
    for (k, (pt, e)) in ends.iter().enumerate() {
        let Some(n) = e.plane.filter(|_| flush[k]) else {
            continue;
        };
        // what stands out past the face, taken off with a disc there (not the whole plane: the
        // path may come back through it somewhere else)
        let rf = if n[0].abs() < 0.9 {
            [1.0, 0.0, 0.0]
        } else {
            [0.0, 1.0, 0.0]
        };
        let x = unit(cross(n, rf));
        // (tall enough for a ring that meets the face at a slant: its far corner stands
        // out by the run past the end and by up to its own radius)
        let disc = Solid::cylinder(
            ext[k] + r_out + 1.0,
            2.0 * r_out + ext[k] + 1.0,
            2.0 * r_out + ext[k] + 1.0,
            64,
            false,
        )
        .transform(frame_matrix(&Frame {
            o: *pt,
            x,
            y: cross(n, x),
            n,
        }));
        ring = ring.difference(&disc);
    }
    Ok(if cutting { s.difference(&ring) } else { s.union(&ring) })
}

pub fn resize_round(s: &Solid, cyl: &Cylinder, diameter: Option<f64>, fill: bool) -> Result<Solid, FeatureError> {
    if let Some(bend) = &cyl.bend {
        return resize_bent(s, cyl, bend, diameter, fill);
    }
    Ok(resize_straight(s, cyl, diameter, fill))
}

fn resize_straight(s: &Solid, cyl: &Cylinder, diameter: Option<f64>, fill: bool) -> Solid {
    let (c, ax) = (cyl.center, cyl.axis);
    let r0 = cyl.radius;
    let (z0, z1) = (cyl.z0, cyl.z1);
    let delta = 0.02_f64.max(r0 * 0.01);
    if fill {
        if cyl.kind != CylKind::Hole {
            return s.clone();
        }
        return s.union(&tube(c, ax, z0, z1, 0.0, r0 + delta));
    }
    let d = match diameter {
        Some(d) if d > 0.0 => d,
        _ => return s.clone(),
    };
    let r1 = d / 2.0;
    if (r1 - r0).abs() < 1e-4 {
        return s.clone();
    }
    if cyl.kind == CylKind::Hole {
        if r1 < r0 {
            return s.union(&tube(c, ax, z0, z1, r1, r0 + delta));
        }
        // open ends get cut slightly past the surface; a blind hole keeps its bottom
        let (mut lo, mut hi) = (z0, z1);
        if !inside(s, at(c, ax, z0 - 0.3)) {
            lo -= 0.5;
        }
        if !inside(s, at(c, ax, z1 + 0.3)) {
            hi += 0.5;
        }
        return s.difference(&tube(c, ax, lo, hi, (r0 - delta).max(0.0), r1));
    }
    // pin
    if r1 < r0 {
        let hi = z1 + if !inside(s, at(c, ax, z1 + 0.3)) { 0.5 } else { 0.0 };
        let lo = z0 - if !inside(s, at(c, ax, z0 - 0.3)) { 0.5 } else { 0.0 };
        return s.difference(&tube(c, ax, lo, hi, r1, r0 + delta + 0.5));
    }
    s.union(&tube(c, ax, z0, z1, (r0 - delta).max(0.0), r1))
}

//! Round holes and pins: find the triangle nearest a click and recognise the cylinder around
//! it (1.x `meshtools.nearest_triangle` / `fit_cylinder`).

use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};

use crate::MeshError;
use crate::refs::fit_circle;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CylKind {
    Hole,
    Pin,
}

/// A fitted round hole or pin: the axis runs from `z0` to `z1` measured from `center`.
#[derive(Debug, Clone)]
pub struct Cylinder {
    pub center: [f64; 3],
    pub axis: [f64; 3],
    pub radius: f64,
    pub z0: f64,
    pub z1: f64,
    pub kind: CylKind,
    pub tris: Vec<usize>,
    pub cover: f64,
    /// Set for a hole or pin that follows a curve (a sweep): `center` is then the start of
    /// its path, `axis` points to the other end, and `z1 - z0` is the length along the path.
    pub bend: Option<Bend>,
}

/// The path down the middle of a bent hole or pin.
#[derive(Debug, Clone)]
pub struct Bend {
    pub path: Vec<[f64; 3]>,
    /// The start and the end of the path.
    pub ends: [BendEnd; 2],
}

#[derive(Debug, Clone)]
pub struct BendEnd {
    /// The way the path runs on past this end.
    pub tangent: [f64; 3],
    /// The flat face the wall stops on, when its rim is flat: the face's normal, pointing the
    /// way of `tangent`. The face passes through the path's end.
    pub plane: Option<[f64; 3]>,
    /// How far the wall reaches past the path's end (nothing where the end is square).
    pub reach: f64,
}

type V3 = [f64; 3];

fn p(v: &[[f32; 3]], i: u32) -> V3 {
    let a = v[i as usize];
    [a[0] as f64, a[1] as f64, a[2] as f64]
}

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn unit(a: V3) -> V3 {
    let n = dot(a, a).sqrt();
    if n == 0.0 { a } else { [a[0] / n, a[1] / n, a[2] / n] }
}

fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn mul(a: V3, k: f64) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}

fn len(a: V3) -> f64 {
    dot(a, a).sqrt()
}

/// How far `q` is from the line of points `path`.
pub fn dist_to_path(path: &[[f64; 3]], q: [f64; 3]) -> f64 {
    let mut best = f64::INFINITY;
    for w in path.windows(2) {
        let d = sub(w[1], w[0]);
        let l2 = dot(d, d);
        let t = if l2 > 0.0 {
            (dot(sub(q, w[0]), d) / l2).clamp(0.0, 1.0)
        } else {
            0.0
        };
        best = best.min(len(sub(q, add(w[0], mul(d, t)))));
    }
    best
}

/// The direction `pts` sets off in, read over a stretch about `span` long so that one uneven
/// point doesn't tilt it, and carried back to the first point the way the path is turning.
fn start_dir(pts: &[V3], span: f64) -> V3 {
    // the first point at least half a span on, and the first a whole span on
    let mut run = 0.0;
    let (mut i1, mut i2) = (0, 0);
    for k in 1..pts.len() {
        run += len(sub(pts[k], pts[k - 1]));
        if i1 == 0 {
            if run >= span / 2.0 {
                i1 = k;
            }
        } else if run >= span {
            i2 = k;
            break;
        }
    }
    if i1 == 0 {
        return unit(sub(pts[pts.len() - 1], pts[0]));
    }
    let d0 = sub(pts[i1], pts[0]);
    if i2 == 0 {
        return unit(d0);
    }
    let d1 = sub(pts[i2], pts[i1]);
    let (l0, l1) = (len(d0), len(d1));
    let (u0, u1) = (unit(d0), unit(d1));
    unit(sub(u0, mul(sub(u1, u0), l0 / (l0 + l1))))
}

/// The directions a path runs at its start and at its end.
pub fn end_dirs(path: &[[f64; 3]], span: f64) -> ([f64; 3], [f64; 3]) {
    let back: Vec<V3> = path.iter().rev().copied().collect();
    (start_dir(path, span), mul(start_dir(&back, span), -1.0))
}

/// The square of the distance from `q` to the triangle `a b c` (Ericson, Real-Time Collision
/// Detection 5.1.5).
fn dist2_to_triangle(q: V3, a: V3, b: V3, c: V3) -> f64 {
    let (ab, ac, aq) = (sub(b, a), sub(c, a), sub(q, a));
    let (d1, d2) = (dot(ab, aq), dot(ac, aq));
    let at = |u: f64, w: f64| {
        let r = [
            q[0] - a[0] - ab[0] * u - ac[0] * w,
            q[1] - a[1] - ab[1] * u - ac[1] * w,
            q[2] - a[2] - ab[2] * u - ac[2] * w,
        ];
        dot(r, r)
    };
    if d1 <= 0.0 && d2 <= 0.0 {
        return at(0.0, 0.0);
    }
    let bq = sub(q, b);
    let (d3, d4) = (dot(ab, bq), dot(ac, bq));
    if d3 >= 0.0 && d4 <= d3 {
        return at(1.0, 0.0);
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        return at(d1 / (d1 - d3), 0.0);
    }
    let cq = sub(q, c);
    let (d5, d6) = (dot(ab, cq), dot(ac, cq));
    if d6 >= 0.0 && d5 <= d6 {
        return at(0.0, 1.0);
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        return at(0.0, d2 / (d2 - d6));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        return at(1.0 - w, w);
    }
    let den = va + vb + vc;
    if den == 0.0 {
        return at(0.0, 0.0);
    }
    at(vb / den, vc / den)
}

/// The index of the triangle closest to `point` (the first, on a tie). 1.x compared triangle
/// centres, which goes wrong on the long thin triangles of a hole's wall: a click near the rim
/// is closer to the centre of a triangle of the flat face beside it than to the centre of the
/// wall triangle it is on, and the hole then "isn't round".
pub fn nearest_triangle(v: &[[f32; 3]], f: &[[u32; 3]], point: [f64; 3]) -> usize {
    let mut best = 0;
    let mut bd = f64::INFINITY;
    for (i, t) in f.iter().enumerate() {
        let d2 = dist2_to_triangle(point, p(v, t[0]), p(v, t[1]), p(v, t[2]));
        if d2 < bd {
            bd = d2;
            best = i;
        }
    }
    best
}

/// Eigen-decomposition of a symmetric 3x3 matrix (Jacobi): eigenvalues ascending, with the
/// matching unit eigenvectors as `vecs[k]`.
fn eigh(m: [[f64; 3]; 3]) -> ([f64; 3], [V3; 3]) {
    let mut a = m;
    let mut v = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    for _ in 0..60 {
        let off = a[0][1].abs() + a[0][2].abs() + a[1][2].abs();
        if off < 1e-300 {
            break;
        }
        for (i, j) in [(0, 1), (0, 2), (1, 2)] {
            if a[i][j].abs() < 1e-300 {
                continue;
            }
            let theta = (a[j][j] - a[i][i]) / (2.0 * a[i][j]);
            let t = theta.signum() / (theta.abs() + (theta * theta + 1.0).sqrt());
            let t = if theta == 0.0 { 1.0 } else { t };
            let c = 1.0 / (t * t + 1.0).sqrt();
            let s = t * c;
            for k in 0..3 {
                let (aki, akj) = (a[k][i], a[k][j]);
                a[k][i] = c * aki - s * akj;
                a[k][j] = s * aki + c * akj;
            }
            for k in 0..3 {
                let (aik, ajk) = (a[i][k], a[j][k]);
                a[i][k] = c * aik - s * ajk;
                a[j][k] = s * aik + c * ajk;
            }
            for k in 0..3 {
                let (vki, vkj) = (v[k][i], v[k][j]);
                v[k][i] = c * vki - s * vkj;
                v[k][j] = s * vki + c * vkj;
            }
        }
    }
    let mut idx = [0usize, 1, 2];
    idx.sort_by(|&x, &y| a[x][x].partial_cmp(&a[y][y]).unwrap_or(std::cmp::Ordering::Equal));
    let vals = [a[idx[0]][idx[0]], a[idx[1]][idx[1]], a[idx[2]][idx[2]]];
    let vecs = [0, 1, 2].map(|r| unit([v[0][idx[r]], v[1][idx[r]], v[2][idx[r]]]));
    (vals, vecs)
}

fn percentile(sorted: &[f64], q: f64) -> f64 {
    let n = sorted.len();
    if n == 0 {
        return 0.0;
    }
    let pos = q / 100.0 * (n - 1) as f64;
    let lo = pos.floor() as usize;
    let hi = (lo + 1).min(n - 1);
    sorted[lo] + (sorted[hi] - sorted[lo]) * (pos - lo as f64)
}

fn msg(s: &str) -> MeshError {
    MeshError::Message(s.to_string())
}

/// The smooth-surface angle a click starts with, and the wider one tried for a hole drawn with
/// few sides (eight sides turn 45 degrees from one to the next).
const SMOOTH: f64 = 35.0;
const COARSE: f64 = 50.0;

/// One rim of a bent wall: where it stops on a face.
struct Rim {
    root: usize,
    length: f64,
    /// The middle of the rim.
    mid: V3,
    /// How far along the path it is.
    along: f64,
    points: Vec<usize>,
}

/// A mesh prepared for finding round holes and pins: triangle normals, areas and neighbours
/// are worked out once, then any number of holes can be fitted.
pub struct Fitter<'a> {
    v: &'a [[f32; 3]],
    f: &'a [[u32; 3]],
    nrm: Vec<V3>,
    area: Vec<f64>,
    /// The triangles across each edge, with the cosine of the angle between the two normals.
    adj: Vec<Vec<(usize, f64)>>,
}

impl<'a> Fitter<'a> {
    pub fn new(v: &'a [[f32; 3]], f: &'a [[u32; 3]]) -> Fitter<'a> {
        let nf = f.len();
        let mut nrm = Vec::with_capacity(nf);
        let mut area = Vec::with_capacity(nf);
        for t in f {
            let (a, b, c) = (p(v, t[0]), p(v, t[1]), p(v, t[2]));
            let n = cross(sub(b, a), sub(c, a));
            let l = dot(n, n).sqrt();
            nrm.push(if l > 0.0 {
                [n[0] / l, n[1] / l, n[2] / l]
            } else {
                [0.0; 3]
            });
            area.push(l / 2.0);
        }
        // triangles that share an edge
        let mut edges: Vec<(u32, u32, usize)> = Vec::with_capacity(nf * 3);
        for (i, t) in f.iter().enumerate() {
            for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                edges.push((a.min(b), a.max(b), i));
            }
        }
        edges.sort();
        let mut adj: Vec<Vec<(usize, f64)>> = vec![Vec::new(); nf];
        for w in edges.windows(2) {
            if w[0].0 == w[1].0 && w[0].1 == w[1].1 {
                let (a, b) = (w[0].2, w[1].2);
                let c = dot(nrm[a], nrm[b]);
                adj[a].push((b, c));
                adj[b].push((a, c));
            }
        }
        Fitter { v, f, nrm, area, adj }
    }

    /// The triangles reached from `tri` across edges that turn by no more than `max_angle`
    /// degrees, staying on triangles `keep` allows. `seen` marks them.
    fn grow(&self, tri: usize, max_angle: f64, seen: &mut [bool], keep: &dyn Fn(usize) -> bool) -> Vec<usize> {
        let cos_t = max_angle.to_radians().cos();
        let mut region = Vec::new();
        let mut q = VecDeque::new();
        seen[tri] = true;
        q.push_back(tri);
        while let Some(i) = q.pop_front() {
            region.push(i);
            for &(j, c) in &self.adj[i] {
                if c >= cos_t && !seen[j] && keep(j) {
                    seen[j] = true;
                    q.push_back(j);
                }
            }
        }
        region
    }

    /// The direction the normals of `region` all lie across: the axis of a round wall.
    fn axis_of(&self, region: &[usize]) -> ([f64; 3], [V3; 3]) {
        let mut m = [[0.0; 3]; 3];
        for &i in region {
            for r in 0..3 {
                for c in 0..3 {
                    m[r][c] += self.nrm[i][r] * self.area[i] * self.nrm[i][c];
                }
            }
        }
        eigh(m)
    }

    /// Is this set of triangles the wall of a round hole or pin?
    fn fit_region(&self, mut region: Vec<usize>) -> Result<Cylinder, MeshError> {
        let (v, f) = (self.v, self.f);
        if region.len() < 6 {
            return Err(msg("Click the curved wall of a round hole or pin."));
        }
        let (evals, evecs) = self.axis_of(&region);
        let axis = evecs[0];
        if evals[0] > 0.08 * evals[1] || evals[1] < 0.25 * evals[2] {
            return Err(msg(
                "That surface isn't round like a hole or pin. Click the curved wall itself.",
            ));
        }
        let rf = if axis[0].abs() < 0.9 {
            [1.0, 0.0, 0.0]
        } else {
            [0.0, 1.0, 0.0]
        };
        let ex = unit(cross(axis, rf));
        let ey = cross(axis, ex);
        let mut vi: Vec<u32> = region.iter().flat_map(|&i| f[i]).collect();
        vi.sort_unstable();
        vi.dedup();
        let pts: Vec<V3> = vi.iter().map(|&i| p(v, i)).collect();
        let p2: Vec<[f64; 2]> = pts.iter().map(|q| [dot(*q, ex), dot(*q, ey)]).collect();
        let (cx, cy, r) = fit_circle(&p2);
        if r <= 0.0 {
            return Err(msg("Couldn't measure that surface."));
        }
        let mut dev: Vec<f64> = p2.iter().map(|q| ((q[0] - cx).hypot(q[1] - cy) - r).abs()).collect();
        dev.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        if percentile(&dev, 90.0) > 0.05_f64.max(0.04 * r) {
            return Err(msg("That surface isn't a clean cylinder, so it can't be resized."));
        }
        // how much of the way round the surface goes: each triangle covers the arc between its
        // corners (1.x marked the corners alone, which left a hole of few sides looking open)
        let mut bins = [false; 36];
        let bin_of = |i: u32| {
            let q = p(v, i);
            let ang = (dot(q, ey) - cy).atan2(dot(q, ex) - cx);
            (ang + std::f64::consts::PI) / (2.0 * std::f64::consts::PI) * 36.0
        };
        for &i in &region {
            let mut a = f[i].map(bin_of);
            a.sort_by(|x, y| x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal));
            // the arc is what is left of the circle after the widest gap between corners
            let gaps = [a[1] - a[0], a[2] - a[1], a[0] + 36.0 - a[2]];
            let (from, to) = if gaps[2] >= gaps[0] && gaps[2] >= gaps[1] {
                (a[0], a[2])
            } else if gaps[0] >= gaps[1] {
                (a[1], a[0] + 36.0)
            } else {
                (a[2], a[1] + 36.0)
            };
            let mut k = from.floor() as usize;
            while (k as f64) <= to {
                bins[k % 36] = true;
                k += 1;
            }
        }
        let cover = bins.iter().filter(|b| **b).count() as f64 / 36.0;
        if cover < 0.5 {
            return Err(msg(
                "Only part of a round surface was found. Click the wall of a full hole or pin.",
            ));
        }
        let zs: Vec<f64> = pts.iter().map(|q| dot(*q, axis)).collect();
        let z0 = zs.iter().cloned().fold(f64::INFINITY, f64::min);
        let z1 = zs.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        let center = [
            cx * ex[0] + cy * ey[0],
            cx * ex[1] + cy * ey[1],
            cx * ex[2] + cy * ey[2],
        ];
        let mut s = 0.0;
        for &i in &region {
            let t = f[i];
            let (a, b, c) = (p(v, t[0]), p(v, t[1]), p(v, t[2]));
            let tc = [
                (a[0] + b[0] + c[0]) / 3.0,
                (a[1] + b[1] + c[1]) / 3.0,
                (a[2] + b[2] + c[2]) / 3.0,
            ];
            let h = dot(tc, axis);
            let radial = [
                tc[0] - h * axis[0] - center[0],
                tc[1] - h * axis[1] - center[1],
                tc[2] - h * axis[2] - center[2],
            ];
            s += dot(radial, self.nrm[i]);
        }
        let kind = if s / (region.len() as f64) < 0.0 {
            CylKind::Hole
        } else {
            CylKind::Pin
        };
        region.sort_unstable();
        Ok(Cylinder {
            center,
            axis,
            radius: r,
            z0,
            z1,
            kind,
            tris: region,
            cover,
            bend: None,
        })
    }

    /// Is this set of triangles the wall of a round hole or pin that follows a curve, as a
    /// sweep cuts? The path down its middle is found from the wall: every point of a round wall
    /// is one radius from the path, straight along the wall's normal.
    fn fit_bend(&self, region: &[usize]) -> Option<Cylinder> {
        let (v, f) = (self.v, self.f);
        if region.len() < 12 {
            return None;
        }
        let mut vi: Vec<u32> = region.iter().flat_map(|&i| f[i]).collect();
        vi.sort_unstable();
        vi.dedup();
        let local = |g: u32| vi.binary_search(&g).unwrap_or(0);
        let n = vi.len();
        let q: Vec<V3> = vi.iter().map(|&i| p(v, i)).collect();
        let mut vn = vec![[0.0; 3]; n];
        let mut edges: Vec<(usize, usize)> = Vec::with_capacity(region.len() * 3);
        for &i in region {
            let t = f[i].map(local);
            for k in t {
                vn[k] = add(vn[k], mul(self.nrm[i], self.area[i]));
            }
            for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                edges.push((a.min(b), a.max(b)));
            }
        }
        for x in vn.iter_mut() {
            *x = unit(*x);
        }
        edges.sort_unstable();
        // the rim: edges with the wall on one side only
        let mut rim: Vec<(usize, usize)> = Vec::new();
        let mut uniq: Vec<(usize, usize)> = Vec::new();
        let mut k = 0;
        while k < edges.len() {
            let mut j = k + 1;
            while j < edges.len() && edges[j] == edges[k] {
                j += 1;
            }
            if j - k == 1 {
                rim.push(edges[k]);
            }
            uniq.push(edges[k]);
            k = j;
        }
        // the radius that brings neighbouring points to the same place on the path; its sign
        // says which side of the wall the path is on
        let (mut num, mut den) = (0.0, 0.0);
        for &(a, b) in &uniq {
            let dn = sub(vn[a], vn[b]);
            num -= dot(sub(q[a], q[b]), dn);
            den += dot(dn, dn);
        }
        if den < 1e-9 {
            return None;
        }
        let r_signed = num / den;
        let r0 = r_signed.abs();
        if r0 < 0.05 {
            return None;
        }
        let kind = if r_signed > 0.0 { CylKind::Hole } else { CylKind::Pin };
        let c: Vec<V3> = (0..n).map(|i| add(q[i], mul(vn[i], r_signed))).collect();
        // how far along the path each point is: the shortest way through the wall, measured
        // between the path points (going round the wall costs nothing)
        let mut nb: Vec<Vec<(usize, f64)>> = vec![Vec::new(); n];
        for &(a, b) in &uniq {
            let d = len(sub(c[a], c[b]));
            nb[a].push((b, d));
            nb[b].push((a, d));
        }
        let walk = |from: usize| -> Vec<f64> {
            let mut d = vec![f64::INFINITY; n];
            let mut heap = BinaryHeap::new();
            d[from] = 0.0;
            heap.push(Reverse((0u64, from)));
            while let Some(Reverse((bits, i))) = heap.pop() {
                if f64::from_bits(bits) > d[i] {
                    continue;
                }
                for &(j, w) in &nb[i] {
                    let nd = d[i] + w;
                    if nd < d[j] {
                        d[j] = nd;
                        heap.push(Reverse((nd.to_bits(), j)));
                    }
                }
            }
            d
        };
        let far = |d: &[f64]| {
            let mut best = 0;
            for (i, x) in d.iter().enumerate() {
                if x.is_finite() && *x > d[best] {
                    best = i;
                }
            }
            best
        };
        let s = walk(far(&walk(0)));
        let total = s[far(&s)];
        if total < r0 {
            return None;
        }
        // the path: the points averaged in short steps along it
        let w = (r0 / 8.0).max(total / 600.0);
        // points in step with each other (a ring of the wall) stay together; a spread-out wall
        // is cut into steps `w` long
        let mut order: Vec<usize> = (0..n).filter(|&i| s[i].is_finite()).collect();
        order.sort_by(|&a, &b| s[a].partial_cmp(&s[b]).unwrap_or(std::cmp::Ordering::Equal));
        let mut members: Vec<Vec<usize>> = Vec::new();
        let (mut from, mut prev) = (f64::NEG_INFINITY, f64::NEG_INFINITY);
        for i in order {
            if s[i] - prev > w / 4.0 || s[i] - from > w {
                members.push(Vec::new());
                from = s[i];
            }
            prev = s[i];
            if let Some(m) = members.last_mut() {
                m.push(i);
            }
        }
        let rough: Vec<V3> = members
            .iter()
            .map(|m| mul(m.iter().fold([0.0; 3], |a, &i| add(a, c[i])), 1.0 / m.len() as f64))
            .collect();
        let np = rough.len();
        if np < 3 {
            return None;
        }
        // each step again from the wall's own points there, as the middle of the circle they
        // lie on: that doesn't lean on the normals. `ex` is carried along so angles round the
        // path mean the same from step to step.
        let mut pts = rough.clone();
        let mut radii: Vec<f64> = Vec::new();
        let mut around: Vec<[bool; 12]> = Vec::with_capacity(np);
        let mut ex = [0.0; 3];
        for k in 0..np {
            let t = unit(sub(rough[(k + 1).min(np - 1)], rough[k.saturating_sub(1)]));
            ex = sub(ex, mul(t, dot(ex, t)));
            if len(ex) < 1e-6 {
                let rf = if t[0].abs() < 0.9 {
                    [1.0, 0.0, 0.0]
                } else {
                    [0.0, 1.0, 0.0]
                };
                ex = cross(t, rf);
            }
            ex = unit(ex);
            let ey = cross(t, ex);
            let p2: Vec<[f64; 2]> = members[k]
                .iter()
                .map(|&i| {
                    let d = sub(q[i], rough[k]);
                    [dot(d, ex), dot(d, ey)]
                })
                .collect();
            let mut bins = [false; 12];
            for a in &p2 {
                let ang = a[1].atan2(a[0]) + std::f64::consts::PI;
                bins[((ang / std::f64::consts::TAU * 12.0) as usize).min(11)] = true;
            }
            around.push(bins);
            if p2.len() >= 6 && bins.iter().filter(|b| **b).count() >= 6 {
                let (cx, cy, r) = fit_circle(&p2);
                if r > 0.5 * r0 && r < 1.5 * r0 && cx.hypot(cy) < 0.5 * r0 {
                    pts[k] = add(rough[k], add(mul(ex, cx), mul(ey, cy)));
                    radii.push(r);
                }
            }
        }
        // how much of the way round the wall goes, over stretches about a radius long
        let mut covers: Vec<f64> = around
            .chunks(8)
            .map(|g| (0..12).filter(|&b| g.iter().any(|x| x[b])).count() as f64 / 12.0)
            .collect();
        covers.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let cover = percentile(&covers, 50.0);
        if cover < 0.5 {
            return None;
        }
        radii.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let radius = if radii.is_empty() { r0 } else { percentile(&radii, 50.0) };
        // the rims at the two ends: the middle of a rim is on the path, and exactly on the
        // face the wall stops at
        let mut root: Vec<usize> = (0..n).collect();
        fn find(root: &mut [usize], mut i: usize) -> usize {
            while root[i] != i {
                root[i] = root[root[i]];
                i = root[i];
            }
            i
        }
        for &(a, b) in &rim {
            let (ra, rb) = (find(&mut root, a), find(&mut root, b));
            root[ra] = rb;
        }
        let mut rims: Vec<Rim> = Vec::new();
        for &(a, b) in &rim {
            let r = find(&mut root, a);
            let l = len(sub(q[a], q[b]));
            let k = match rims.iter().position(|x| x.root == r) {
                Some(k) => k,
                None => {
                    rims.push(Rim {
                        root: r,
                        length: 0.0,
                        mid: [0.0; 3],
                        along: 0.0,
                        points: Vec::new(),
                    });
                    rims.len() - 1
                }
            };
            let e = &mut rims[k];
            e.length += l;
            e.mid = add(e.mid, mul(add(q[a], q[b]), l / 2.0));
            e.along += (s[a] + s[b]) / 2.0 * l;
            e.points.extend([a, b]);
        }
        rims.retain(|e| e.length > 0.0);
        for e in rims.iter_mut() {
            e.mid = mul(e.mid, 1.0 / e.length);
            e.along /= e.length;
            e.points.sort_unstable();
            e.points.dedup();
        }
        let by = |a: &&Rim, b: &&Rim| a.along.partial_cmp(&b.along).unwrap_or(std::cmp::Ordering::Equal);
        let first = rims.iter().filter(|e| e.along < 3.0 * w).min_by(by);
        let last = rims
            .iter()
            .filter(|e| e.along > total - 3.0 * w && first.is_none_or(|a| a.root != e.root))
            .max_by(by);
        // The flat face a rim lies in (its normal), if it is flat.
        let rim_plane = |e: &Rim| -> Option<V3> {
            let mut m = [[0.0; 3]; 3];
            for &i in &e.points {
                let d = sub(q[i], e.mid);
                for r in 0..3 {
                    for c in 0..3 {
                        m[r][c] += d[r] * d[c];
                    }
                }
            }
            let nrm = eigh(m).1[0];
            let tol = 0.005_f64.max(0.002 * radius);
            e.points
                .iter()
                .all(|&i| dot(sub(q[i], e.mid), nrm).abs() <= tol)
                .then_some(nrm)
        };
        // A wall that stops on a slanted face reaches further on one side than the other. The
        // steps read from that part of the wall are part-rings and land off the middle, and the
        // middle of the rim itself is off too when the hole is curving there. So towards a flat
        // end only the steps with wall all the way round count, and the path is carried on from
        // them, along its own curve, to the face.
        let whole: Vec<bool> = around.iter().map(|b| b.iter().filter(|x| **x).count() >= 11).collect();
        let planes = [first.and_then(&rim_plane), last.and_then(&rim_plane)];
        let lo = match planes[0] {
            Some(_) => (0..np).find(|&k| whole[k] && whole.get(k + 1).copied().unwrap_or(false)),
            None => Some(0),
        };
        let hi = match planes[1] {
            Some(_) => (0..np).rev().find(|&k| whole[k] && k > 0 && whole[k - 1]),
            None => Some(np - 1),
        };
        let (Some(lo), Some(hi)) = (lo, hi) else { return None };
        if hi < lo + 2 {
            return None;
        }
        let mut path: Vec<V3> = Vec::with_capacity(np + 8);
        for x in &pts[lo..=hi] {
            if path.last().is_none_or(|l| len(sub(*x, *l)) >= w / 2.0) {
                path.push(*x);
            }
        }
        // the path's last point, a point about `span` before it and one as far again
        let back = |path: &[V3], span: f64| -> Option<(V3, V3, V3)> {
            let n = path.len();
            let (mut run, mut b) = (0.0, None);
            for k in (0..n - 1).rev() {
                run += len(sub(path[k + 1], path[k]));
                if b.is_none() && run >= span {
                    b = Some(path[k]);
                } else if b.is_some() && run >= 2.0 * span {
                    return Some((path[n - 1], b?, path[k]));
                }
            }
            None
        };
        // carry the end of `path` on along the circle through its last stretch (a straight line
        // when that stretch is straight) until it meets the plane through `on` with normal `nrm`
        let carry_on = |path: &mut Vec<V3>, on: V3, nrm: V3| -> bool {
            let Some((a, b, c)) = back(path, radius.max(3.0 * w)) else {
                return false;
            };
            let side = |x: V3| dot(sub(x, on), nrm);
            let (ab, bc) = (sub(a, b), sub(b, c));
            let axis = cross(bc, ab);
            let turn = len(axis) / (len(ab) * len(bc)).max(1e-12);
            // the middle of the circle through c, b, a: where the bisectors of ab and bc meet
            let middle = (turn > 1e-4).then(|| {
                let ax = unit(axis);
                let (m1, m2) = (mul(add(a, b), 0.5), mul(add(b, c), 0.5));
                let (d1, d2) = (cross(ax, ab), cross(ax, bc));
                // m1 + t d1 = m2 + u d2, solved across d2
                let nrm2 = cross(ax, d2);
                let t = dot(sub(m2, m1), nrm2) / dot(d1, nrm2);
                (add(m1, mul(d1, t)), ax)
            });
            let step = |x: V3| -> V3 {
                match middle {
                    Some((o, ax)) => {
                        let r = sub(x, o);
                        let ang = (w / 2.0) / len(r).max(1e-9);
                        add(o, add(mul(r, ang.cos()), mul(cross(ax, r), ang.sin())))
                    }
                    None => add(x, mul(unit(ab), w / 2.0)),
                }
            };
            let s0 = side(a);
            let mut x = a;
            let mut added: Vec<V3> = Vec::new();
            let most = ((8.0 * radius + 4.0 * w) / (w / 2.0)).ceil() as usize;
            for _ in 0..most {
                let y = step(x);
                let (sx, sy) = (side(x), side(y));
                if sy == 0.0 || (sy > 0.0) != (s0 > 0.0) {
                    let t = if (sx - sy).abs() > 1e-15 { sx / (sx - sy) } else { 1.0 };
                    let hit = add(x, mul(sub(y, x), t));
                    for (k, p) in added.into_iter().enumerate() {
                        // every other half step, as the rest of the path is spaced
                        if k % 2 == 1 && len(sub(p, hit)) >= w / 2.0 {
                            path.push(p);
                        }
                    }
                    while path.len() > 1 && len(sub(path[path.len() - 1], hit)) < w / 2.0 {
                        path.pop();
                    }
                    path.push(hit);
                    return true;
                }
                added.push(y);
                x = y;
            }
            false
        };
        let nearest = |path: &[V3], mid: V3, range: std::ops::Range<usize>| {
            range
                .min_by(|&a, &b| {
                    len(sub(path[a], mid))
                        .partial_cmp(&len(sub(path[b], mid)))
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
                .unwrap_or(0)
        };
        if let Some(e) = last {
            let done = planes[1].is_some_and(|n| carry_on(&mut path, e.mid, n));
            if !done {
                let k = nearest(&path, e.mid, path.len() - path.len().div_ceil(3)..path.len());
                path.truncate(k + 1);
                while path.len() > 1 && len(sub(path[path.len() - 1], e.mid)) < w {
                    path.pop();
                }
                path.push(e.mid);
            }
        }
        if let Some(e) = first {
            path.reverse();
            let done = planes[0].is_some_and(|n| carry_on(&mut path, e.mid, n));
            if !done {
                let k = nearest(&path, e.mid, path.len() - path.len().div_ceil(3)..path.len());
                path.truncate(k + 1);
                while path.len() > 1 && len(sub(path[path.len() - 1], e.mid)) < w {
                    path.pop();
                }
                path.push(e.mid);
            }
            path.reverse();
        }
        if path.len() < 3 {
            return None;
        }
        // is the wall one radius from the path all the way?
        let mut dev: Vec<f64> = q.iter().map(|x| (dist_to_path(&path, *x) - radius).abs()).collect();
        dev.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        if percentile(&dev, 90.0) > 0.05_f64.max(0.04 * radius) {
            return None;
        }
        let (d0, d1) = end_dirs(&path, radius);
        let end = |e: Option<&Rim>, at: V3, tangent: V3| -> BendEnd {
            let Some(e) = e else {
                return BendEnd {
                    tangent,
                    plane: None,
                    reach: 0.0,
                };
            };
            let mut m = [[0.0; 3]; 3];
            for &i in &e.points {
                let d = sub(q[i], at);
                for r in 0..3 {
                    for c in 0..3 {
                        m[r][c] += d[r] * d[c];
                    }
                }
            }
            let nrm = eigh(m).1[0];
            let tol = 0.005_f64.max(0.002 * radius);
            let flat = e.points.iter().all(|&i| dot(sub(q[i], at), nrm).abs() <= tol);
            let facing = dot(nrm, tangent);
            let plane = (flat && facing.abs() >= 0.3).then(|| if facing < 0.0 { mul(nrm, -1.0) } else { nrm });
            let reach = e
                .points
                .iter()
                .map(|&i| dot(sub(q[i], at), tangent))
                .fold(0.0, f64::max);
            BendEnd { tangent, plane, reach }
        };
        let ends = [end(first, path[0], mul(d0, -1.0)), end(last, path[path.len() - 1], d1)];
        let length: f64 = path.windows(2).map(|x| len(sub(x[1], x[0]))).sum();
        let mut tris = region.to_vec();
        tris.sort_unstable();
        Some(Cylinder {
            center: path[0],
            axis: unit(sub(path[path.len() - 1], path[0])),
            radius,
            z0: 0.0,
            z1: length,
            kind,
            tris,
            cover,
            bend: Some(Bend { path, ends }),
        })
    }

    /// The straight wall inside a smooth region that also holds a rounded or bevelled rim: the
    /// triangles around `tri` that face straight across the region's axis.
    fn wall_only(&self, region: &[usize], tri: usize, max_angle: f64) -> Option<Vec<usize>> {
        if region.len() < 6 {
            return None;
        }
        let axis = self.axis_of(region).1[0];
        // within 8 degrees of square to the axis
        let straight = |i: usize| dot(self.nrm[i], axis).abs() < 0.14;
        if !straight(tri) {
            return None;
        }
        let mut seen = vec![true; self.f.len()];
        for &i in region {
            seen[i] = false;
        }
        let wall = self.grow(tri, max_angle, &mut seen, &straight);
        (wall.len() < region.len()).then_some(wall)
    }

    /// One way of reading the surface around `tri`: the smooth region at `max_angle`, and when
    /// that isn't a cylinder, its straight wall alone.
    fn try_at(&self, tri: usize, max_angle: f64) -> Result<Cylinder, MeshError> {
        let mut seen = vec![false; self.f.len()];
        let region = self.grow(tri, max_angle, &mut seen, &|_| true);
        let wall = self.wall_only(&region, tri, max_angle);
        match self.fit_region(region.clone()) {
            Ok(c) => Ok(c),
            Err(e) => wall
                .and_then(|w| self.fit_region(w).ok())
                .or_else(|| self.fit_bend(&region))
                .ok_or(e),
        }
    }

    /// Recognise the round hole or pin around triangle `tri`. The surface is followed across
    /// edges that turn by up to `max_angle` degrees; when that finds no cylinder, a hole with a
    /// rounded or bevelled rim is read from its straight wall alone, and a hole drawn with few
    /// sides is followed across sharper edges.
    pub fn fit(&self, tri: usize, max_angle: f64) -> Result<Cylinder, MeshError> {
        if tri >= self.f.len() {
            return Err(msg("Click the curved wall of a round hole or pin."));
        }
        let first = self.try_at(tri, max_angle);
        if first.is_ok() || max_angle >= COARSE {
            return first;
        }
        self.try_at(tri, COARSE).or(first)
    }

    /// Every round hole and pin of the mesh, in the order of their first triangle.
    pub fn find_all(&self) -> Vec<Cylinder> {
        let nf = self.f.len();
        let mut out: Vec<Cylinder> = Vec::new();
        let mut taken = vec![false; nf];
        for angle in [SMOOTH, COARSE] {
            let mut seen = taken.clone();
            for start in 0..nf {
                if seen[start] {
                    continue;
                }
                let region = self.grow(start, angle, &mut seen, &|j| !taken[j]);
                if region.len() < 6 {
                    continue;
                }
                let found = match self.fit_region(region.clone()) {
                    Ok(c) => Some(c),
                    Err(_) => {
                        // a rim may be part of the region: try from its straightest triangle
                        let axis = self.axis_of(&region).1[0];
                        let seed = region.iter().copied().min_by(|&a, &b| {
                            let (da, db) = (dot(self.nrm[a], axis).abs(), dot(self.nrm[b], axis).abs());
                            da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
                        });
                        seed.and_then(|t| self.wall_only(&region, t, angle))
                            .and_then(|w| self.fit_region(w).ok())
                            .or_else(|| self.fit_bend(&region))
                    }
                };
                if let Some(c) = found {
                    out.push(c);
                }
            }
            for c in &out {
                for &t in &c.tris {
                    taken[t] = true;
                }
            }
        }
        out.sort_by_key(|c| c.tris[0]);
        out
    }
}

/// Recognise the round hole or pin around triangle `tri`; see [`Fitter::fit`].
pub fn fit_cylinder(v: &[[f32; 3]], f: &[[u32; 3]], tri: usize, max_angle: f64) -> Result<Cylinder, MeshError> {
    Fitter::new(v, f).fit(tri, max_angle)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A square block with a round hole through it, as a triangle soup of just the wall.
    fn tube(r: f64, h: f64, n: usize, inward: bool) -> (Vec<[f32; 3]>, Vec<[u32; 3]>) {
        let mut v = Vec::new();
        for i in 0..n {
            let a = i as f64 / n as f64 * std::f64::consts::TAU;
            v.push([(r * a.cos()) as f32, (r * a.sin()) as f32, 0.0]);
            v.push([(r * a.cos()) as f32, (r * a.sin()) as f32, h as f32]);
        }
        let mut f = Vec::new();
        for i in 0..n {
            let j = (i + 1) % n;
            let (a, b, c, d) = (2 * i as u32, 2 * i as u32 + 1, 2 * j as u32, 2 * j as u32 + 1);
            if !inward {
                f.push([a, d, b]);
                f.push([a, c, d]);
            } else {
                f.push([a, b, d]);
                f.push([a, d, c]);
            }
        }
        (v, f)
    }

    #[test]
    fn finds_a_pin() {
        let (v, f) = tube(3.0, 10.0, 48, false);
        let t = nearest_triangle(&v, &f, [3.0, 0.0, 5.0]);
        let c = fit_cylinder(&v, &f, t, 35.0).unwrap();
        assert!((c.radius - 3.0).abs() < 1e-3, "{}", c.radius);
        assert!(((c.z1 - c.z0) - 10.0).abs() < 1e-3);
        assert_eq!(c.kind, CylKind::Pin);
        assert!(c.axis[2].abs() > 0.999);
    }

    #[test]
    fn finds_a_hole() {
        let (v, f) = tube(2.0, 6.0, 48, true);
        let c = fit_cylinder(&v, &f, 0, 35.0).unwrap();
        assert_eq!(c.kind, CylKind::Hole);
    }

    #[test]
    fn flat_is_refused() {
        let v = vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
        let f = vec![[0, 1, 2]];
        assert!(fit_cylinder(&v, &f, 0, 35.0).is_err());
    }

    /// A hole of `n` sides with a bevelled rim at the top: the wall from z 0 to `h`, then a cone
    /// opening to `r + c` at `h + c`.
    fn bevelled_hole(r: f64, h: f64, c: f64, n: usize) -> (Vec<[f32; 3]>, Vec<[u32; 3]>) {
        let mut v = Vec::new();
        for i in 0..n {
            let a = i as f64 / n as f64 * std::f64::consts::TAU;
            v.push([(r * a.cos()) as f32, (r * a.sin()) as f32, 0.0]);
            v.push([(r * a.cos()) as f32, (r * a.sin()) as f32, h as f32]);
            v.push([((r + c) * a.cos()) as f32, ((r + c) * a.sin()) as f32, (h + c) as f32]);
        }
        let mut f = Vec::new();
        for i in 0..n {
            let j = (i + 1) % n;
            let (a, b, e) = (3 * i as u32, 3 * i as u32 + 1, 3 * i as u32 + 2);
            let (c2, d, g) = (3 * j as u32, 3 * j as u32 + 1, 3 * j as u32 + 2);
            f.push([a, b, d]);
            f.push([a, d, c2]);
            f.push([b, e, g]);
            f.push([b, g, d]);
        }
        (v, f)
    }

    #[test]
    fn a_click_near_the_rim_finds_the_wall_not_the_face_beside_it() {
        // a tall wall (long thin triangles) and one big triangle of a flat face beside its rim
        let (mut v, mut f) = tube(2.0, 20.0, 48, true);
        let k = v.len() as u32;
        v.extend([[2.0, 0.0, 20.0], [4.0, -1.5, 20.0], [4.0, 1.5, 20.0]]);
        f.push([k, k + 1, k + 2]);
        // 0.5 below the rim: the flat triangle's centre is nearer than any wall triangle's centre
        let t = nearest_triangle(&v, &f, [2.0, 0.0, 19.5]);
        assert!(t < f.len() - 1, "picked the flat face");
        assert!(fit_cylinder(&v, &f, t, 35.0).is_ok());
    }

    #[test]
    fn a_hole_with_a_bevelled_rim_is_measured_from_its_wall() {
        // a 30 degree bevel: smooth enough to join the wall's region
        let (r, h) = (2.0, 6.0);
        let mut v = Vec::new();
        let n = 48;
        for i in 0..n {
            let a = i as f64 / n as f64 * std::f64::consts::TAU;
            let (c, s) = (a.cos(), a.sin());
            v.push([(r * c) as f32, (r * s) as f32, 0.0]);
            v.push([(r * c) as f32, (r * s) as f32, h as f32]);
            v.push([((r + 0.5) * c) as f32, ((r + 0.5) * s) as f32, (h + 0.866) as f32]);
        }
        let mut f = Vec::new();
        for i in 0..n as u32 {
            let j = (i + 1) % n as u32;
            f.push([3 * i, 3 * i + 1, 3 * j + 1]);
            f.push([3 * i, 3 * j + 1, 3 * j]);
            f.push([3 * i + 1, 3 * i + 2, 3 * j + 2]);
            f.push([3 * i + 1, 3 * j + 2, 3 * j + 1]);
        }
        let c = fit_cylinder(&v, &f, 0, 35.0).unwrap();
        assert!((c.radius - 2.0).abs() < 1e-3, "{}", c.radius);
        assert!(((c.z1 - c.z0) - 6.0).abs() < 1e-3, "{}", c.z1 - c.z0);
        assert_eq!(c.kind, CylKind::Hole);
        // a 45 degree bevel is its own region: the wall alone, as before
        let (v, f) = bevelled_hole(2.0, 6.0, 0.5, 48);
        let c = fit_cylinder(&v, &f, 0, 35.0).unwrap();
        assert!((c.radius - 2.0).abs() < 1e-3 && ((c.z1 - c.z0) - 6.0).abs() < 1e-3);
    }

    #[test]
    fn a_hole_drawn_with_eight_sides_is_found() {
        let (v, f) = tube(3.0, 5.0, 8, true);
        let c = fit_cylinder(&v, &f, 0, 35.0).unwrap();
        assert!((c.radius - 3.0).abs() < 1e-3);
        assert_eq!(c.kind, CylKind::Hole);
        // six sides is a hexagon, not a round hole
        let (v, f) = tube(3.0, 5.0, 6, true);
        assert!(fit_cylinder(&v, &f, 0, 35.0).is_err());
    }

    #[test]
    fn find_all_lists_each_hole_once() {
        let (mut v, mut f) = tube(2.0, 6.0, 48, true);
        for (dx, r, inward) in [(10.0, 2.0, true), (20.0, 3.0, true), (30.0, 1.5, false)] {
            let (v2, f2) = tube(r, 6.0, 32, inward);
            let k = v.len() as u32;
            v.extend(v2.iter().map(|q| [q[0] + dx as f32, q[1], q[2]]));
            f.extend(f2.iter().map(|t| [t[0] + k, t[1] + k, t[2] + k]));
        }
        let all = Fitter::new(&v, &f).find_all();
        assert_eq!(all.len(), 4);
        let holes: Vec<f64> = all
            .iter()
            .filter(|c| c.kind == CylKind::Hole)
            .map(|c| (c.radius * 2.0 * 100.0).round() / 100.0)
            .collect();
        assert_eq!(holes, vec![4.0, 4.0, 6.0]);
    }

    /// The wall of a round hole of radius `r` that follows a quarter circle of radius `big`
    /// in the XZ plane, from (big, 0, 0) pointing up to (0, 0, big). `outward`: the wall of a pin.
    fn elbow(r: f64, big: f64, steps: usize, n: usize, outward: bool) -> (Vec<[f32; 3]>, Vec<[u32; 3]>) {
        let mut v = Vec::new();
        for i in 0..=steps {
            let a = i as f64 / steps as f64 * std::f64::consts::FRAC_PI_2;
            for k in 0..n {
                let b = k as f64 / n as f64 * std::f64::consts::TAU;
                let d = big + r * b.cos();
                v.push([(d * a.cos()) as f32, (r * b.sin()) as f32, (d * a.sin()) as f32]);
            }
        }
        let mut f = Vec::new();
        for i in 0..steps {
            for k in 0..n {
                let k2 = (k + 1) % n;
                let (a, b, c, d) = (
                    (i * n + k) as u32,
                    (i * n + k2) as u32,
                    ((i + 1) * n + k2) as u32,
                    ((i + 1) * n + k) as u32,
                );
                if outward {
                    f.push([a, b, c]);
                    f.push([a, c, d]);
                } else {
                    f.push([a, c, b]);
                    f.push([a, d, c]);
                }
            }
        }
        (v, f)
    }

    #[test]
    fn a_bent_hole_is_followed_along_its_curve() {
        for outward in [true, false] {
            let (v, f) = elbow(3.0, 10.0, 24, 48, outward);
            let c = fit_cylinder(&v, &f, 100, 35.0).unwrap();
            let bend = c.bend.as_ref().expect("a bent hole");
            assert!((c.radius - 3.0).abs() < 0.01, "{}", c.radius);
            // a quarter of a circle of radius 10, a little less as it is drawn in straight steps
            let arc = 10.0 * std::f64::consts::FRAC_PI_2;
            assert!((c.z1 - c.z0 - arc).abs() < 0.05, "{}", c.z1 - c.z0);
            for q in &bend.path {
                assert!(q[1].abs() < 1e-3 && (q[0].hypot(q[2]) - 10.0).abs() < 0.02, "{q:?}");
            }
            // the ends are square to the faces they stop on, whichever end the path starts at
            let mut ends = [bend.ends[0].clone(), bend.ends[1].clone()];
            if bend.path[0][2] > 5.0 {
                ends.swap(0, 1);
            }
            assert!(ends[0].tangent[2] < -0.9999, "{:?}", ends[0].tangent);
            assert!(ends[1].tangent[0] < -0.9999, "{:?}", ends[1].tangent);
            assert!(ends[0].plane.is_some_and(|n| n[2] < -0.9999));
            assert!(ends[1].plane.is_some_and(|n| n[0] < -0.9999));
            assert!(ends.iter().all(|e| e.reach < 0.01));
            assert_eq!(c.kind == CylKind::Pin, outward);
        }
    }

    #[test]
    fn half_a_bent_pipe_is_not_a_hole() {
        let (v, f) = elbow(3.0, 10.0, 24, 48, true);
        let half: Vec<[u32; 3]> = f
            .iter()
            .enumerate()
            .filter(|(i, _)| (i / 2) % 48 < 20)
            .map(|(_, t)| *t)
            .collect();
        assert!(fit_cylinder(&v, &half, 100, 35.0).is_err());
    }
}

//! A08 zero-gap diagnostics. Every length and residual is in inches.
use crate::model::{Piece, Plane};
use nalgebra::{Matrix3, Matrix4, Vector3, Vector4};
use serde::Serialize;
fn v(x: [f64; 3]) -> Vector3<f64> {
    x.into()
}
/// Native convex-halfspace audit; no tessellation or proximity-only collision claims.
#[derive(Debug, Serialize)]
pub struct CornerWitness {
    pub outer: [f64; 3],
    pub diameter_lower_bound: f64,
    pub normals: Vec<[f64; 3]>,
    pub inward_offsets: Vec<f64>,
    pub lambda: Vec<f64>,
    pub null_residual: f64,
}
#[derive(Debug, Serialize)]
pub struct Audit {
    pub tested_pairs: usize,
    pub max_sat_penetration: f64,
    pub sphere_cross_check: Vec<(String, String, f64)>,
    pub corner_lines: Vec<LineWitness>,
    pub closure_failures: usize,
    pub side_line_failures: usize,
    pub worst_corner_witness: Option<CornerWitness>,
    pub intersections: Vec<(String, String, f64)>,
    pub corner_spreads: Vec<([f64; 3], f64)>,
    pub max_corner_spread: f64,
    pub bevel_range: [f64; 2],
    pub bevel_violations: Vec<(String, usize, f64)>,
    pub invalid_convex_solids: Vec<String>,
    /// Informational point-diameter bound only; NOT a line-closure feasibility bound.
    pub corner_lower_bounds: Vec<([f64; 3], f64)>,
}
/// Common line at a frozen outer corner. Along-line depths are informational.
#[derive(Debug, Serialize)]
pub struct LineWitness {
    pub outer: [f64; 3],
    pub owners: Vec<(String, usize)>,
    pub direction: [f64; 3],
    pub max_perpendicular_distance: f64,
    pub side_plane_line_residual: f64,
    pub along_line_depths: Vec<f64>,
}
fn edge_vectors(p: &Piece) -> Vec<Vector3<f64>> {
    let mut out = vec![];
    for e in &p.edges {
        out.push(v(p.outer[e.to]) - v(p.outer[e.from]));
        out.push(v(p.inner[e.to]) - v(p.inner[e.from]));
    }
    for (o, i) in p.outer.iter().zip(&p.inner) {
        out.push(v(*i) - v(*o));
    }
    out
}
// Minimum separating translation over the complete convex-polyhedron SAT axes.
// Containment uses endpoint displacement, not merely interval overlap length.
/// Complete convex SAT penetration in inches; returns zero for disjoint/touching solids.
pub fn sat_depth(a: &Piece, b: &Piece) -> f64 {
    let mut axes: Vec<_> = planes(a).iter().chain(&planes(b)).map(|p| v(p.n)).collect();
    for e in edge_vectors(a) {
        for f in edge_vectors(b) {
            axes.push(e.cross(&f));
        }
    }
    let mut depth = f64::INFINITY;
    for axis in axes {
        if axis.norm() < 1e-12 {
            continue;
        }
        let n = axis.normalize();
        let interval = |p: &Piece| {
            p.outer.iter().chain(&p.inner).fold(
                (f64::INFINITY, f64::NEG_INFINITY),
                |(lo, hi), x| {
                    let t = n.dot(&v(*x));
                    (lo.min(t), hi.max(t))
                },
            )
        };
        let (al, ah) = interval(a);
        let (bl, bh) = interval(b);
        let d = (ah - bl).min(bh - al);
        if d <= 0. {
            return 0.;
        }
        depth = depth.min(d);
    }
    depth
}
fn planes(p: &Piece) -> Vec<Plane> {
    let center = p
        .outer
        .iter()
        .chain(&p.inner)
        .fold(Vector3::zeros(), |s, &x| s + v(x))
        / (2 * p.outer.len()) as f64;
    let mut out = vec![
        p.plane.clone(),
        Plane {
            n: (-v(p.plane.n)).into(),
            d: -v(p.plane.n).dot(&v(p.inner[0])),
        },
    ];
    for e in &p.edges {
        let mut n = v(e.side_normal);
        let mut d = n.dot(&v(p.outer[e.from]));
        if n.dot(&center) > d {
            n = -n;
            d = -d;
        }
        out.push(Plane { n: n.into(), d });
    }
    out
}
// Largest inscribed sphere of a bounded convex intersection, solved by enumerating
// all 4-active-constraint vertices of the exact four-dimensional linear program.
fn depth(ps: &[Plane]) -> f64 {
    let mut best = 0_f64;
    for a in 0..ps.len() {
        for b in a + 1..ps.len() {
            for c in b + 1..ps.len() {
                for d in c + 1..ps.len() {
                    let q = [&ps[a], &ps[b], &ps[c], &ps[d]];
                    let m = Matrix4::from_rows(
                        &q.map(|p| Vector4::new(p.n[0], p.n[1], p.n[2], 1.).transpose()),
                    );
                    if let Some(x) = m.lu().solve(&Vector4::from(q.map(|p| p.d))) {
                        if x[3] > best
                            && ps.iter().all(|p| {
                                p.n[0] * x[0] + p.n[1] * x[1] + p.n[2] * x[2] + x[3] <= p.d + 1e-9
                            })
                        {
                            best = x[3];
                        }
                    }
                }
            }
        }
    }
    2. * best
}
/// Audit bbox-near pairs (0.1 inch) with complete SAT, joint-line closure,
/// side-plane line residual, and the hard 60° cap. Spread and sphere are informational.
/// Invalid/nonconvex solids are explicit failures rather than silently certified.
pub fn audit(pieces: &[Piece], rims: [f64; 2]) -> Audit {
    audit_impl(pieces, rims, false)
}
/// Layer audit: ring owners below and above close independently; mid corners unchanged.
pub fn audit_layers(pieces: &[Piece], rims: [f64; 2]) -> Audit {
    audit_impl(pieces, rims, true)
}
fn audit_impl(pieces: &[Piece], rims: [f64; 2], layers: bool) -> Audit {
    let mut a = Audit {
        tested_pairs: 0,
        max_sat_penetration: 0.,
        sphere_cross_check: vec![],
        corner_lines: vec![],
        closure_failures: 0,
        side_line_failures: 0,
        worst_corner_witness: None,
        intersections: vec![],
        corner_spreads: vec![],
        max_corner_spread: 0.,
        bevel_range: [f64::INFINITY, 0.],
        bevel_violations: vec![],
        invalid_convex_solids: vec![],
        corner_lower_bounds: vec![],
    };
    let ps: Vec<_> = pieces.iter().map(planes).collect();
    let boxes: Vec<_> = pieces
        .iter()
        .map(|p| {
            let mut lo = [f64::INFINITY; 3];
            let mut hi = [f64::NEG_INFINITY; 3];
            for x in p.outer.iter().chain(&p.inner) {
                for k in 0..3 {
                    lo[k] = lo[k].min(x[k]);
                    hi[k] = hi[k].max(x[k]);
                }
            }
            (lo, hi)
        })
        .collect();
    for (i, p) in pieces.iter().enumerate() {
        if p.outer
            .iter()
            .chain(&p.inner)
            .any(|&x| ps[i].iter().any(|s| v(s.n).dot(&v(x)) > s.d + 1e-7))
        {
            a.invalid_convex_solids.push(p.id.clone());
        }
        for (k, e) in p.edges.iter().enumerate() {
            a.bevel_range[0] = a.bevel_range[0].min(e.bevel_deg);
            a.bevel_range[1] = a.bevel_range[1].max(e.bevel_deg);
            if e.bevel_deg > 60. + 1e-9 {
                a.bevel_violations.push((p.id.clone(), k, e.bevel_deg));
            }
        }
        for j in i + 1..pieces.len() {
            if (0..3)
                .any(|k| boxes[i].0[k] > boxes[j].1[k] + 0.1 || boxes[j].0[k] > boxes[i].1[k] + 0.1)
            {
                continue;
            }
            a.tested_pairs += 1;
            let all: Vec<_> = ps[i].iter().chain(&ps[j]).cloned().collect();
            let sphere = depth(&all);
            if sphere > 0.001 + 1e-9 {
                a.sphere_cross_check
                    .push((p.id.clone(), pieces[j].id.clone(), sphere));
            }
            let penetration = sat_depth(p, &pieces[j]);
            a.max_sat_penetration = a.max_sat_penetration.max(penetration);
            if penetration > 0.001 + 1e-9 {
                a.intersections
                    .push((p.id.clone(), pieces[j].id.clone(), penetration));
            }
        }
    }
    type LineGroup = ([f64; 3], Vec<(usize, usize)>);
    let mut line_groups: Vec<LineGroup> = vec![];
    for (i, p) in pieces.iter().enumerate() {
        for (k, &o) in p.outer.iter().enumerate() {
            if rims.iter().any(|h| (o[1] - h).abs() < 1e-7) {
                continue;
            }
            if let Some(g) = line_groups
                .iter_mut()
                .find(|g| (v(g.0) - v(o)).norm() < 1e-7)
            {
                g.1.push((i, k));
            } else {
                line_groups.push((o, vec![(i, k)]));
            }
        }
    }
    if layers {
        line_groups = line_groups
            .into_iter()
            .flat_map(|(o, owners)| {
                let ring = owners.iter().any(|&(i, k)| {
                    pieces[i].edges.iter().any(|e| {
                        e.kind == "joint"
                            && (e.from == k || e.to == k)
                            && (pieces[i].outer[e.from][1] - pieces[i].outer[e.to][1]).abs() < 1e-8
                    })
                });
                if !ring {
                    return vec![(o, owners)];
                }
                let (below, above): (Vec<_>, Vec<_>) = owners.into_iter().partition(|&(i, _)| {
                    pieces[i].outer.iter().map(|p| p[1] - o[1]).sum::<f64>() < 0.
                });
                vec![(o, below), (o, above)]
            })
            .collect();
    }
    for (o, owners) in line_groups {
        if owners.len() < 2 {
            continue;
        }
        let mut gram = Matrix3::zeros();
        let mut normals = vec![];
        for &(i, k) in &owners {
            for e in &pieces[i].edges {
                if e.kind == "joint" && (e.from == k || e.to == k) {
                    let n = v(e.side_normal).normalize();
                    gram += n * n.transpose();
                    normals.push(n);
                }
            }
        }
        // SVD avoids the symmetric eigensolver's degenerate-axis failure at
        // reflection-fixed corners (nearly zero off-diagonal Gram entries).
        let svd = gram.svd(false, true);
        let axis = (0..3)
            .min_by(|&i, &j| svd.singular_values[i].total_cmp(&svd.singular_values[j]))
            .unwrap();
        let mut d = svd.v_t.unwrap().row(axis).transpose().into_owned();
        let mean = owners
            .iter()
            .fold(Vector3::zeros(), |s, &(i, _)| s + v(pieces[i].plane.n));
        if d.dot(&mean) > 0. {
            d = -d;
        }
        let mut perp = 0_f64;
        let mut line = 0_f64;
        let mut depths = vec![];
        for &(i, k) in &owners {
            let delta = v(pieces[i].inner[k]) - v(o);
            let t = delta.dot(&d);
            perp = perp.max((delta - d * t).norm());
            for n in &normals {
                line = line.max(n.dot(&(d * t)).abs());
            }
            depths.push(t);
        }
        if perp > 0.001 + 1e-9 {
            a.closure_failures += 1;
        }
        if line > 1e-6 + 1e-12 {
            a.side_line_failures += 1;
        }
        a.corner_lines.push(LineWitness {
            outer: o,
            owners: owners
                .iter()
                .map(|&(i, k)| (pieces[i].id.clone(), k))
                .collect(),
            direction: d.into(),
            max_perpendicular_distance: perp,
            side_plane_line_residual: line,
            along_line_depths: depths,
        });
    }
    let mut groups: Vec<([f64; 3], Vec<[f64; 3]>)> = vec![];
    for p in pieces {
        for (k, &o) in p.outer.iter().enumerate() {
            if rims.iter().any(|h| (o[1] - h).abs() < 1e-7) {
                continue;
            }
            if let Some(g) = groups.iter_mut().find(|g| (v(g.0) - v(o)).norm() < 1e-7) {
                g.1.push(p.inner[k]);
            } else {
                groups.push((o, vec![p.inner[k]]));
            }
        }
    }
    for (o, points) in groups {
        if points.len() < 2 {
            continue;
        }
        let mut spread = 0_f64;
        for x in &points {
            for y in &points {
                spread = spread.max((v(*x) - v(*y)).norm());
            }
        }
        a.max_corner_spread = a.max_corner_spread.max(spread);
        if spread > 0.001 + 1e-9 {
            a.corner_spreads.push((o, spread));
        }
    }
    let mut incident: Vec<([f64; 3], Vec<usize>)> = vec![];
    for (i, p) in pieces.iter().enumerate() {
        for &o in &p.outer {
            if rims.iter().any(|h| (o[1] - h).abs() < 1e-7) {
                continue;
            }
            if let Some(g) = incident.iter_mut().find(|g| (v(g.0) - v(o)).norm() < 1e-7) {
                g.1.push(i);
            } else {
                incident.push((o, vec![i]));
            }
        }
    }
    for (o, ids) in incident {
        if ids.len() < 4 {
            continue;
        }
        let mut m = Matrix3::zeros();
        let mut rhs = Vector3::zeros();
        for &i in &ids {
            let n = v(pieces[i].plane.n);
            m += n * n.transpose();
            rhs -= n;
        }
        if let Some(delta) = m.lu().solve(&rhs) {
            let lambda: Vec<_> = ids
                .iter()
                .map(|&i| v(pieces[i].plane.n).dot(&delta) + 1.)
                .collect();
            let null = ids
                .iter()
                .zip(&lambda)
                .fold(Vector3::zeros(), |s, (&i, &l)| s + v(pieces[i].plane.n) * l)
                .norm();
            let sumabs = lambda.iter().map(|x| x.abs()).sum::<f64>();
            let denom = sumabs - lambda.iter().map(|x| x.abs()).fold(0_f64, f64::max);
            // The actual configured offset is read from the delivered inner planes.
            let numerator = ids
                .iter()
                .zip(&lambda)
                .map(|(&i, &l)| {
                    l * (v(pieces[i].plane.n).dot(&v(pieces[i].inner[0])) - pieces[i].plane.d)
                })
                .sum::<f64>()
                .abs();
            if sumabs > 1e-8 && null < 1e-10 * sumabs && denom > 1e-10 {
                let bound = numerator / denom;
                if bound > 0.001 + 1e-7 {
                    a.corner_lower_bounds.push((o, bound));
                    if a.worst_corner_witness
                        .as_ref()
                        .is_none_or(|w| bound > w.diameter_lower_bound)
                    {
                        a.worst_corner_witness = Some(CornerWitness {
                            outer: o,
                            diameter_lower_bound: bound,
                            normals: ids.iter().map(|&i| pieces[i].plane.n).collect(),
                            inward_offsets: ids
                                .iter()
                                .map(|&i| {
                                    v(pieces[i].plane.n).dot(&v(pieces[i].inner[0]))
                                        - pieces[i].plane.d
                                })
                                .collect(),
                            lambda: lambda.clone(),
                            null_residual: null,
                        });
                    }
                }
            }
        }
    }
    if pieces.is_empty() {
        a.bevel_range = [0.; 2];
    }
    a
}
/// Rebuild an existing piece from unchanged outer vertices and candidate side normals.
/// Thickness is in inches; invalid/collapsed/reversed inner solids are rejected.
pub fn rebuild(
    p: &Piece,
    normals: &[[f64; 3]],
    thickness: f64,
) -> Result<crate::pieces::Solid, crate::pieces::PieceError> {
    let sides = p
        .edges
        .iter()
        .zip(normals)
        .map(|(e, &n)| crate::pieces::Side {
            plane: Plane {
                n,
                d: v(n).dot(&v(p.outer[e.from])),
            },
            kind: if e.kind == "joint" {
                "joint"
            } else if e.kind == "rim_level" {
                "rim_level"
            } else {
                "rim_whole"
            },
            neighbor: None,
        })
        .collect();
    crate::pieces::build(&p.plane, p.outer.clone(), sides, thickness)
}
/// Intersection of three inch-valued planes; used by independent audit fixtures.
pub fn intersection(p: [&Plane; 3]) -> Option<[f64; 3]> {
    Matrix3::from_rows(&p.map(|x| v(x.n).transpose()))
        .lu()
        .solve(&Vector3::from(p.map(|x| x.d)))
        .map(Into::into)
}

/// Fixed-budget sparse global direction/edge-rotation research solve. Outer vertices,
/// order, planes and provenance are never changed. Invalid candidates are rejected.
#[derive(Debug, Serialize)]
pub struct SolveReport {
    pub sweeps: usize,
    pub residual: f64,
    pub bisector_deviations_deg: Vec<(String, usize, f64)>,
    pub accepted: bool,
    pub errors: Vec<String>,
    pub candidate_audit: Audit,
}
struct Corner {
    owners: Vec<(usize, usize)>,
    start: Vector3<f64>,
    u: Vector3<f64>,
    w: Vector3<f64>,
    rim: bool,
}
struct Joint {
    owners: Vec<(usize, usize)>,
    corners: [usize; 2],
    n: Vector3<f64>,
    w: Vector3<f64>,
}
fn direction(c: &Corner, x: &[f64]) -> Vector3<f64> {
    let mut d = c.start + c.u * x[0] + c.w * x[1];
    if c.rim {
        d[1] = 0.;
    }
    d.normalize()
}
/// Solve joint rotations and two tangent direction unknowns per corner together,
/// initialized at shared bisectors and mean incident outward normals respectively.
/// A final hard 60-degree gate rejects excessive bevels. Failure leaves pieces intact.
pub fn solve(pieces: &mut [Piece], thickness: f64, rims: [f64; 2]) -> SolveReport {
    solve_with_cap(pieces, thickness, rims, 60.)
}

/// Research solve with an additional owner bevel limit in degrees (0 < cap <= 60).
/// Keeps outer geometry fixed; failed candidates leave input unchanged.
pub fn solve_with_cap(
    pieces: &mut [Piece],
    thickness: f64,
    rims: [f64; 2],
    max_joint_bevel_deg: f64,
) -> SolveReport {
    assert!(
        max_joint_bevel_deg.is_finite() && max_joint_bevel_deg > 0. && max_joint_bevel_deg <= 60.
    );
    let target_bevel = (max_joint_bevel_deg - 0.001).to_radians().sin();
    let original = pieces.to_vec();
    let mut cs: Vec<Corner> = vec![];
    let mut ci: Vec<Vec<usize>> = vec![];
    for (i, p) in pieces.iter().enumerate() {
        let mut ids = vec![];
        for (k, &o) in p.outer.iter().enumerate() {
            let found = cs.iter().position(|c| {
                let (j, l) = c.owners[0];
                (v(pieces[j].outer[l]) - v(o)).norm() < 1e-7
            });
            let index = found.unwrap_or_else(|| {
                cs.push(Corner {
                    owners: vec![],
                    start: Vector3::zeros(),
                    u: Vector3::zeros(),
                    w: Vector3::zeros(),
                    rim: rims.iter().any(|h| (o[1] - h).abs() < 1e-7),
                });
                cs.len() - 1
            });
            cs[index].owners.push((i, k));
            ids.push(index);
        }
        ci.push(ids);
    }
    for c in &mut cs {
        c.start = c
            .owners
            .iter()
            .fold(Vector3::zeros(), |s, &(i, _)| s + v(pieces[i].plane.n))
            .normalize();
        if c.rim {
            c.start[1] = 0.;
            c.start = c.start.normalize();
        }
        let axis = if c.start[0].abs() < 0.9 {
            Vector3::x()
        } else {
            Vector3::y()
        };
        c.u = c.start.cross(&axis).normalize();
        c.w = c.start.cross(&c.u);
    }
    let mut js: Vec<Joint> = vec![];
    let mut map = std::collections::BTreeMap::new();
    for (i, p) in pieces.iter().enumerate() {
        for (k, e) in p.edges.iter().enumerate() {
            if e.kind != "joint" {
                continue;
            }
            let a = ci[i][e.from];
            let b = ci[i][e.to];
            let key = [a.min(b), a.max(b)];
            if let Some(&j) = map.get(&key) {
                let j: usize = j;
                js[j].owners.push((i, k));
            } else {
                let n = v(e.side_normal);
                let axis = (v(p.outer[e.to]) - v(p.outer[e.from])).normalize();
                map.insert(key, js.len());
                js.push(Joint {
                    owners: vec![(i, k)],
                    corners: key,
                    n,
                    w: axis.cross(&n).normalize(),
                });
            }
        }
    }
    // Inner-edge feasibility is part of the solve, not only a final rejection:
    // clipped partials can otherwise collapse while line equations converge.
    let mut edge_joint: Vec<Vec<Option<usize>>> =
        pieces.iter().map(|p| vec![None; p.edges.len()]).collect();
    for (j, e) in js.iter().enumerate() {
        for &(i, k) in &e.owners {
            edge_joint[i][k] = Some(j);
        }
    }
    let nc = 2 * cs.len();
    let mut x = vec![0.; nc + js.len()];
    let edge_penalty = |i: usize, k: usize, x: &[f64]| -> f64 {
        let p = &pieces[i];
        let m = p.edges.len();
        let plane = |e: usize| {
            let normal = if let Some(j) = edge_joint[i][e] {
                let angle = x[nc + j];
                js[j].n * angle.cos() + js[j].w * angle.sin()
            } else {
                v(p.edges[e].side_normal)
            };
            Plane {
                n: normal.into(),
                d: normal.dot(&v(p.outer[p.edges[e].from])),
            }
        };
        let inner = Plane {
            n: p.plane.n,
            d: p.plane.d - thickness,
        };
        let a = plane((k + m - 1) % m);
        let b = plane(k);
        let c = plane((k + 1) % m);
        match (
            intersection([&inner, &a, &b]),
            intersection([&inner, &b, &c]),
        ) {
            (Some(a), Some(b)) => {
                let axis = (v(p.outer[(k + 1) % m]) - v(p.outer[k])).normalize();
                10. * (0.0011 - (v(b) - v(a)).dot(&axis)).max(0.)
            }
            _ => 10.,
        }
    };
    let residuals = |x: &[f64], preference: f64| -> Vec<f64> {
        let dirs: Vec<_> = cs
            .iter()
            .enumerate()
            .map(|(i, c)| direction(c, &x[2 * i..2 * i + 2]))
            .collect();
        let mut r = vec![];
        for (j, e) in js.iter().enumerate() {
            let angle = x[nc + j];
            let n = e.n * angle.cos() + e.w * angle.sin();
            for &c in &e.corners {
                r.push(thickness * n.dot(&dirs[c]));
            }
            r.push(preference * angle);
            for &(i, _) in &e.owners {
                r.push(10. * (n.dot(&v(pieces[i].plane.n)).abs() - target_bevel).max(0.));
            }
        }
        for (i, p) in pieces.iter().enumerate() {
            for k in 0..p.edges.len() {
                r.push(edge_penalty(i, k, x));
            }
        }
        r
    };
    let score = |r: &[f64]| r.iter().map(|x| x * x).sum::<f64>();
    // Sparse global Levenberg--Marquardt: each incidence touches only one
    // corner's two coordinates and its shared edge rotation. Solve damped
    // normal equations by deterministic diagonally preconditioned CG.
    let mut sweeps = 0;
    let mut damping = 1e-4;
    for sweep in 0..900 {
        // Select a modest-rotation basin, then refine the unbiased constraints.
        let preference = if sweep < 400 { 1e-5 } else { 0. };
        if sweep == 400 {
            // Already accurate constraints need no null-space motion: retain
            // the regularized basin (and its physical back-gap margin).
            let r = residuals(&x, 0.);
            let mut offset = 0;
            let mut worst = 0_f64;
            for e in &js {
                worst = worst.max(r[offset].abs()).max(r[offset + 1].abs());
                offset += 3 + e.owners.len();
            }
            if worst < 1e-7 {
                break;
            }
            damping = 1e-8;
        }
        sweeps = sweep + 1;
        let base = residuals(&x, preference);
        let value = score(&base);
        if value < 1e-18 {
            break;
        }
        let mut rows: Vec<Vec<(usize, f64)>> = Vec::new();
        for (j, e) in js.iter().enumerate() {
            let angle = x[nc + j];
            let n = e.n * angle.cos() + e.w * angle.sin();
            let dn = -e.n * angle.sin() + e.w * angle.cos();
            for &c in &e.corners {
                let d = direction(&cs[c], &x[2 * c..2 * c + 2]);
                let mut row = vec![(nc + j, thickness * dn.dot(&d))];
                let cdata = &cs[c];
                let raw = cdata.start + cdata.u * x[2 * c] + cdata.w * x[2 * c + 1];
                let norm = if cdata.rim {
                    Vector3::new(raw[0], 0., raw[2]).norm()
                } else {
                    raw.norm()
                };
                for (k, mut tangent) in [cdata.u, cdata.w].into_iter().enumerate() {
                    if cdata.rim {
                        tangent[1] = 0.;
                    }
                    let dd = (tangent - d * d.dot(&tangent)) / norm;
                    row.push((2 * c + k, thickness * n.dot(&dd)));
                }
                rows.push(row);
            }
            rows.push(vec![(nc + j, preference)]);
            for &(i, _) in &e.owners {
                let dot = n.dot(&v(pieces[i].plane.n));
                rows.push(vec![(
                    nc + j,
                    if dot.abs() > target_bevel {
                        10. * dot.signum() * dn.dot(&v(pieces[i].plane.n))
                    } else {
                        0.
                    },
                )]);
            }
        }
        for (i, p) in pieces.iter().enumerate() {
            let m = p.edges.len();
            for k in 0..m {
                let base = edge_penalty(i, k, &x);
                let mut row = Vec::new();
                if base > 0. {
                    let mut indices: Vec<_> = [(k + m - 1) % m, k, (k + 1) % m]
                        .iter()
                        .filter_map(|&e| edge_joint[i][e])
                        .collect();
                    indices.sort_unstable();
                    indices.dedup();
                    for j in indices {
                        let mut local = x.clone();
                        // A larger probe crosses the short-edge hinge and
                        // biases the active derivative enough to stall exact
                        // corner refinement on clipped triangle pieces.
                        local[nc + j] += 1e-8;
                        row.push((nc + j, (edge_penalty(i, k, &local) - base) / 1e-8));
                    }
                }
                rows.push(row);
            }
        }
        let mut rhs = vec![0.; x.len()];
        let mut diagonal = vec![damping; x.len()];
        for (row, &r) in rows.iter().zip(&base) {
            for &(k, d) in row {
                rhs[k] -= d * r;
                diagonal[k] += d * d;
            }
        }
        let apply = |q: &[f64]| {
            let mut out: Vec<_> = q.iter().map(|v| damping * v).collect();
            for row in &rows {
                let t: f64 = row.iter().map(|&(k, d)| d * q[k]).sum();
                for &(k, d) in row {
                    out[k] += d * t;
                }
            }
            out
        };
        let dot = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(x, y)| x * y).sum::<f64>();
        let mut step = vec![0.; x.len()];
        let mut r = rhs.clone();
        let mut z: Vec<_> = r.iter().zip(&diagonal).map(|(a, b)| a / b).collect();
        let mut q = z.clone();
        let mut rz = dot(&r, &z);
        for _ in 0..800 {
            let aq = apply(&q);
            let den = dot(&q, &aq);
            if den < 1e-30 {
                break;
            }
            let alpha = rz / den;
            for k in 0..x.len() {
                step[k] += alpha * q[k];
                r[k] -= alpha * aq[k];
            }
            if dot(&r, &r) < 1e-22 {
                break;
            }
            z = r.iter().zip(&diagonal).map(|(a, b)| a / b).collect();
            let next = dot(&r, &z);
            let beta = next / rz;
            for k in 0..x.len() {
                q[k] = z[k] + beta * q[k];
            }
            rz = next;
        }
        let candidate: Vec<_> = x.iter().zip(&step).map(|(a, b)| a + b).collect();
        let next = score(&residuals(&candidate, preference));
        if next < value {
            x = candidate;
            damping = (damping * 0.4).max(1e-12);
        } else {
            damping = (damping * 10.).min(1e8);
        }
        if sweep % 20 == 0 {
            eprintln!("LM {sweep}: score={value:e} damping={damping:e}");
        }
    }
    let residual = score(&residuals(&x, 0.)).sqrt();
    let mut normals: Vec<Vec<_>> = pieces
        .iter()
        .map(|p| p.edges.iter().map(|e| e.side_normal).collect())
        .collect();
    let mut deviations = vec![];
    for (j, e) in js.iter().enumerate() {
        let angle = x[nc + j];
        let n = e.n * angle.cos() + e.w * angle.sin();
        for &(i, k) in &e.owners {
            normals[i][k] = n.into();
            deviations.push((pieces[i].id.clone(), k, angle.to_degrees().abs()));
        }
    }
    let mut errors = vec![];
    let mut candidates = original.clone();
    for (i, p) in original.iter().enumerate() {
        match rebuild(p, &normals[i], thickness) {
            Ok(s) => {
                candidates[i].inner = s.inner;
                for (k, e) in candidates[i].edges.iter_mut().enumerate() {
                    e.side_normal = normals[i][k];
                    e.bevel_deg = s.bevel_deg[k];
                }
            }
            Err(e) => errors.push(format!("{} candidate solid {e:?}", p.id)),
        }
    }
    let a = audit(&candidates, rims);
    if !a.intersections.is_empty()
        || a.closure_failures > 0
        || a.side_line_failures > 0
        || !a.bevel_violations.is_empty()
        || !a.invalid_convex_solids.is_empty()
    {
        errors.push(format!("candidate failed hard gates: intersections={}, closure={}, side_line={}, bevels={}, convex={}",a.intersections.len(),a.closure_failures,a.side_line_failures,a.bevel_violations.len(),a.invalid_convex_solids.len()));
    }
    if a.bevel_range[1] > max_joint_bevel_deg + 1e-9 {
        errors.push(format!(
            "candidate exceeds owner bevel cap: {} > {}",
            a.bevel_range[1], max_joint_bevel_deg
        ));
    }
    let accepted = errors.is_empty();
    if accepted {
        pieces.clone_from_slice(&candidates);
    }
    SolveReport {
        sweeps,
        residual,
        bisector_deviations_deg: deviations,
        accepted,
        errors,
        candidate_audit: a,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn box_piece(lo: f64, hi: f64, bottom: f64) -> Piece {
        let x: serde_json::Value =
            serde_json::from_str(include_str!("../../tests/fixtures/core_output_ring12.json"))
                .unwrap();
        let mut p: Piece = serde_json::from_value(x["pieces"][0].clone()).unwrap();
        p.outer = vec![[lo, 0., 1.], [hi, 0., 1.], [hi, 1., 1.], [lo, 1., 1.]];
        p.inner = p.outer.iter().map(|x| [x[0], x[1], bottom]).collect();
        p.plane = Plane {
            n: [0., 0., 1.],
            d: 1.,
        };
        let edge = p.edges[0].clone();
        p.edges = [[0., -1., 0.], [1., 0., 0.], [0., 1., 0.], [-1., 0., 0.]]
            .iter()
            .enumerate()
            .map(|(k, &n)| {
                let mut e = edge.clone();
                e.from = k;
                e.to = (k + 1) % 4;
                e.side_normal = n;
                e.kind = "joint".into();
                e.bevel_deg = 0.;
                e
            })
            .collect();
        p
    }
    #[test]
    fn layer_halves_close_without_coincident_lines() {
        let mut pieces = vec![];
        for above in [false, true] {
            for right in [false, true] {
                let mut p = box_piece(
                    if right { 0. } else { -1. },
                    if right { 1. } else { 0. },
                    0.625,
                );
                p.id = format!("{above}-{right}");
                let slope = if above { 0.2 } else { -0.2 };
                if !above {
                    for x in p.outer.iter_mut().chain(&mut p.inner) {
                        x[1] = -x[1];
                    }
                    for e in &mut p.edges {
                        e.side_normal[1] = -e.side_normal[1];
                    }
                }
                for x in &mut p.inner {
                    x[0] += slope * (1. - x[2]);
                }
                for e in &mut p.edges {
                    let n = v(e.side_normal);
                    e.side_normal = v([n[0], n[1], n[0] * slope]).normalize().into();
                }
                pieces.push(p);
            }
        }
        assert!(audit(&pieces, [-2., 2.]).closure_failures > 0);
        let a = audit_layers(&pieces, [-2., 2.]);
        assert_eq!(a.closure_failures, 0);
        assert_eq!(a.side_line_failures, 0);
        assert_eq!(
            a.corner_lines
                .iter()
                .filter(|w| (v(w.outer) - v([0., 0., 1.])).norm() < 1e-9)
                .count(),
            2
        );
    }
    #[test]
    fn own_front_samples_clip_exterior_and_detect_buried_side_void() {
        let mut p = box_piece(0., 1., 0.625);
        let rotation = nalgebra::Rotation3::from_axis_angle(&Vector3::y_axis(), 0.4);
        let rotate = |p: &mut Piece| {
            for x in p.outer.iter_mut().chain(&mut p.inner) {
                *x = (rotation * v(*x)).into();
            }
            p.plane.n = (rotation * v(p.plane.n)).into();
            for e in &mut p.edges {
                e.side_normal = (rotation * v(e.side_normal)).into();
            }
        };
        rotate(&mut p);
        let a = sample_corner_voids(&[p], [-2., 2.], 0.375);
        assert_eq!(a["uncovered"], 0);
        assert!(a["tested"].as_u64().unwrap() > 0);
        assert_eq!(a["depths_in"][0], 0.02);
        assert!(
            (a["depths_in"]
                .as_array()
                .unwrap()
                .last()
                .unwrap()
                .as_f64()
                .unwrap()
                - 0.3)
                .abs()
                < 1e-12
        );
        let mut p = box_piece(0., 1., 0.625);
        p.edges[3].side_normal = v([-1., 0., -0.5]).normalize().into();
        p.inner[0][0] += 0.1875;
        p.inner[3][0] += 0.1875;
        let a = sample_corner_voids(&[p.clone()], [-2., 2.], 0.375);
        let filled = sample_corner_voids(&[p, box_piece(-1., 0.2, 0.625)], [-2., 2.], 0.375);
        assert_eq!(filled["uncovered"], 0);
        assert!(a["uncovered"].as_u64().unwrap() > 0);
        for f in a["failures"].as_array().unwrap() {
            let x: [f64; 3] = serde_json::from_value(f["front_sample"].clone()).unwrap();
            assert!(x[0] >= -1e-9 && x[0] <= 1. + 1e-9 && x[1] >= -1e-9 && x[1] <= 1. + 1e-9);
            assert!((x[2] - 1.).abs() < 1e-12);
        }
    }
    #[test]
    fn independent_sampling_detects_missing_quadrant() {
        let mut pieces = vec![];
        for above in [false, true] {
            for right in [false, true] {
                let mut p = box_piece(
                    if right { 0. } else { -1. },
                    if right { 1. } else { 0. },
                    0.625,
                );
                if !above {
                    for x in p.outer.iter_mut().chain(&mut p.inner) {
                        x[1] = -x[1];
                    }
                    for e in &mut p.edges {
                        e.side_normal[1] = -e.side_normal[1];
                    }
                }
                pieces.push(p);
            }
        }
        let origin_uncovered = |a: serde_json::Value| {
            a["corners"]
                .as_array()
                .unwrap()
                .iter()
                .find(|w| w["outer"] == serde_json::json!([0., 0., 1.]))
                .unwrap()["uncovered"]
                .as_u64()
                .unwrap()
        };
        assert_eq!(
            origin_uncovered(sample_corner_voids_tangent(&pieces, [-2., 2.], 0.375)),
            0
        );
        pieces.pop();
        assert!(origin_uncovered(sample_corner_voids_tangent(&pieces, [-2., 2.], 0.375)) > 0);
    }
    #[test]
    fn complete_sat_overlap_touch_separation_and_containment() {
        let a = box_piece(0., 1., 0.);
        assert!((sat_depth(&a, &box_piece(0.99, 2., 0.)) - 0.01).abs() < 1e-12);
        assert_eq!(sat_depth(&a, &box_piece(1., 2., 0.)), 0.);
        assert_eq!(sat_depth(&a, &box_piece(1.01, 2., 0.)), 0.);
        let b = box_piece(0.4, 0.6, 0.);
        assert!((sat_depth(&a, &b) - 0.6).abs() < 1e-12);
    }
    #[test]
    fn along_line_separation_is_not_closure_failure() {
        let a = audit(
            &[box_piece(0., 1., 0.), box_piece(0., 1., 0.2)],
            [-10., 10.],
        );
        assert_eq!(a.corner_lines.len(), 4);
        assert_eq!(a.closure_failures, 0);
        assert_eq!(a.side_line_failures, 0);
        assert!(a.max_corner_spread > 0.1);
        assert!(a
            .corner_lines
            .iter()
            .all(|c| (c.along_line_depths[0] - c.along_line_depths[1]).abs() > 0.1));
    }
    #[test]
    fn convex_plane_overlap_depth_and_touch() {
        let cube = |lo: f64, hi: f64| {
            vec![
                Plane {
                    n: [1., 0., 0.],
                    d: hi,
                },
                Plane {
                    n: [-1., 0., 0.],
                    d: -lo,
                },
                Plane {
                    n: [0., 1., 0.],
                    d: 1.,
                },
                Plane {
                    n: [0., -1., 0.],
                    d: 0.,
                },
                Plane {
                    n: [0., 0., 1.],
                    d: 1.,
                },
                Plane {
                    n: [0., 0., -1.],
                    d: 0.,
                },
            ]
        };
        let mut p = cube(0., 1.);
        p.extend(cube(0.99, 2.));
        assert!((depth(&p) - 0.01).abs() < 1e-10);
        let mut p = cube(0., 1.);
        p.extend(cube(1., 2.));
        assert_eq!(depth(&p), 0.);
        let mut p = cube(0., 1.);
        p.extend(cube(1.01, 2.));
        assert_eq!(depth(&p), 0.);
    }
    #[test]
    fn global_solve_preserves_frozen_ring_and_normal_thickness() {
        let x: serde_json::Value =
            serde_json::from_str(include_str!("../../tests/fixtures/core_output_ring12.json"))
                .unwrap();
        let mut pieces: Vec<Piece> = serde_json::from_value(x["pieces"].clone()).unwrap();
        let outer: Vec<_> = pieces.iter().map(|p| p.outer.clone()).collect();
        let report = solve(&mut pieces, 0.375, [0., 6.]);
        assert!(report.accepted, "{:?}", report.errors);
        for (p, frozen) in pieces.iter().zip(outer) {
            assert_eq!(p.outer, frozen);
            for (&o, &i) in p.outer.iter().zip(&p.inner) {
                assert!((v(p.plane.n).dot(&(v(o) - v(i))) - 0.375).abs() < 1e-10);
            }
        }
    }
    #[test]
    fn reflection_fixed_corner_null_axis_is_incident() {
        let normals = [
            [0.8633743405698774, 0.5030483701497837, -0.03907793923910679],
            [
                0.9144923725729229,
                -0.40338784116509935,
                0.03133608313282164,
            ],
            [
                -0.9144923725729253,
                -0.40338784116509396,
                0.031336083132821574,
            ],
            [
                -0.8633743405698812,
                0.5030483701497775,
                -0.03907793923910597,
            ],
        ];
        let gram = normals
            .iter()
            .fold(Matrix3::zeros(), |g, &n| g + v(n) * v(n).transpose());
        let svd = gram.svd(false, true);
        let axis = (0..3)
            .min_by(|&i, &j| svd.singular_values[i].total_cmp(&svd.singular_values[j]))
            .unwrap();
        let d = svd.v_t.unwrap().row(axis).transpose();
        for n in normals {
            assert!(v(n).dot(&d).abs() < 1e-12);
        }
    }
    #[test]
    fn ring12_exact_coplanar_rims_are_not_collisions() {
        let x: serde_json::Value =
            serde_json::from_str(include_str!("../../tests/fixtures/core_output_ring12.json"))
                .unwrap();
        let pieces: Vec<Piece> = serde_json::from_value(x["pieces"].clone()).unwrap();
        let a = audit(&pieces, [0., 6.]);
        assert!(a.intersections.is_empty());
        assert!(a.invalid_convex_solids.is_empty());
        assert!(a.bevel_violations.is_empty());
    }
}

/// Independent convex-halfspace occupancy sampling, lengths in inches.
/// Tangent disk lattice has .04-inch spacing and radius .12; depth along the
/// negative mean incident front normal is .04, .08, ... and exactly .8 thickness.
/// Physical rims are excluded; every sample must lie in at least one stone (1e-9).
/// This finite sampling audit is not a proof of continuous void absence.
pub fn sample_corner_voids_tangent(
    pieces: &[Piece],
    rims: [f64; 2],
    thickness: f64,
) -> serde_json::Value {
    let ps: Vec<_> = pieces.iter().map(planes).collect();
    let mut corners: Vec<Vector3<f64>> = vec![];
    for p in pieces {
        for &o in &p.outer {
            let o = v(o);
            if !rims.iter().any(|h| (o[1] - h).abs() < 1e-7)
                && !corners.iter().any(|q| (q - o).norm() < 1e-7)
            {
                corners.push(o);
            }
        }
    }
    let mut failures = vec![];
    let mut tested = 0usize;
    let mut witnesses = vec![];
    for (ci, o) in corners.iter().enumerate() {
        let n = pieces
            .iter()
            .filter(|p| p.outer.iter().any(|&x| (v(x) - o).norm() < 1e-7))
            .fold(Vector3::zeros(), |s, p| s + v(p.plane.n))
            .normalize();
        let u = Vector3::y().cross(&n).normalize();
        let w = n.cross(&u).normalize();
        let mut depths = vec![];
        let mut d = 0.04;
        while d < 0.8 * thickness - 1e-12 {
            depths.push(d);
            d += 0.04;
        }
        if 0.8 * thickness >= 0.04 {
            depths.push(0.8 * thickness);
        }
        let mut count = 0;
        for i in -3_i32..=3 {
            for j in -3_i32..=3 {
                if i * i + j * j > 9 {
                    continue;
                }
                for &depth in &depths {
                    let x = o + u * (i as f64 * 0.04) + w * (j as f64 * 0.04) - n * depth;
                    tested += 1;
                    if !ps
                        .iter()
                        .any(|p| p.iter().all(|h| v(h.n).dot(&x) <= h.d + 1e-9))
                    {
                        count += 1;
                        let nearest = ps
                            .iter()
                            .enumerate()
                            .map(|(pi, p)| {
                                let (face, margin) = p
                                    .iter()
                                    .enumerate()
                                    .map(|(fi, h)| (fi, v(h.n).dot(&x) - h.d))
                                    .max_by(|a, b| a.1.total_cmp(&b.1))
                                    .unwrap();
                                (pi, face, margin)
                            })
                            .min_by(|a, b| a.2.total_cmp(&b.2))
                            .unwrap();
                        failures.push(serde_json::json!({"corner":ci,"sample":<[f64;3]>::from(x),"lateral":[i as f64*0.04,j as f64*0.04],"depth":depth,"nearest_stone":pieces[nearest.0].id,"excluding_face_index":nearest.1,"signed_halfspace_excess_in":nearest.2}));
                    }
                }
            }
        }
        witnesses.push(serde_json::json!({"corner":ci,"outer":<[f64;3]>::from(*o),"normal":<[f64;3]>::from(n),"tangent_u":<[f64;3]>::from(u),"tangent_v":<[f64;3]>::from(w),"uncovered":count}));
    }
    serde_json::json!({"tested":tested,"uncovered":failures.len(),"passed":failures.is_empty(),"corners":witnesses,"failures":failures,"sampling":"tangent disk integer lattice i²+j²<=9, spacing .04in, radius .12in; depths .04in increments plus exact .8 thickness; union of all stone halfspaces tolerance 1e-9in"})
}

/// Gating front-face occupancy samples, lengths in inches. Each non-rim corner
/// is sampled independently on every incident stone's own outer polygon, then
/// moved inward along its own front normal. This finite audit is not a proof.
pub fn sample_corner_voids(pieces: &[Piece], rims: [f64; 2], thickness: f64) -> serde_json::Value {
    let ps: Vec<_> = pieces.iter().map(planes).collect();
    let bounds: Vec<_> = pieces
        .iter()
        .map(|p| {
            let mut lo = Vector3::repeat(f64::INFINITY);
            let mut hi = Vector3::repeat(f64::NEG_INFINITY);
            for x in p.outer.iter().chain(&p.inner) {
                lo = lo.inf(&v(*x));
                hi = hi.sup(&v(*x));
            }
            (lo, hi)
        })
        .collect();
    let mut depths = vec![];
    let mut d = 0.02;
    while d < 0.8 * thickness - 1e-12 {
        depths.push(d);
        d += 0.02;
    }
    if 0.8 * thickness >= 0.02 {
        depths.push(0.8 * thickness);
    }
    let mut failures = vec![];
    let mut witnesses = vec![];
    let mut tested = 0usize;
    for (pi, p) in pieces.iter().enumerate() {
        let n = v(p.plane.n).normalize();
        let u = (v(p.outer[1]) - v(p.outer[0])).normalize();
        let w = n.cross(&u).normalize();
        let center = p.outer.iter().fold(Vector3::zeros(), |a, x| a + v(*x)) / p.outer.len() as f64;
        for (k, outer) in p.outer.iter().enumerate() {
            let o = v(*outer);
            if rims.iter().any(|h| (o[1] - h).abs() < 1e-7) {
                continue;
            }
            let mut count = 0usize;
            let mut front_count = 0usize;
            for i in -6_i32..=6 {
                for j in -6_i32..=6 {
                    if i * i + j * j > 36 {
                        continue;
                    }
                    let front = o + u * (i as f64 * 0.02) + w * (j as f64 * 0.02);
                    // Polygon-edge planes, not beveled side planes: front domain only.
                    if (0..p.outer.len()).any(|e| {
                        let a = v(p.outer[e]);
                        let b = v(p.outer[(e + 1) % p.outer.len()]);
                        let mut h = (b - a).cross(&n).normalize();
                        if h.dot(&(center - a)) > 0. {
                            h = -h;
                        }
                        h.dot(&(front - a)) > 1e-9
                    }) {
                        continue;
                    }
                    front_count += 1;
                    for &depth in &depths {
                        let x = front - n * depth;
                        tested += 1;
                        if ps.iter().enumerate().any(|(q, hs)| {
                            let (lo, hi) = &bounds[q];
                            (0..3).all(|a| x[a] >= lo[a] - 1e-9 && x[a] <= hi[a] + 1e-9)
                                && hs.iter().all(|h| v(h.n).dot(&x) <= h.d + 1e-9)
                        }) {
                            continue;
                        }
                        count += 1;
                        let nearest = ps
                            .iter()
                            .enumerate()
                            .map(|(q, hs)| {
                                let (face, excess) = hs
                                    .iter()
                                    .enumerate()
                                    .map(|(f, h)| (f, v(h.n).dot(&x) - h.d))
                                    .max_by(|a, b| a.1.total_cmp(&b.1))
                                    .unwrap();
                                (q, face, excess)
                            })
                            .min_by(|a, b| a.2.total_cmp(&b.2))
                            .unwrap();
                        failures.push(serde_json::json!({"stone":p.id,"piece_index":pi,"corner_index":k,"outer":outer,"front_sample":<[f64;3]>::from(front),"normal":p.plane.n,"sample":<[f64;3]>::from(x),"lateral":[i as f64*0.02,j as f64*0.02],"depth":depth,"nearest_stone":pieces[nearest.0].id,"excluding_face_index":nearest.1,"signed_halfspace_excess_in":nearest.2}));
                    }
                }
            }
            witnesses.push(serde_json::json!({"stone":p.id,"corner_index":k,"outer":outer,"normal":p.plane.n,"front_samples":front_count,"tested":front_count*depths.len(),"uncovered":count}));
        }
    }
    serde_json::json!({"tested":tested,"uncovered":failures.len(),"passed":failures.is_empty(),"corners":witnesses,"failures":failures,"depths_in":depths,"sampling":"Per incident stone/non-rim corner: own front-plane .02in lattice i²+j²<=36 (radius .12in), clipped to own outer polygon, inward own unit normal at .02in depth increments through exact .8 thickness; union of ALL stone convex halfspaces tolerance 1e-9in. No deduplication between incidences."})
}

use nalgebra::Vector3;
use serde_json::{json, Value};
use vstone_core::model::Piece;
fn v(x: [f64; 3]) -> Vector3<f64> {
    x.into()
}
pub fn stats(mut x: Vec<f64>) -> Value {
    x.sort_by(f64::total_cmp);
    if x.is_empty() {
        Value::Null
    } else {
        json!({"count":x.len(),"min":x[0],"max":x.last(),"median":if x.len().is_multiple_of(2){(x[x.len()/2-1]+x[x.len()/2])/2.}else{x[x.len()/2]}})
    }
}
fn area(x: &[[f64; 3]]) -> f64 {
    (0..x.len())
        .fold(Vector3::zeros(), |a, i| {
            a + v(x[i]).cross(&v(x[(i + 1) % x.len()]))
        })
        .norm()
        / 2.
}
pub fn metrics(ps: &[Piece]) -> Value {
    let mut ring = vec![];
    let mut slant = vec![];
    let mut edges = vec![];
    let mut tri = vec![];
    let mut hex = vec![];
    for p in ps {
        if !p.partial {
            let r = area(&p.inner) / area(&p.outer);
            if p.outer.len() == 3 {
                tri.push(r)
            } else if p.outer.len() == 6 {
                hex.push(r)
            }
        }
        for (ei, e) in p.edges.iter().enumerate() {
            if e.kind != "joint" {
                continue;
            }
            let Some(q) = ps.iter().find(|q| Some(&q.id) == e.neighbor.as_ref()) else {
                continue;
            };
            if p.id >= q.id {
                continue;
            }
            let n = v(e.side_normal).normalize();
            // Oriented face/side dihedrals, so widening does not fold to narrowing.
            let d = (n.dot(&v(p.plane.n).normalize()).clamp(-1., 1.).asin()
                + n.dot(&v(q.plane.n).normalize()).clamp(-1., 1.).asin())
            .abs()
            .to_degrees();
            let r = (p.outer[e.from][1] - p.outer[e.to][1]).abs() < 1e-7;
            if r {
                ring.push(d)
            } else {
                slant.push(d)
            }
            edges.push(json!({"a":p.id,"edge":ei,"b":q.id,"kind":if r{"ring"}else{"slanted"},"imbalance_deg":d}));
        }
    }
    let all = ring.iter().chain(&slant).copied().collect();
    json!({"imbalance_deg":{"all":stats(all),"ring":stats(ring),"slanted":stats(slant)},"back_front_area_ratio":{"triangles":stats(tri),"hexagons":stats(hex)},"edges":edges})
}
// Exact line/convex-halfspace clipping, parameter in inches.
fn clip(
    mut a: f64,
    mut b: f64,
    origin: Vector3<f64>,
    dir: Vector3<f64>,
    hs: &[(Vector3<f64>, f64)],
) -> Option<(f64, f64)> {
    for (n, d) in hs {
        let c = n.dot(&dir);
        let e = d - n.dot(&origin);
        if c.abs() < 1e-12 {
            if e < -1e-9 {
                return None;
            }
        } else if c > 0. {
            b = b.min(e / c)
        } else {
            a = a.max(e / c)
        }
        if a > b {
            return None;
        }
    }
    Some((a, b))
}
fn planes(p: &Piece, th: f64) -> Vec<(Vector3<f64>, f64)> {
    let center = p
        .outer
        .iter()
        .chain(&p.inner)
        .fold(Vector3::zeros(), |s, &x| s + v(x))
        / (2 * p.outer.len()) as f64;
    let mut hs = vec![(v(p.plane.n), p.plane.d), (-v(p.plane.n), -p.plane.d + th)];
    for e in &p.edges {
        let mut n = v(e.side_normal).normalize();
        let mut d = n.dot(&v(p.outer[e.from]));
        if n.dot(&center) > d {
            n = -n;
            d = -d
        }
        hs.push((n, d))
    }
    hs
}
/// Finite directional cross-section audit. Widths are exact on sampled lines;
/// maxima are lower bounds, not a continuous certificate. All distances inches.
pub fn corner_gaps(ps: &[Piece], rims: [f64; 2], th: f64) -> Value {
    let solids: Vec<_> = ps.iter().map(|p| planes(p, th)).collect();
    let mut corners: Vec<Vector3<f64>> = vec![];
    for p in ps {
        for &x in &p.outer {
            let o = v(x);
            if !rims.iter().any(|h| (o.y - h).abs() < 1e-7)
                && !corners.iter().any(|q| (q - o).norm() < 1e-7)
            {
                corners.push(o)
            }
        }
    }
    let mut results = vec![];
    for o in corners {
        let owners: Vec<_> = ps
            .iter()
            .enumerate()
            .filter(|(_, p)| p.outer.iter().any(|&x| (v(x) - o).norm() < 1e-7))
            .collect();
        let near: Vec<_> = ps
            .iter()
            .enumerate()
            .filter(|(_, p)| {
                p.outer
                    .iter()
                    .chain(&p.inner)
                    .any(|&x| (v(x) - o).norm() < 3.)
            })
            .map(|(i, _)| &solids[i])
            .collect();
        let mut max_width = 0_f64;
        let mut max_depth = 0_f64;
        let mut overlap = 0_f64;
        let mut overlap_depth = 0_f64;
        let mut witness = Value::Null;
        for (_, p) in owners {
            let n = v(p.plane.n).normalize();
            let u = (v(p.outer[1]) - v(p.outer[0])).normalize();
            let w = n.cross(&u);
            let c = p.outer.iter().fold(Vector3::zeros(), |s, &x| s + v(x)) / p.outer.len() as f64;
            let front: Vec<_> = p
                .edges
                .iter()
                .map(|e| {
                    let a = v(p.outer[e.from]);
                    let mut h = (v(p.outer[e.to]) - a).cross(&n).normalize();
                    if h.dot(&(c - a)) > 0. {
                        h = -h
                    }
                    (h, h.dot(&a))
                })
                .collect();
            for angle in 0..32 {
                let t = std::f64::consts::PI * angle as f64 / 32.;
                let dir = u * t.cos() + w * t.sin();
                let Some((lo, hi)) = clip(-0.3, 0.3, o, dir, &front) else {
                    continue;
                };
                for di in 1..=75 {
                    let depth = th * di as f64 / 75.;
                    let origin = o - n * depth;
                    let mut ints: Vec<_> = near
                        .iter()
                        .filter_map(|hs| clip(lo, hi, origin, dir, hs))
                        .collect();
                    ints.sort_by(|a, b| a.0.total_cmp(&b.0));
                    let mut end = lo;
                    for &(a, b) in &ints {
                        let gap = a - end;
                        if gap > max_width {
                            max_width = gap;
                            witness = json!({"stone":p.id,"depth":depth,"angle_index":angle,"interval":[end,a]})
                        }
                        if gap > 1e-7 {
                            max_depth = max_depth.max(depth)
                        }
                        end = end.max(b)
                    }
                    if hi - end > 1e-7 {
                        max_depth = max_depth.max(depth)
                    }
                    if hi - end > max_width {
                        max_width = hi - end;
                        witness = json!({"stone":p.id,"depth":depth,"angle_index":angle,"interval":[end,hi]})
                    }
                    for a in 0..ints.len() {
                        for b in a + 1..ints.len() {
                            let chord = ints[a].1.min(ints[b].1) - ints[a].0.max(ints[b].0);
                            overlap = overlap.max(chord);
                            if chord > 1e-7 {
                                overlap_depth = overlap_depth.max(depth)
                            }
                        }
                    }
                }
            }
        }
        results.push(json!({"outer":<[f64;3]>::from(o),"largest_void_width_in_lower_bound":max_width,"deepest_void_in_sampled":max_depth,"largest_overlap_chord_in":overlap,"deepest_overlap_in_sampled":overlap_depth,"width_witness":witness}));
    }
    json!({"method":"exact interval union of convex solids on 32 own-front tangent diameters per incidence, radius .3 inch clipped to own front domain, 75 depths through full thickness. Width maxima lower bounds; finite audit cannot certify .015 continuous gate.","max_void_width_in_lower_bound":results.iter().map(|r|r["largest_void_width_in_lower_bound"].as_f64().unwrap()).fold(0_f64,f64::max),"max_void_depth_in_sampled":results.iter().map(|r|r["deepest_void_in_sampled"].as_f64().unwrap()).fold(0_f64,f64::max),"corners":results})
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn interval_clip_handles_parallel_miss_and_exact_walls() {
        let hs = vec![(Vector3::x(), 2.), (-Vector3::x(), 1.), (Vector3::y(), 0.)];
        assert_eq!(
            clip(-10., 10., Vector3::zeros(), Vector3::x(), &hs),
            Some((-1., 2.))
        );
        assert!(clip(-10., 10., Vector3::y(), Vector3::x(), &hs).is_none());
    }
    #[test]
    fn oriented_taper_does_not_fold_widening_angles() {
        let n = Vector3::x();
        let a = Vector3::new(30_f64.to_radians().sin(), 30_f64.to_radians().cos(), 0.);
        let b = a;
        let imbalance = (n.dot(&a).asin() + n.dot(&b).asin()).abs().to_degrees();
        assert!((imbalance - 60.).abs() < 1e-10);
    }
    #[test]
    fn area_is_rotation_and_translation_invariant() {
        let x = [[0., 0., 0.], [2., 0., 0.], [0., 3., 0.]];
        let y = [[1., 2., 3.], [1., 4., 3.], [1., 2., 6.]];
        assert_eq!(area(&x), 3.);
        assert_eq!(area(&y), 3.);
    }
}

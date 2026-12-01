//! Owner back-aligned ring-trace construction. Frozen outer polygons; inch lengths.
use nalgebra::Vector3;
use serde_json::{json, Value};
use vstone_core::{corner_joints as cj, model::Piece};
fn v(x: [f64; 3]) -> Vector3<f64> {
    x.into()
}
#[derive(Clone)]
struct Corner {
    p: Vector3<f64>,
    owners: Vec<(usize, usize)>,
    edges: Vec<usize>,
    mid: bool,
    mean: Vector3<f64>,
}
#[derive(Clone)]
struct Edge {
    ends: [usize; 2],
    owners: Vec<(usize, usize)>,
    n: Vector3<f64>,
    ring: bool,
}
fn required_plane(edge: Vector3<f64>, down_normal: Vector3<f64>) -> Vector3<f64> {
    edge.cross(&down_normal.cross(&Vector3::y()).normalize())
        .normalize()
}
fn apply(c: usize, d: Vector3<f64>, cs: &[Corner], es: &mut [Edge]) {
    for &e in &cs[c].edges {
        es[e].n = (cs[es[e].ends[1]].p - cs[es[e].ends[0]].p)
            .cross(&d)
            .normalize();
    }
}
fn build(base: &[Piece], es: &[Edge], thickness: f64) -> Result<Vec<Piece>, String> {
    let mut ns: Vec<Vec<_>> = base
        .iter()
        .map(|p| p.edges.iter().map(|e| e.side_normal).collect())
        .collect();
    for e in es {
        for &(i, k) in &e.owners {
            ns[i][k] = e.n.into();
        }
    }
    base.iter()
        .enumerate()
        .map(|(i, p)| {
            let s = cj::rebuild(p, &ns[i], thickness).map_err(|e| format!("{} {e:?}", p.id))?;
            let mut q = p.clone();
            q.inner = s.inner;
            for (k, e) in q.edges.iter_mut().enumerate() {
                e.side_normal = ns[i][k];
                e.bevel_deg = s.bevel_deg[k];
            }
            Ok(q)
        })
        .collect()
}
fn march(cs: &[Corner], original: &[Edge], middle: bool) -> (Vec<Edge>, Vec<Value>) {
    let mut es = original.to_vec();
    let mut mids: Vec<_> = (0..cs.len())
        .filter(|&i| cs[i].mid && cs[i].edges.iter().any(|&e| !original[e].owners.is_empty()))
        .collect();
    mids.sort_by(|&i, &j| cs[i].p.y.total_cmp(&cs[j].p.y).then(i.cmp(&j)));
    let mut levels: Vec<Vec<usize>> = vec![];
    for i in mids {
        if let Some(g) = levels
            .last_mut()
            .filter(|g| (cs[g[0]].p.y - cs[i].p.y).abs() < 1e-7)
        {
            g.push(i)
        } else {
            levels.push(vec![i])
        }
    }
    let anchor = if middle { levels.len() / 2 } else { 0 };
    for &m in &levels[anchor] {
        apply(m, cs[m].mean, cs, &mut es)
    }
    let mut logs =
        vec![json!({"row":anchor,"direction":"anchor","mid_corner_count":levels[anchor].len()})];
    let walk = |rows: Vec<usize>, up: bool, es: &mut Vec<Edge>, logs: &mut Vec<Value>| {
        for row in rows {
            let mut witnesses = vec![];
            for &m in &levels[row] {
                let downs: Vec<_> = cs[m]
                    .edges
                    .iter()
                    .filter_map(|&e| {
                        let p = if es[e].ends[0] == m {
                            es[e].ends[1]
                        } else {
                            es[e].ends[0]
                        };
                        if if up {
                            cs[p].p.y < cs[m].p.y - 1e-7
                        } else {
                            cs[p].p.y > cs[m].p.y + 1e-7
                        } {
                            Some((e, p))
                        } else {
                            None
                        }
                    })
                    .collect();
                let mut required = vec![];
                for &(e, p) in &downs {
                    let below = cs[p].edges.iter().copied().find(|&q| {
                        !es[q].ring
                            && q != e
                            && es[q].ends.iter().any(|&c| {
                                cs[c].mid
                                    && if up {
                                        cs[c].p.y < cs[p].p.y - 1e-7
                                    } else {
                                        cs[c].p.y > cs[p].p.y + 1e-7
                                    }
                            })
                    });
                    if let Some(b) = below {
                        let normal = required_plane(cs[p].p - cs[m].p, es[b].n);
                        required.push(normal);
                    }
                }
                let direction = if required.len() == 2 {
                    let d = required[0].cross(&required[1]);
                    if d.norm() > 1e-10 {
                        let d = d.normalize();
                        if d.dot(&cs[m].mean) < 0. {
                            -d
                        } else {
                            d
                        }
                    } else {
                        cs[m].mean
                    }
                } else {
                    cs[m].mean
                };
                let residual = required
                    .iter()
                    .map(|n| n.dot(&direction).abs())
                    .fold(0_f64, f64::max);
                apply(m, direction, cs, es);
                witnesses.push(json!({"corner":m,"outer":<[f64;3]>::from(cs[m].p),"required_trace_count":required.len(),"trace_residual":residual,"direction":<[f64;3]>::from(direction)}));
            }
            logs.push(json!({"row":row,"direction":if up{"up"}else{"down"},"corners":witnesses}));
        }
    };
    walk(
        ((anchor + 1)..levels.len()).collect(),
        true,
        &mut es,
        &mut logs,
    );
    if middle {
        walk((0..anchor).rev().collect(), false, &mut es, &mut logs)
    }
    (es, logs)
}
type LocalEvaluation = (Vec<f64>, Vec<(usize, Piece)>, Vec<Edge>);
fn optimize(
    cs: &[Corner],
    original: &[Edge],
    base: &[Piece],
    thickness: f64,
    weight: f64,
) -> (Vec<Edge>, Vec<Value>) {
    let mut es = original.to_vec();
    let mids: Vec<_> = (0..cs.len())
        .filter(|&c| cs[c].mid && cs[c].edges.iter().any(|&e| !original[e].owners.is_empty()))
        .collect();
    let mut directions: Vec<_> = cs.iter().map(|c| c.mean).collect();
    for &m in &mids {
        apply(m, directions[m], cs, &mut es)
    }
    let mut ps = build(base, &es, thickness).unwrap();
    let mut log = vec![];
    for sweep in 0..1000 {
        let mut moved = 0;
        let mut max_step = 0_f64;
        for &m in &mids {
            let mut ids: Vec<_> = cs[m]
                .edges
                .iter()
                .flat_map(|&e| es[e].owners.iter().map(|x| x.0))
                .collect();
            ids.sort_unstable();
            ids.dedup();
            if ids.is_empty() {
                continue;
            }
            let local: Vec<_> = cs
                .iter()
                .filter(|c| c.owners.iter().any(|(i, _)| ids.contains(i)))
                .collect();
            let evaluate = |direction: Vector3<f64>| -> Option<LocalEvaluation> {
                let mut edges = es.clone();
                apply(m, direction, cs, &mut edges);
                let mut changes = vec![];
                for &i in &ids {
                    let mut ns: Vec<_> = base[i].edges.iter().map(|e| e.side_normal).collect();
                    for &e in &cs[m].edges {
                        for &(q, k) in &edges[e].owners {
                            if q == i {
                                ns[k] = edges[e].n.into()
                            }
                        }
                    } // Other mids retain their latest exact planes.
                    for e in &edges {
                        for &(q, k) in &e.owners {
                            if q == i {
                                ns[k] = e.n.into()
                            }
                        }
                    }
                    let solid = cj::rebuild(&base[i], &ns, thickness).ok()?;
                    if solid.bevel_deg.iter().any(|&b| b > 30.) {
                        return None;
                    }
                    let mut p = ps[i].clone();
                    p.inner = solid.inner;
                    for (k, e) in p.edges.iter_mut().enumerate() {
                        e.side_normal = ns[k];
                        e.bevel_deg = solid.bevel_deg[k];
                    }
                    changes.push((i, p));
                }
                let mut residual = vec![];
                for c in &local {
                    for a in 0..c.owners.len() {
                        for b in a + 1..c.owners.len() {
                            let (i, k) = c.owners[a];
                            let (j, l) = c.owners[b];
                            if !ids.contains(&i) && !ids.contains(&j) {
                                continue;
                            }
                            let get = |i: usize, k: usize| {
                                v(changes
                                    .iter()
                                    .find(|(q, _)| *q == i)
                                    .map(|(_, p)| p)
                                    .unwrap_or(&ps[i])
                                    .inner[k])
                            };
                            residual.extend((get(i, k) - get(j, l)).iter().copied());
                        }
                    }
                }
                residual.extend(((direction - cs[m].mean) * weight.sqrt()).iter().copied());
                Some((residual, changes, edges))
            };
            let d = directions[m];
            let tangent = if d.y.abs() < 0.9 {
                d.cross(&Vector3::y()).normalize()
            } else {
                d.cross(&Vector3::x()).normalize()
            };
            let other = d.cross(&tangent);
            let Some((r, _, _)) = evaluate(d) else {
                continue;
            };
            let eps = 1e-5;
            let Some((a, _, _)) = evaluate((d + tangent * eps).normalize()) else {
                continue;
            };
            let Some((b, _, _)) = evaluate((d + other * eps).normalize()) else {
                continue;
            };
            let mut h00 = 1e-10;
            let mut h01 = 0.;
            let mut h11 = 1e-10;
            let mut g0 = 0.;
            let mut g1 = 0.;
            for k in 0..r.len() {
                let a = (a[k] - r[k]) / eps;
                let b = (b[k] - r[k]) / eps;
                h00 += a * a;
                h01 += a * b;
                h11 += b * b;
                g0 += a * r[k];
                g1 += b * r[k];
            }
            let det = h00 * h11 - h01 * h01;
            let x = (-h11 * g0 + h01 * g1) / det;
            let y = (h01 * g0 - h00 * g1) / det;
            let delta = tangent * x + other * y;
            let delta = delta * (0.15_f64 / delta.norm().max(0.15));
            let initial = r.iter().map(|r| r * r).sum::<f64>();
            for k in 0..12 {
                let fraction = 0.5_f64.powi(k);
                let dn = (d + delta * fraction).normalize();
                if let Some((r, changes, edges)) = evaluate(dn) {
                    if r.iter().map(|r| r * r).sum::<f64>() < initial - 1e-18 {
                        for (i, p) in changes {
                            ps[i] = p;
                        }
                        es = edges;
                        directions[m] = dn;
                        max_step = max_step.max(delta.norm() * fraction);
                        moved += 1;
                        break;
                    }
                }
            }
        }
        log.push(json!({"sweep":sweep,"moved":moved,"max_direction_step":max_step}));
        if moved == 0 || max_step < 1e-7 {
            break;
        }
    }
    (es, log)
}
fn full_graph(
    input: &Value,
    base: &[Piece],
    t: &vstone_core::rectified::Rectified,
) -> (Vec<Corner>, Vec<Edge>) {
    let points: Vec<[f64; 3]> = serde_json::from_value(input["c4"]["corners"].clone()).unwrap();
    let polygons: Vec<Vec<usize>> =
        serde_json::from_value(input["c4"]["polygons"].clone()).unwrap();
    let planes: Vec<vstone_core::model::Plane> =
        serde_json::from_value(input["c4"]["planes"].clone()).unwrap();
    let mut normals: Vec<_> = planes.iter().map(|p| v(p.n)).collect();
    for ids in &polygons[normals.len()..] {
        normals.push(
            (v(points[ids[1]]) - v(points[ids[0]]))
                .cross(&(v(points[ids[2]]) - v(points[ids[0]])))
                .normalize(),
        );
    }
    let mut cs: Vec<_> = points
        .iter()
        .map(|&p| Corner {
            p: v(p),
            owners: vec![],
            edges: vec![],
            mid: false,
            mean: Vector3::zeros(),
        })
        .collect();
    let mut es: Vec<Edge> = vec![];
    let mut poly_edges = vec![];
    for (i, ids) in polygons.iter().enumerate() {
        let mut pe = vec![];
        for (k, &a) in ids.iter().enumerate() {
            cs[a].mean += normals[i];
            let b = ids[(k + 1) % ids.len()];
            let ends = [a.min(b), a.max(b)];
            let e = es.iter().position(|e| e.ends == ends).unwrap_or_else(|| {
                es.push(Edge {
                    ends,
                    owners: vec![],
                    n: Vector3::zeros(),
                    ring: (points[a][1] - points[b][1]).abs() < 1e-8,
                });
                es.len() - 1
            });
            pe.push(e);
        }
        poly_edges.push(pe);
    }
    for (i, e) in es.iter().enumerate() {
        for &c in &e.ends {
            cs[c].edges.push(i)
        }
    }
    for (i, c) in cs.iter_mut().enumerate() {
        let tc = &t.corners[i];
        c.mid = t.delaunay.tiles[tc.seeds[0]].row == t.delaunay.tiles[tc.seeds[1]].row;
        c.mean = -c.mean.normalize();
    }
    for e in &mut es {
        e.ring = !cs[e.ends[0]].mid
            && !cs[e.ends[1]].mid
            && (cs[e.ends[0]].p.y - cs[e.ends[1]].p.y).abs() < 1e-8;
        e.n = if e.ring {
            Vector3::y()
        } else {
            let m = e
                .ends
                .iter()
                .copied()
                .find(|&c| cs[c].mid)
                .expect("full slanted edge has a mid corner");
            (cs[e.ends[1]].p - cs[e.ends[0]].p)
                .cross(&cs[m].mean)
                .normalize()
        };
    }
    for (i, p) in base.iter().enumerate() {
        let polygon: usize = p.id.trim_start_matches('A').parse().unwrap();
        for (k, &o) in p.outer.iter().enumerate() {
            if let Some(c) = cs.iter_mut().find(|c| (c.p - v(o)).norm() < 1e-7) {
                c.owners.push((i, k));
            }
        }
        for (k, edge) in p.edges.iter().enumerate() {
            if edge.kind != "joint" {
                continue;
            }
            let a = v(p.outer[edge.from]);
            let b = v(p.outer[edge.to]);
            let e = poly_edges[polygon]
                .iter()
                .copied()
                .find(|&e| {
                    let origin = cs[es[e].ends[0]].p;
                    let axis = (cs[es[e].ends[1]].p - origin).normalize();
                    (a - origin).cross(&axis).norm() < 1e-7
                        && (b - origin).cross(&axis).norm() < 1e-7
                })
                .expect("clipped edge lies on full polygon edge");
            es[e].owners.push((i, k));
        }
    }
    (cs, es)
}

fn main() {
    let args: Vec<_> = std::env::args().collect();
    let mut input: Value = serde_json::from_slice(&std::fs::read(&args[1]).unwrap()).unwrap();
    let base: Vec<Piece> =
        serde_json::from_value(input["assembly"]["Ok"]["pieces"].clone()).unwrap();
    let rims = serde_json::from_value(input["assembly"]["Ok"]["rim_heights"].clone()).unwrap();
    let thickness = input["assembly"]["Ok"]["pieces"][0]["thickness"]
        .as_f64()
        .unwrap_or(0.375);
    let baseline: Value = serde_json::from_slice(&std::fs::read(&args[2]).unwrap()).unwrap();
    let params: vstone_core::model::Params =
        serde_json::from_value(baseline["params"].clone()).unwrap();
    let profile: Vec<[f64; 2]> = serde_json::from_slice(&std::fs::read(&args[3]).unwrap()).unwrap();
    let surface = vstone_core::surface::Surface::from_profile(&profile)
        .unwrap()
        .for_pattern(params.pattern);
    let topology = vstone_core::rectified::build_with_phase(
        &surface,
        &params,
        input["phase"].as_f64().unwrap(),
    )
    .unwrap();
    let (cs, es) = full_graph(&input, &base, &topology);
    let initial = build(&base, &es, thickness).expect("baseline rebuild");
    let initial_error = base
        .iter()
        .zip(&initial)
        .flat_map(|(a, b)| {
            a.inner
                .iter()
                .zip(&b.inner)
                .map(|(a, b)| (v(*a) - v(*b)).norm())
        })
        .fold(0_f64, f64::max);
    assert!(
        initial_error < 1e-7,
        "full graph does not reproduce baseline: {initial_error}"
    );
    eprintln!("initial frozen graph rebuild max inner discrepancy {initial_error:.16e} in");
    let mut attempts = vec![];
    let mut final_ps = base.clone();
    let mut best_spread = f64::INFINITY;
    let mut selected = 0;
    for mode in 0..5 {
        let middle = mode == 1;
        let (e, trace) = if mode < 2 {
            march(&cs, &es, middle)
        } else {
            optimize(&cs, &es, &base, thickness, [0.0001, 0.001, 0.01][mode - 2])
        };
        let ps = match build(&base, &e, thickness) {
            Ok(p) => p,
            Err(error) => {
                attempts.push(json!({"method":if mode>=2{"least-squares"}else if middle{"middle-out"}else{"bottom-up"},"build_error":error,"trace":trace,"accepted":false}));
                continue;
            }
        };
        let a = cj::audit_layers(&ps, rims);
        let all_spreads: Vec<_> = cs
            .iter()
            .filter(|c| c.owners.len() > 1 && !rims.iter().any(|h| (c.p.y - h).abs() < 1e-7))
            .map(|c| {
                let mut spread = 0_f64;
                for &(i, k) in &c.owners {
                    for &(j, l) in &c.owners {
                        spread = spread.max((v(ps[i].inner[k]) - v(ps[j].inner[l])).norm());
                    }
                }
                (<[f64; 3]>::from(c.p), spread)
            })
            .collect();
        let void = cj::sample_corner_voids(&ps, rims, thickness);
        let mut rows: Vec<Value> = vec![];
        let mut heights: Vec<f64> = cs
            .iter()
            .filter(|c| c.mid && c.edges.iter().any(|&q| !e[q].owners.is_empty()))
            .map(|c| c.p.y)
            .collect();
        heights.sort_by(f64::total_cmp);
        heights.dedup_by(|a, b| (*a - *b).abs() < 1e-7);
        for (h, &y) in heights.iter().enumerate() {
            let nearest = |yy: f64| {
                heights
                    .iter()
                    .enumerate()
                    .min_by(|(_, a), (_, b)| (**a - yy).abs().total_cmp(&(**b - yy).abs()))
                    .unwrap()
                    .0
            };
            let stats = |mut x: Vec<f64>| {
                x.sort_by(f64::total_cmp);
                json!({"count":x.len(),"max":x.last(),"median":x.get(x.len()/2)})
            };
            let mut slant = vec![];
            let mut ring = vec![];
            for q in &e {
                let yy = (cs[q.ends[0]].p.y + cs[q.ends[1]].p.y) * 0.5;
                if nearest(yy) != h {
                    continue;
                }
                for &(i, k) in &q.owners {
                    if q.ring {
                        ring.push(ps[i].edges[k].bevel_deg)
                    } else {
                        slant.push(ps[i].edges[k].bevel_deg)
                    }
                }
            }
            let spreads: Vec<_> = all_spreads
                .iter()
                .filter(|(p, _)| nearest(p[1]) == h)
                .map(|(_, s)| *s)
                .collect();
            rows.push(json!({"row":h,"height":y,"slanted_bevel_deg":stats(slant),"ring_bevel_deg":stats(ring),"back_spread_in":stats(spreads)}));
        }
        let mut spreads: Vec<_> = all_spreads.iter().map(|(_, s)| *s).collect();
        spreads.sort_by(f64::total_cmp);
        let bevel_trigger = rows.iter().any(|r| {
            r["slanted_bevel_deg"]["max"].as_f64().unwrap_or(0.) > 13.3371
                || r["ring_bevel_deg"]["max"].as_f64().unwrap_or(0.) > 16.31235
        }) || a.bevel_range[1] >= 29.;
        let accepted = a.max_corner_spread <= 0.005
            && a.max_sat_penetration <= 0.001
            && a.closure_failures == 0
            && a.side_line_failures == 0
            && a.invalid_convex_solids.is_empty()
            && void["passed"] == true
            && a.bevel_range[1] <= 30.;
        attempts.push(json!({"method":if mode>=2{"least-squares"}else if middle{"middle-out"}else{"bottom-up"},"weight":if mode>=2{Some([0.0001,0.001,0.01][mode-2])}else{None},"accepted":accepted,"bevel_trigger":bevel_trigger,"rows":rows,"trace":trace,"pieces":ps,"spread_median_in":spreads[spreads.len()/2],"audit":a,"void_audit":void}));
        if a.max_corner_spread < best_spread {
            best_spread = a.max_corner_spread;
            selected = attempts.len() - 1;
            final_ps = ps;
        }
        if mode < 2 && accepted && !bevel_trigger {
            break;
        }
    }
    for k in [
        "audit",
        "void_audit",
        "prescribed_corner_audit",
        "tangent_void_audit_informational",
        "metrics",
    ] {
        input.as_object_mut().unwrap().remove(k);
    }
    input["assembly"]["Ok"]["pieces"] = serde_json::to_value(&final_ps).unwrap();
    input["row_march_attempts"] = json!(attempts);
    input["accepted"] = attempts[selected]["accepted"].clone();
    input["selected_attempt"] = json!(selected);
    input["outer_byte_identical"] =
        json!(base.iter().zip(&final_ps).all(|(a, b)| a.outer == b.outer));
    input["status"] = json!(if input["accepted"] == true {
        "NATIVE_CANDIDATE"
    } else {
        "REJECTED_RESEARCH_CANDIDATE"
    });
    println!("{}", input);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn trace_planes_recover_exact_inward_mid_direction() {
        let m = Vector3::new(2., 1., 1.);
        let p1 = Vector3::new(1., 0., 0.);
        let p2 = Vector3::new(3., 0., 0.);
        let d = Vector3::new(-0.2, -0.1, -1.).normalize();
        let n1 = (p1 - m).cross(&d).normalize();
        let n2 = (p2 - m).cross(&d).normalize();
        let a = required_plane(p1 - m, n1);
        let b = required_plane(p2 - m, n2);
        let recovered = a.cross(&b).normalize();
        assert!(recovered.cross(&d).norm() < 1e-12);
        assert!(a.dot(&d).abs() < 1e-12);
        assert!(b.dot(&d).abs() < 1e-12);
    }
    #[test]
    fn all_four_mid_planes_are_exactly_concurrent() {
        let d = Vector3::new(-1., -0.2, 0.1).normalize();
        let mut cs = vec![Corner {
            p: Vector3::zeros(),
            owners: vec![],
            edges: vec![0, 1, 2, 3],
            mid: true,
            mean: d,
        }];
        for p in [
            Vector3::new(1., 1., 0.),
            Vector3::new(-1., 1., 0.),
            Vector3::new(1., -1., 0.),
            Vector3::new(-1., -1., 0.),
        ] {
            cs.push(Corner {
                p,
                owners: vec![],
                edges: vec![],
                mid: false,
                mean: d,
            });
        }
        let mut es: Vec<_> = (1..5)
            .map(|i| Edge {
                ends: [0, i],
                owners: vec![],
                n: Vector3::zeros(),
                ring: false,
            })
            .collect();
        apply(0, d, &cs, &mut es);
        for e in es {
            assert!(e.n.dot(&d).abs() < 1e-12);
            assert!(e.n.dot(&cs[e.ends[1]].p).abs() < 1e-12);
        }
    }
}

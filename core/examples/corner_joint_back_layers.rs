//! Frozen-outer back-alignment research; inches and degrees, no production routing.
use nalgebra::Vector3;
use vstone_core::{corner_joints as cj, model::Piece};
fn v(x: [f64; 3]) -> Vector3<f64> {
    x.into()
}
fn main() {
    let args: Vec<_> = std::env::args().collect();
    let mut d: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&args[1]).unwrap()).unwrap();
    let base: Vec<Piece> = serde_json::from_value(d["assembly"]["Ok"]["pieces"].clone()).unwrap();
    let rims = serde_json::from_value(d["assembly"]["Ok"]["rim_heights"].clone()).unwrap();
    let mut joints: Vec<Vec<(usize, usize)>> = vec![];
    for (i, p) in base.iter().enumerate() {
        for (k, e) in p.edges.iter().enumerate() {
            if e.kind != "joint" || (p.outer[e.from][1] - p.outer[e.to][1]).abs() > 1e-8 {
                continue;
            }
            if let Some(j) = joints.iter_mut().find(|j| {
                let (q, l) = j[0];
                let f = &base[q].edges[l];
                (v(base[q].outer[f.from]) - v(p.outer[e.to])).norm() < 1e-7
                    && (v(base[q].outer[f.to]) - v(p.outer[e.from])).norm() < 1e-7
            }) {
                j.push((i, k))
            } else {
                joints.push(vec![(i, k)])
            }
        }
    }
    joints.sort_by(|a, b| {
        let (i, k) = a[0];
        let (j, l) = b[0];
        base[i].outer[base[i].edges[k].from][1].total_cmp(&base[j].outer[base[j].edges[l].from][1])
    });
    let mut attempts = vec![];
    let mut chosen = base.clone();
    for (mode, weight) in [
        ("bottom-up", 1.),
        ("middle-out", 1.),
        ("least-squares", 0.5),
        ("least-squares", 2.),
        ("least-squares", 4.),
    ] {
        let mut ps = base.clone();
        let mut order: Vec<_> = (0..joints.len()).collect();
        if mode == "middle-out" {
            let m = order.len() / 2;
            order.sort_by_key(|&i| i.abs_diff(m));
        }
        let mut rows = vec![];
        for idx in order {
            let owners = &joints[idx];
            if owners.len() != 2 {
                continue;
            }
            let (i, k) = owners[0];
            let (j, l) = owners[1];
            let e = &base[i].edges[k];
            let f = &base[j].edges[l];
            let axis = (v(base[i].outer[e.to]) - v(base[i].outer[e.from])).normalize();
            let n = v(e.side_normal).normalize();
            let w = axis.cross(&n).normalize();
            let candidate = |angle: f64| -> Option<(f64, f64, Vec<Piece>)> {
                let normal: [f64; 3] = (n * angle.cos() + w * angle.sin()).into();
                let mut out = vec![];
                for &(a, b) in owners {
                    let mut ns: Vec<_> = ps[a].edges.iter().map(|e| e.side_normal).collect();
                    ns[b] = normal;
                    let s = cj::rebuild(&base[a], &ns, 0.375).ok()?;
                    if s.bevel_deg.iter().any(|&b| b >= 30.) {
                        return None;
                    }
                    let mut p = ps[a].clone();
                    p.inner = s.inner;
                    for (z, e) in p.edges.iter_mut().enumerate() {
                        e.side_normal = ns[z];
                        e.bevel_deg = s.bevel_deg[z];
                    }
                    out.push(p);
                }
                let a = (v(out[0].inner[e.from]) - v(out[1].inner[f.to])).norm();
                let b = (v(out[0].inner[e.to]) - v(out[1].inner[f.from])).norm();
                Some((weight * a * a + b * b, a.max(b), out))
            };
            let mut best = candidate(0.).unwrap();
            let mut angle = 0.;
            let mut step = 10_f64.to_radians();
            for _ in 0..25 {
                let mut improved = false;
                for sign in [-1., 1.] {
                    let x = angle + step * sign;
                    if let Some(c) = candidate(x) {
                        if c.0 < best.0 {
                            best = c;
                            angle = x;
                            improved = true
                        }
                    }
                }
                if !improved {
                    step *= 0.5;
                }
            }
            let bevel = best
                .2
                .iter()
                .flat_map(|p| &p.edges)
                .filter(|e| e.kind == "joint")
                .map(|e| e.bevel_deg)
                .fold(0_f64, f64::max);
            rows.push(serde_json::json!({"height":base[i].outer[e.from][1],"joint":idx,"angle_deg":angle.to_degrees(),"max_bevel_deg":bevel,"spread_in":best.1}));
            for (a, p) in owners.iter().map(|x| x.0).zip(best.2) {
                ps[a] = p;
            }
        }
        let a = cj::audit_layers(&ps, rims);
        let void = cj::sample_corner_voids(&ps, rims, 0.375);
        let spread = rows
            .iter()
            .map(|r| r["spread_in"].as_f64().unwrap())
            .fold(0_f64, f64::max);
        let accepted = spread <= 0.005
            && a.intersections.is_empty()
            && a.closure_failures == 0
            && a.side_line_failures == 0
            && a.invalid_convex_solids.is_empty()
            && void["passed"] == true;
        attempts.push(serde_json::json!({"mode":mode,"weight":weight,"rows":rows,"spread_max_in":spread,"accepted":accepted,"audit":a,"void_audit":void}));
        chosen = ps;
        if accepted {
            break;
        }
    }
    d["assembly"]["Ok"]["pieces"] = serde_json::to_value(&chosen).unwrap();
    d["back_alignment_attempts"] = serde_json::to_value(&attempts).unwrap();
    d["accepted"] = attempts.last().unwrap()["accepted"].clone();
    d["outer_byte_identical"] =
        serde_json::json!(base.iter().zip(&chosen).all(|(a, b)| a.outer == b.outer));
    d["status"] = serde_json::json!(if d["accepted"] == true {
        "NATIVE_CANDIDATE"
    } else {
        "REJECTED_RESEARCH_CANDIDATE"
    });
    println!("{}", serde_json::to_string(&d).unwrap());
}

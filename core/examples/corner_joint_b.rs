//! Owner option B: bounded fixed-outer shared-plane coordinate search.
use nalgebra::Vector3;
use vstone_core::{corner_joints as cj, model::Piece};
fn v(x: [f64; 3]) -> Vector3<f64> {
    x.into()
}
fn main() {
    let args: Vec<_> = std::env::args().collect();
    let x: serde_json::Value = serde_json::from_slice(&std::fs::read(&args[1]).unwrap()).unwrap();
    let a = &x["assembly"]["Ok"];
    let base: Vec<Piece> = serde_json::from_value(a["pieces"].clone()).unwrap();
    let rims = serde_json::from_value(a["rim_heights"].clone()).unwrap();
    let cap: f64 = args
        .get(2)
        .map(|s| s.parse().expect("max_joint_bevel_deg in degrees"))
        .unwrap_or(30.);
    assert!(cap.is_finite() && cap > 0. && cap <= 30.);
    let t = std::time::Instant::now();
    let mut pieces = base.clone();
    let mut joints: Vec<Vec<(usize, usize)>> = vec![];
    for (i, p) in base.iter().enumerate() {
        for (k, e) in p.edges.iter().enumerate() {
            if e.kind != "joint" {
                continue;
            }
            if let Some(j) = joints.iter_mut().find(|j| {
                let (q, l) = j[0];
                let f = &base[q].edges[l];
                (v(base[q].outer[f.from]) - v(p.outer[e.to])).norm() < 1e-7
                    && (v(base[q].outer[f.to]) - v(p.outer[e.from])).norm() < 1e-7
            }) {
                j.push((i, k));
            } else {
                joints.push(vec![(i, k)]);
            }
        }
    }
    let centers: Vec<_> = base
        .iter()
        .map(|p| p.outer.iter().fold(Vector3::zeros(), |s, &o| s + v(o)) / p.outer.len() as f64)
        .collect();
    let near: Vec<Vec<usize>> = centers
        .iter()
        .map(|c| {
            centers
                .iter()
                .enumerate()
                .filter(|(_, d)| (*d - c).norm() < 9.)
                .map(|(j, _)| j)
                .collect()
        })
        .collect();
    let mut normals: Vec<Vec<_>> = base
        .iter()
        .map(|p| p.edges.iter().map(|e| e.side_normal).collect())
        .collect();
    let mut angles = vec![0_f64; joints.len()];
    let cost = |ps: &[Piece], ids: &[usize]| {
        let mut s = 0.;
        for &i in ids {
            for &j in &near[i] {
                if i == j || (ids.contains(&j) && j < i) {
                    continue;
                }
                let d = (cj::sat_depth(&ps[i], &ps[j]) - 0.00099).max(0.);
                s += d * d;
            }
        }
        s
    };
    let mut step = 2_f64.to_radians();
    let mut completed = 0;
    for sweep in 0..65 {
        let mut moved = 0;
        for (j, owners) in joints.iter().enumerate() {
            let ids: Vec<_> = owners.iter().map(|x| x.0).collect();
            let initial = cost(&pieces, &ids) + 1e-9 * angles[j] * angles[j];
            let mut best = initial;
            let mut chosen = None;
            let (i, k) = owners[0];
            let e = &base[i].edges[k];
            let axis = (v(base[i].outer[e.to]) - v(base[i].outer[e.from])).normalize();
            let n = v(e.side_normal);
            let w = axis.cross(&n).normalize();
            for sign in [-1., 1.] {
                let angle = angles[j] + sign * step;
                let normal: [f64; 3] = (n * angle.cos() + w * angle.sin()).into();
                let mut candidate = vec![];
                let mut valid = true;
                for &(i, k) in owners {
                    let mut ns = normals[i].clone();
                    ns[k] = normal;
                    match cj::rebuild(&base[i], &ns, 0.375) {
                        Ok(s) => {
                            if s.bevel_deg.iter().any(|&b| b > cap + 1e-9) {
                                valid = false;
                                break;
                            }
                            let mut p = pieces[i].clone();
                            p.inner = s.inner;
                            for (k, e) in p.edges.iter_mut().enumerate() {
                                e.side_normal = ns[k];
                                e.bevel_deg = s.bevel_deg[k];
                            }
                            candidate.push((i, p));
                        }
                        Err(_) => {
                            valid = false;
                            break;
                        }
                    }
                }
                if !valid {
                    continue;
                }
                let old: Vec<_> = ids.iter().map(|&i| (i, pieces[i].clone())).collect();
                for (i, p) in &candidate {
                    pieces[*i] = p.clone();
                }
                let value = cost(&pieces, &ids) + 1e-9 * angle * angle;
                for (i, p) in old {
                    pieces[i] = p;
                }
                if value < best {
                    best = value;
                    chosen = Some((angle, normal, candidate));
                }
            }
            if let Some((angle, n, ps)) = chosen {
                angles[j] = angle;
                for (i, p) in ps {
                    pieces[i] = p;
                }
                for &(i, k) in owners {
                    normals[i][k] = n;
                }
                moved += 1;
            }
        }
        completed = sweep + 1;
        eprintln!(
            "sweep {sweep} moved {moved} step {} elapsed {}",
            step.to_degrees(),
            t.elapsed().as_secs_f64()
        );
        if moved == 0 {
            step *= 0.5;
            if step.to_degrees() < 0.001 {
                break;
            }
        }
    }
    let solve_seconds = t.elapsed().as_secs_f64();
    let audit = cj::audit(&pieces, rims);
    let mut voids = vec![];
    for owners in &joints {
        if owners.len() != 2 {
            continue;
        }
        let (i, k) = owners[0];
        let (j, l) = owners[1];
        let e = &pieces[i].edges[k];
        let f = &pieces[j].edges[l];
        voids.push(
            (v(pieces[i].inner[e.from]) - v(pieces[j].inner[f.to]))
                .norm()
                .max((v(pieces[i].inner[e.to]) - v(pieces[j].inner[f.from])).norm()),
        );
    }
    voids.sort_by(f64::total_cmp);
    let mut bevels: Vec<_> = pieces
        .iter()
        .flat_map(|p| p.edges.iter())
        .filter(|e| e.kind == "joint")
        .map(|e| e.bevel_deg)
        .collect();
    bevels.sort_by(f64::total_cmp);
    let metrics = serde_json::json!({"overlap_count":audit.intersections.len(),"worst_overlap_in":audit.max_sat_penetration,"void_median_in":voids[voids.len()/2],"void_max_in":voids.last(),"bevel_max_deg":bevels.last(),"bevel_p95_deg":bevels[(0.95*bevels.len() as f64).ceil() as usize-1],"moved_joint_count":angles.iter().filter(|a|a.abs()>1e-9).count(),"max_movement_deg":angles.iter().map(|a|a.to_degrees().abs()).fold(0_f64,f64::max)});
    let compact = serde_json::json!({"status":"UNVERIFIED_BOUNDED_CANDIDATE","outer_byte_identical":base.iter().zip(&pieces).all(|(a,b)|a.outer==b.outer),"metrics":metrics,"pieces":pieces.iter().map(|p|serde_json::json!({"id":p.id,"outer":p.outer,"inner":p.inner})).collect::<Vec<_>>()});
    std::fs::write(
        "runs/render_tmp/cyl_joints_b.json",
        serde_json::to_vec(&compact).unwrap(),
    )
    .unwrap();
    let accepted = audit.intersections.is_empty()
        && audit.invalid_convex_solids.is_empty()
        && audit.bevel_range[1] <= cap + 1e-9;
    println!(
        "{}",
        serde_json::json!({"status":if accepted{"OPTION_B_CANDIDATE"}else{"REJECTED_BOUNDED_SEARCH"},"accepted":accepted,"max_joint_bevel_deg":cap,"outer_byte_identical":base.iter().zip(&pieces).all(|(a,b)|a.outer==b.outer),"solve_seconds":solve_seconds,"seconds":t.elapsed().as_secs_f64(),"metrics":metrics,"sweeps":completed,"joint_rotations_deg":angles.iter().map(|a|a.to_degrees()).collect::<Vec<_>>(),"audit":audit,"pieces":pieces})
    );
}

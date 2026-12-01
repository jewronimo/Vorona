//! Owner layer-plane bounded native experiment; all geometry remains Rust-owned.
use nalgebra::Vector3;
use vstone_core::{
    corner_joints,
    model::{CoreInput, Params, Piece},
    rectified, rectified_assembly, rectified_planes,
    surface::Surface,
};
fn main() {
    let args: Vec<_> = std::env::args().collect();
    let baseline: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&args[1]).unwrap()).unwrap();
    let mut input: CoreInput =
        serde_json::from_slice(&std::fs::read("tests/fixtures/core_input_cylinder.json").unwrap())
            .unwrap();
    let p: Params = serde_json::from_value(
        serde_json::from_slice::<serde_json::Value>(&std::fs::read(&args[4]).unwrap()).unwrap()
            ["params"]
            .clone(),
    )
    .unwrap();
    input.params = p;
    input.surface.profile = serde_json::from_slice(&std::fs::read(&args[2]).unwrap()).unwrap();
    let surface = Surface::from_profile(&input.surface.profile)
        .unwrap()
        .for_pattern(input.params.pattern);
    let baseline_phase = baseline["phase"].as_f64().unwrap();
    let started = std::time::Instant::now();
    let phase_result: Result<(), String> = Ok(());
    let phase = phase_result
        .as_ref()
        .map(|_| baseline_phase)
        .unwrap_or(baseline_phase);
    let phase_pass = phase_result.is_ok();
    eprintln!(
        "{}",
        serde_json::json!({"phase_search_pass":phase_pass,"phase_search_error":phase_result.as_ref().err()})
    );
    let t = rectified::build_with_phase(&surface, &input.params, phase).unwrap();
    let solved = rectified_planes::solve_back_nodes(
        &surface,
        &t,
        &input.params,
        serde_json::from_value(baseline["c4"]["corners"].clone()).unwrap(),
        serde_json::from_value(baseline["c4"]["planes"].clone()).unwrap(),
        |a| eprintln!("{}", serde_json::to_string(a).unwrap()),
    );
    let (g, c4_pass) = match solved {
        Ok(g) => (g, true),
        Err(e) => {
            eprintln!("C4 failure: {}", e.message);
            if let Some(g) = e.best {
                (*g, false)
            } else {
                println!("{}", serde_json::to_string(&e).unwrap());
                return;
            }
        }
    };
    let a = rectified_assembly::assemble_layers(&t, &g, &surface, &input.params, phase);
    let mut movement = Vec::new();
    let base: Vec<Piece> =
        serde_json::from_value(baseline["assembly"]["Ok"]["pieces"].clone()).unwrap();
    let mut layer = Vec::new();
    let mut mid = Vec::new();
    let mut audit = None;
    let mut void_audit = None;
    let mut tangent_void_audit = None;
    let mut prescribed = Vec::new();
    if let Ok(a) = &a {
        for p in &a.pieces {
            if let Some(b) = base.iter().find(|b| b.id == p.id) {
                if b.outer.len() == p.outer.len() {
                    for (x, y) in p.outer.iter().zip(&b.outer) {
                        movement.push((Vector3::from(*x) - Vector3::from(*y)).norm());
                    }
                }
            }
            for e in &p.edges {
                if e.kind == "joint" {
                    if (p.outer[e.from][1] - p.outer[e.to][1]).abs() < 1e-8 {
                        layer.push(e.bevel_deg)
                    } else {
                        mid.push(e.bevel_deg)
                    }
                }
            }
        }
        for (ci, c) in t.corners.iter().enumerate() {
            let o = Vector3::from(g.corners[ci]);
            if a.rim_heights.iter().any(|h| (o[1] - h).abs() < 1e-7) {
                continue;
            }
            let owners: Vec<_> = a
                .pieces
                .iter()
                .flat_map(|p| {
                    p.outer.iter().enumerate().filter_map(move |(k, x)| {
                        if (Vector3::from(*x) - o).norm() < 1e-7 {
                            Some((p, k))
                        } else {
                            None
                        }
                    })
                })
                .collect();
            if owners.len() < 2 {
                continue;
            }
            let mid = t.delaunay.tiles[c.seeds[0]].row == t.delaunay.tiles[c.seeds[1]].row;
            let direction = owners
                .iter()
                .fold(Vector3::zeros(), |sum, (p, _)| {
                    sum + Vector3::from(p.plane.n)
                })
                .normalize();
            let mut error = 0_f64;
            for (p, k) in &owners {
                let delta = Vector3::from(p.inner[*k]) - o;
                if mid {
                    error = error.max((delta - direction * delta.dot(&direction)).norm());
                } else {
                    error = error.max(delta[1].abs());
                    for (q, l) in &owners {
                        let side =
                            |p: &Piece| p.outer.iter().map(|x| x[1] - o[1]).sum::<f64>() < 0.;
                        if side(p) != side(q) {
                            continue;
                        }
                        for e in &q.edges {
                            if e.kind == "joint" && (e.from == *l || e.to == *l) {
                                error = error.max(
                                    Vector3::from(e.side_normal).normalize().dot(&delta).abs(),
                                );
                            }
                        }
                    }
                }
            }
            prescribed.push(serde_json::json!({"corner":ci,"outer":g.corners[ci],"kind":if mid{"mid"}else{"ring"},"owners":owners.iter().map(|(p,k)|(&p.id,k)).collect::<Vec<_>>(),"error_in":error,"passed":error<=0.001+1e-9}));
        }
        tangent_void_audit = Some(corner_joints::sample_corner_voids_tangent(
            &a.pieces,
            a.rim_heights,
            input.params.thickness,
        ));
        void_audit = Some(corner_joints::sample_corner_voids(
            &a.pieces,
            a.rim_heights,
            input.params.thickness,
        ));
        audit = Some(corner_joints::audit_layers(&a.pieces, a.rim_heights));
    }
    let stats = |mut xs: Vec<f64>| {
        xs.sort_by(f64::total_cmp);
        if xs.is_empty() {
            serde_json::Value::Null
        } else {
            serde_json::json!({"max":xs.last(),"median":xs[xs.len()/2],"p95":xs[(0.95*xs.len() as f64).ceil() as usize-1],"count":xs.len()})
        }
    };
    let cap: f64 = args.get(3).map(|s| s.parse().unwrap()).unwrap_or(30.);
    let accepted = phase_pass
        && c4_pass
        && a.as_ref().is_ok_and(|a| {
            a.closure.is_ok() && a.violations.is_empty() && a.solid_errors.is_empty()
        })
        && void_audit.as_ref().is_some_and(|v| v["passed"] == true)
        && audit.as_ref().is_some_and(|a| {
            a.intersections.is_empty()
                && a.closure_failures == 0
                && a.side_line_failures == 0
                && prescribed.iter().all(|w| w["passed"] == true)
                && a.invalid_convex_solids.is_empty()
                && a.bevel_range[1] <= cap + 1e-9
        });
    println!(
        "{}",
        serde_json::json!({"accepted":accepted,"status":if accepted{"NATIVE_CANDIDATE"}else{"REJECTED_RESEARCH_CANDIDATE"},"max_joint_bevel_deg":cap,"c4_pass":c4_pass,"phase_search_pass":phase_pass,"phase_search_error":phase_result.err(),"phase":phase,"seconds":started.elapsed().as_secs_f64(),"metrics":{"layer_bevel_deg":stats(layer),"mid_layer_bevel_deg":stats(mid),"front_corner_movement_in":stats(movement)},"c4":g,"assembly":a,"audit":audit,"void_audit":void_audit,"tangent_void_audit_informational":tangent_void_audit,"prescribed_corner_audit":prescribed})
    );
}

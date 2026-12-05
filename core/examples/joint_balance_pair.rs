//! Research-only paired joints on existing C4, never production routing.
#[path = "joint_balance_support/mod.rs"]
mod support;
use nalgebra::Vector3;
use vstone_core::{
    corner_joints, joint_balance_pair::PairPlan, model::CoreInput, planes::SurfaceQueries,
    rectified, rectified_assembly, rectified_planes, surface::Surface,
};
fn main() {
    let args: Vec<_> = std::env::args().collect();
    let input: CoreInput = serde_json::from_slice(&std::fs::read(&args[1]).unwrap()).unwrap();
    let base: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&args[2]).unwrap()).unwrap();
    let phase = base["assembly"]["Ok"]["pattern_phase"].as_f64().unwrap();
    let s = Surface::from_profile(&input.surface.profile)
        .unwrap()
        .for_pattern(input.params.pattern);
    let t = rectified::build_with_phase(&s, &input.params, phase).unwrap();
    let g = rectified_planes::solve_layers(&s, &t, &input.params, |a| {
        eprintln!("baseline {}", serde_json::to_string(a).unwrap())
    })
    .unwrap();
    let eligible: Vec<_> = g.corners.iter().map(|p| s.inside_rims(*p)).collect();
    let plan = match PairPlan::new(&g.polygons, g.corners.clone(), g.planes.clone(), &eligible) {
        Ok(p) => p,
        Err(e) => {
            println!(
                "{}",
                serde_json::json!({"error":e,"stage":"assignment","candidate_gate":"REJECTED"})
            );
            return;
        }
    };
    let mut counts = vec![0; plan.edges.len()];
    for (_, es) in &plan.joints {
        for &i in &es[..2] {
            counts[i] += 1
        }
    }
    let max_continuations = counts.into_iter().max().unwrap_or(0);
    assert!(max_continuations <= 1);
    let result = rectified_planes::solve_pair_balance(&s, &t, &input.params, plan.clone(), |a| {
        eprintln!("pair {}", serde_json::to_string(a).unwrap())
    });
    let best = match &result {
        Ok(g) => Some(g),
        Err(e) => e.best.as_deref(),
    };
    let mut value = serde_json::json!({"c4_pass":result.is_ok(),"result":result,"max_edge_continuations":max_continuations,"plan":plan,"candidate_gate":"HOLD"});
    if let Some(g) = best {
        let movement = g
            .corners
            .iter()
            .zip(&plan.reference)
            .map(|(a, b)| (Vector3::from(*a) - Vector3::from(*b)).norm())
            .collect();
        value["front_movement_in"] = support::stats(movement);
        let a = rectified_assembly::assemble_pair_balance(&t, g, &s, &input.params, &plan);
        if let Ok(a) = &a {
            value["metrics"] = support::metrics(&a.pieces);
            value["audit"] =
                serde_json::to_value(corner_joints::audit(&a.pieces, a.rim_heights)).unwrap();
            value["corner_gaps"] =
                support::corner_gaps(&a.pieces, a.rim_heights, input.params.thickness);
        }
        value["assembly"] = serde_json::to_value(a).unwrap();
    }
    if result.is_err()
        || value["audit"]["max_sat_penetration"]
            .as_f64()
            .is_some_and(|v| v > 0.001)
        || value["corner_gaps"]["max_void_width_in_lower_bound"]
            .as_f64()
            .is_some_and(|v| v > 0.015)
        || value["assembly"]["Ok"]["solid_errors"]
            .as_array()
            .is_some_and(|a| !a.is_empty())
        || value["assembly"]["Ok"]["violations"]
            .as_array()
            .is_some_and(|a| !a.is_empty())
    {
        value["candidate_gate"] = serde_json::json!("REJECTED");
    }
    println!("{value}");
}

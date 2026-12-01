//! Independent final option B vertex/solid checks, in inches.
use nalgebra::Vector3;
use vstone_core::{corner_joints, model::Piece};
fn v(x: [f64; 3]) -> Vector3<f64> {
    x.into()
}
fn main() {
    let mut x: serde_json::Value =
        serde_json::from_slice(&std::fs::read("runs/render_tmp/cyl_joints_b_full.json").unwrap())
            .unwrap();
    let ps: Vec<Piece> = serde_json::from_value(x["pieces"].clone()).unwrap();
    let mut min = f64::INFINITY;
    let mut thick = 0_f64;
    let mut partials = 0;
    for p in &ps {
        if p.partial {
            partials += 1;
        }
        let ns: Vec<_> = p.edges.iter().map(|e| e.side_normal).collect();
        assert!(corner_joints::rebuild(p, &ns, 0.375).is_ok());
        for e in &p.edges {
            let axis = (v(p.outer[e.to]) - v(p.outer[e.from])).normalize();
            min = min.min((v(p.inner[e.to]) - v(p.inner[e.from])).dot(&axis));
        }
        for (&o, &i) in p.outer.iter().zip(&p.inner) {
            thick = thick.max((v(p.plane.n).dot(&(v(o) - v(i))) - 0.375).abs());
        }
    }
    let gates = serde_json::json!({"min_projected_inner_edge_in":min,"inner_edge_gate_passed":min>=0.001,"max_normal_thickness_error_in":thick,"clipped_partial_pieces":partials,"all_rebuilds_valid":true,"back_void_gate_passed":x["metrics"]["void_max_in"].as_f64().unwrap()<=0.5});
    println!("{gates}");
    x["independent_gates"] = gates;
    std::fs::write(
        "runs/render_tmp/cyl_joints_b_full.json",
        serde_json::to_vec(&x).unwrap(),
    )
    .unwrap();
}

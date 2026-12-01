//! Offline A08 candidate solve; immutable baseline input remains preserved.
use vstone_core::{corner_joints, model::Piece};
fn main() {
    let args: Vec<_> = std::env::args().collect();
    let x: serde_json::Value = serde_json::from_slice(&std::fs::read(&args[1]).unwrap()).unwrap();
    let a = x
        .pointer("/assembly/Ok")
        .or_else(|| x.get("assembly"))
        .unwrap_or(&x);
    let mut pieces: Vec<Piece> = serde_json::from_value(a["pieces"].clone()).unwrap();
    let rims = serde_json::from_value(a["rim_heights"].clone()).unwrap();
    let before: Vec<_> = pieces
        .iter()
        .map(|p| serde_json::to_vec(&p.outer).unwrap())
        .collect();
    let cap = args.get(2).map(|s| s.parse().unwrap()).unwrap_or(60.);
    let start = std::time::Instant::now();
    let report = corner_joints::solve_with_cap(&mut pieces, 0.375, rims, cap);
    let seconds = start.elapsed().as_secs_f64();
    let outer_identical = before
        .iter()
        .zip(&pieces)
        .all(|(b, p)| *b == serde_json::to_vec(&p.outer).unwrap());
    println!(
        "{}",
        serde_json::json!({"seconds":seconds,"max_joint_bevel_deg":cap,"report":report,"audit":corner_joints::audit(&pieces,rims),"outer_byte_identical":outer_identical,"pieces":pieces})
    );
}

//! Audit saved native main outputs before changing geometry.
use vstone_core::{corner_joints, model::Piece};
fn main() {
    let args: Vec<_> = std::env::args().collect();
    let x: serde_json::Value = serde_json::from_slice(&std::fs::read(&args[1]).unwrap()).unwrap();
    let a = x
        .pointer("/assembly/Ok")
        .or_else(|| x.get("assembly"))
        .unwrap_or(&x);
    let pieces: Vec<Piece> = serde_json::from_value(a["pieces"].clone()).unwrap();
    let rims: [f64; 2] = a
        .get("rim_heights")
        .and_then(|q| serde_json::from_value(q.clone()).ok())
        .unwrap_or([0., 60.]);
    println!(
        "{}",
        serde_json::to_string(&corner_joints::audit(&pieces, rims)).unwrap()
    );
}

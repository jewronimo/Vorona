//! Research-only balanced joint audit; does not alter production routing.
#[path = "joint_balance_support/mod.rs"]
mod support;
use nalgebra::Vector3;
use serde_json::json;
use vstone_core::{corner_joints, model::Piece};
fn main() {
    let args: Vec<_> = std::env::args().collect();
    let x: serde_json::Value = serde_json::from_slice(&std::fs::read(&args[1]).unwrap()).unwrap();
    let a = x
        .pointer("/assembly/Ok")
        .or_else(|| x.get("assembly"))
        .unwrap_or(&x);
    let mut ps: Vec<Piece> = serde_json::from_value(a["pieces"].clone()).unwrap();
    let rims = serde_json::from_value(a["rim_heights"].clone()).unwrap_or([0., 60.]);
    let th = x
        .pointer("/params/thickness")
        .and_then(|v| v.as_f64())
        .unwrap_or(0.375);
    let baseline = support::metrics(&ps);
    let mut errors = vec![];
    if args.get(2).is_some_and(|s| s == "bisector") {
        let old = ps.clone();
        for p in &mut ps {
            let ns: Vec<_> = p
                .edges
                .iter()
                .map(|e| {
                    let Some(q) = old.iter().find(|q| Some(&q.id) == e.neighbor.as_ref()) else {
                        return e.side_normal;
                    };
                    let a = Vector3::from(p.plane.n);
                    let b = Vector3::from(q.plane.n);
                    let axis =
                        (Vector3::from(p.outer[e.to]) - Vector3::from(p.outer[e.from])).normalize();
                    let n = if (a - b).norm() > 1e-8 {
                        (a - b).normalize()
                    } else {
                        axis.cross(&(a + b)).normalize()
                    };
                    <[f64; 3]>::from(n)
                })
                .collect();
            match corner_joints::rebuild(p, &ns, th) {
                Ok(s) => {
                    p.inner = s.inner;
                    for (i, e) in p.edges.iter_mut().enumerate() {
                        e.side_normal = s.sides[i].plane.n;
                        e.bevel_deg = s.bevel_deg[i]
                    }
                }
                Err(e) => errors.push(format!("{}: {e:?}", p.id)),
            }
        }
    }
    let mode = args.get(2).map(String::as_str).unwrap_or("baseline");
    let detailed = mode != "baseline";
    let audit = if detailed {
        Some(corner_joints::audit(&ps, rims))
    } else {
        None
    };
    let gaps = if detailed {
        support::corner_gaps(&ps, rims, th)
    } else {
        serde_json::Value::Null
    };
    let rejected = !errors.is_empty()
        || audit
            .as_ref()
            .is_some_and(|a| a.max_sat_penetration > 0.001 || !a.invalid_convex_solids.is_empty())
        || gaps["max_void_width_in_lower_bound"]
            .as_f64()
            .is_some_and(|v| v > 0.015);
    println!(
        "{}",
        json!({"source":args[1],"mode":mode,"baseline":baseline,"metrics":support::metrics(&ps),"rebuild_errors":errors,"audit":audit,"corner_gaps":gaps,"candidate_gate":if rejected{"REJECTED"}else{"HOLD: finite gap sampling is not a continuous certificate"}, "pieces":if detailed{serde_json::to_value(&ps).unwrap()}else{serde_json::Value::Null},"rim_heights":rims})
    );
}

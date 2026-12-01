//! Owner back-node construction: least-squares offset-plane intersections, no optimizer.
use nalgebra::{Matrix3, Vector3};
use serde_json::{json, Value};
use vstone_core::{corner_joints as cj, model::Piece};
fn v(x: [f64; 3]) -> Vector3<f64> {
    x.into()
}
type OwnedCorner = (Vector3<f64>, Vec<(usize, usize)>);
fn main() {
    let args: Vec<_> = std::env::args().collect();
    let mut input: Value = serde_json::from_slice(&std::fs::read(&args[1]).unwrap()).unwrap();
    let base: Vec<Piece> =
        serde_json::from_value(input["assembly"]["Ok"]["pieces"].clone()).unwrap();
    let rims: [f64; 2] =
        serde_json::from_value(input["assembly"]["Ok"]["rim_heights"].clone()).unwrap();
    let thickness = base[0].plane.d - v(base[0].plane.n).dot(&v(base[0].inner[0]));
    let mut corners: Vec<OwnedCorner> = vec![];
    for (i, p) in base.iter().enumerate() {
        for (k, &x) in p.outer.iter().enumerate() {
            let x = v(x);
            if let Some(c) = corners.iter_mut().find(|c| (c.0 - x).norm() < 1e-7) {
                c.1.push((i, k));
            } else {
                corners.push((x, vec![(i, k)]));
            }
        }
    }
    let mut qs = vec![];
    let mut witnesses = vec![];
    for (o, owners) in &corners {
        if owners.len() < 2 || rims.iter().any(|h| (o.y - h).abs() < 1e-7) {
            qs.push(None);
            continue;
        }
        let mut a = Matrix3::zeros();
        let mut b = Vector3::zeros();
        for &(i, _) in owners {
            let n = v(base[i].plane.n);
            a += n * n.transpose();
            b += n * (base[i].plane.d - thickness - n.dot(o));
        }
        let d = a.svd(true, true).solve(&b, 1e-12).expect("offset plane LS");
        let q = o + d;
        let residual = owners
            .iter()
            .map(|&(i, _)| (v(base[i].plane.n).dot(&q) - base[i].plane.d + thickness).abs())
            .fold(0_f64, f64::max);
        witnesses.push(json!({"outer":<[f64;3]>::from(*o),"Q":<[f64;3]>::from(q),"offset_plane_max_residual_in":residual,"owners":owners.iter().map(|&(i,k)|(&base[i].id,k)).collect::<Vec<_>>() }));
        qs.push(Some(q));
    }
    let mut normals: Vec<Vec<[f64; 3]>> = base
        .iter()
        .map(|p| p.edges.iter().map(|e| e.side_normal).collect())
        .collect();
    let mut edges = vec![];
    for (i, p) in base.iter().enumerate() {
        for (k, e) in p.edges.iter().enumerate() {
            if e.kind != "joint" {
                continue;
            }
            let a = v(p.outer[e.from]);
            let b = v(p.outer[e.to]);
            let ai = corners
                .iter()
                .position(|c| (c.0 - a).norm() < 1e-7)
                .unwrap();
            let bi = corners
                .iter()
                .position(|c| (c.0 - b).norm() < 1e-7)
                .unwrap();
            let axis = (b - a).normalize();
            let mut gram = Matrix3::zeros();
            let mut count = 0;
            for q in [qs[ai], qs[bi]].into_iter().flatten() {
                let d = q - a - axis * (q - a).dot(&axis);
                gram += d * d.transpose();
                count += 1;
            }
            if count == 0 {
                continue;
            } // Physical rim-only edge retains its prescribed cut.
              // Axis excluded by adding a larger axial eigenvalue; smallest transverse eigenvector fits endpoints.
            gram += axis * axis.transpose() * (gram.trace() + 1.);
            let eig = gram.symmetric_eigen();
            let ix = (0..3)
                .min_by(|&a, &b| eig.eigenvalues[a].total_cmp(&eig.eigenvalues[b]))
                .unwrap();
            let n = eig.eigenvectors.column(ix).into_owned();
            normals[i][k] = n.into();
            edges.push(json!({"piece":p.id,"edge":k,"ring_tilt_deg":if axis.y.abs()<1e-8{Some(n.y.abs().clamp(0.,1.).acos().to_degrees())}else{None}}));
        }
    }
    let mut ps = vec![];
    let mut errors = vec![];
    for (i, p) in base.iter().enumerate() {
        match cj::rebuild(p, &normals[i], thickness) {
            Ok(s) => {
                let mut q = p.clone();
                q.inner = s.inner;
                for (k, e) in q.edges.iter_mut().enumerate() {
                    e.side_normal = normals[i][k];
                    e.bevel_deg = s.bevel_deg[k];
                }
                ps.push(q);
            }
            Err(e) => errors.push(format!("{} {e:?}", p.id)),
        }
    }
    let audit = cj::audit(&ps, rims);
    let void = cj::sample_corner_voids(&ps, rims, thickness);
    let accepted = errors.is_empty()
        && audit.max_corner_spread <= 0.005
        && audit.max_sat_penetration <= 0.001
        && audit.bevel_range[1] <= 30.
        && audit.invalid_convex_solids.is_empty()
        && void["passed"] == true;
    for key in [
        "audit",
        "void_audit",
        "prescribed_corner_audit",
        "tangent_void_audit_informational",
    ] {
        input.as_object_mut().unwrap().remove(key);
    }
    input["assembly"]["Ok"]["pieces"] = json!(ps);
    input["back_nodes"] = json!({"thickness_in":thickness,"offset_nodes":witnesses,"edge_metrics":edges,"audit":audit,"void_audit":void,"build_errors":errors,"outer_byte_identical":errors.is_empty()&&base.iter().zip(&ps).all(|(a,b)|a.outer==b.outer),"accepted":accepted});
    input["accepted"] = json!(accepted);
    input["status"] = json!(if accepted {
        "NATIVE_CANDIDATE"
    } else {
        "REJECTED_RESEARCH_CANDIDATE"
    });
    println!("{input}");
}

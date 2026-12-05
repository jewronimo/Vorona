//! Research-only pair-plane construction; inch-valued geometry, no production routing.
use crate::model::Plane;
use nalgebra::Vector3;
use serde::Serialize;
use std::collections::BTreeMap;
type V = [f64; 3];
fn v(a: V) -> Vector3<f64> {
    a.into()
}
fn edge(a: usize, b: usize) -> [usize; 2] {
    if a < b {
        [a, b]
    } else {
        [b, a]
    }
}
/// A single shared side plane per front edge and one continued opposite pair per joint.
#[derive(Clone, Debug, Serialize)]
pub struct PairPlan {
    pub polygons: Vec<Vec<usize>>,
    pub edges: Vec<[usize; 2]>,
    pub owners: Vec<[usize; 2]>,
    pub joints: Vec<(usize, [usize; 4])>,
    pub reference: Vec<V>,
    pub reference_planes: Vec<Plane>,
}
impl PairPlan {
    /// Build deterministic opposite-pair assignment; reject nonmanifold topology or
    /// conflicting assignments. Eligibility excludes physical rim corners.
    pub fn new(
        polygons: &[Vec<usize>],
        reference: Vec<V>,
        reference_planes: Vec<Plane>,
        eligible: &[bool],
    ) -> Result<Self, String> {
        let mut map: BTreeMap<[usize; 2], Vec<usize>> = BTreeMap::new();
        for (i, p) in polygons.iter().enumerate() {
            for k in 0..p.len() {
                map.entry(edge(p[k], p[(k + 1) % p.len()]))
                    .or_default()
                    .push(i);
            }
        }
        let mut edges = vec![];
        let mut owners = vec![];
        for (e, o) in map {
            if o.len() == 2 {
                edges.push(e);
                owners.push([o[0], o[1]]);
            } else if o.len() > 2 {
                return Err("nonmanifold front edge".into());
            }
        }
        let mut candidates = vec![];
        for (k, &ok) in eligible.iter().enumerate() {
            if !ok {
                continue;
            }
            let inc: Vec<_> = edges
                .iter()
                .enumerate()
                .filter(|(_, e)| e.contains(&k))
                .map(|(i, _)| i)
                .collect();
            if inc.len() != 4 {
                continue;
            }
            let a = inc[0];
            let opposite = *inc
                .iter()
                .find(|&&b| b != a && !owners[a].iter().any(|x| owners[b].contains(x)))
                .ok_or("missing opposite pair")?;
            let rest: Vec<_> = inc
                .iter()
                .copied()
                .filter(|&b| b != a && b != opposite)
                .collect();
            candidates.push((k, [[a, opposite], [rest[0], rest[1]]]));
        }
        // Two choices per vertex, with edge-exclusive continuation. Deterministic
        // implication propagation solves this 2-SAT instance without exponential search.
        let n = candidates.len();
        let mut graph = vec![vec![]; 2 * n];
        for i in 0..n {
            for j in i + 1..n {
                for a in 0..2 {
                    for b in 0..2 {
                        if candidates[i].1[a]
                            .iter()
                            .any(|e| candidates[j].1[b].contains(e))
                        {
                            graph[2 * i + a].push(2 * j + 1 - b);
                            graph[2 * j + b].push(2 * i + 1 - a);
                        }
                    }
                }
            }
        }
        fn propagate(
            k: usize,
            g: &[Vec<usize>],
            marks: &mut [bool],
            trail: &mut Vec<usize>,
        ) -> bool {
            let mut stack = vec![k];
            while let Some(x) = stack.pop() {
                if marks[x ^ 1] {
                    return false;
                }
                if marks[x] {
                    continue;
                }
                marks[x] = true;
                trail.push(x);
                stack.extend(&g[x]);
            }
            true
        }
        let mut marks = vec![false; 2 * n];
        for i in 0..n {
            if marks[2 * i] || marks[2 * i + 1] {
                continue;
            }
            let mut trail = vec![];
            if !propagate(2 * i, &graph, &mut marks, &mut trail) {
                for x in trail {
                    marks[x] = false
                }
                if !propagate(2 * i + 1, &graph, &mut marks, &mut vec![]) {
                    return Err("no edge-exclusive opposite-pair assignment".into());
                }
            }
        }
        let joints = candidates
            .iter()
            .enumerate()
            .map(|(i, (k, c))| {
                let a = if marks[2 * i] { 0 } else { 1 };
                (*k, [c[a][0], c[a][1], c[1 - a][0], c[1 - a][1]])
            })
            .collect();
        Ok(Self {
            polygons: polygons.to_vec(),
            edges,
            owners,
            joints,
            reference,
            reference_planes,
        })
    }
    /// Construct side planes: exact front-face bisectors except selected pairs,
    /// whose unique plane passes through their three front points. Returns balance
    /// residuals (oriented joint-taper angle differences in radians).
    pub fn evaluate(
        &self,
        points: &[V],
        faces: &[Plane],
    ) -> Result<(Vec<Plane>, Vec<f64>), String> {
        let mut faces = faces.to_vec();
        for ids in &self.polygons[faces.len().min(self.polygons.len())..] {
            let n = (v(points[ids[1]]) - v(points[ids[0]]))
                .cross(&(v(points[ids[2]]) - v(points[ids[0]])))
                .normalize();
            faces.push(Plane {
                n: n.into(),
                d: n.dot(&v(points[ids[0]])),
            });
        }
        let mut sides = vec![];
        for (e, o) in self.edges.iter().zip(&self.owners) {
            let d = v(faces[o[0]].n).normalize() - v(faces[o[1]].n).normalize();
            if d.norm() < 1e-12 {
                let axis = (v(points[e[1]]) - v(points[e[0]])).normalize();
                let n = axis.cross(&v(faces[o[0]].n)).normalize();
                sides.push(Plane {
                    n: n.into(),
                    d: n.dot(&v(points[e[0]])),
                });
                continue;
            }
            let n = d.normalize();
            sides.push(Plane {
                n: n.into(),
                d: n.dot(&v(points[e[0]])),
            });
        }
        for &(k, es) in &self.joints {
            let other = |i: usize| {
                let e = self.edges[i];
                if e[0] == k {
                    e[1]
                } else {
                    e[0]
                }
            };
            let a = v(points[other(es[0])]) - v(points[k]);
            let b = v(points[other(es[1])]) - v(points[k]);
            let cross = a.cross(&b);
            // A straight pair leaves one rotational degree of freedom. Choose
            // the plane perpendicular to the mean four incident face normals.
            let n = if cross.norm() < 1e-10 {
                let mean = self.owners[es[0]]
                    .iter()
                    .chain(&self.owners[es[1]])
                    .fold(Vector3::zeros(), |s, &i| s + v(faces[i].n));
                a.cross(&mean).normalize()
            } else {
                cross.normalize()
            };
            let p = Plane {
                n: n.into(),
                d: n.dot(&v(points[k])),
            };
            sides[es[0]] = p.clone();
            sides[es[1]] = p;
        }
        let mut r = vec![];
        for &(_, es) in &self.joints {
            for &i in &es[..2] {
                let n = v(sides[i].n);
                let [a, b] = self.owners[i];
                r.push(
                    n.dot(&v(faces[a].n).normalize()).clamp(-1., 1.).asin()
                        + n.dot(&v(faces[b].n).normalize()).clamp(-1., 1.).asin(),
                );
            }
        }
        Ok((sides, r))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn continued_pair_is_one_exact_plane_and_reports_imbalance() {
        let points = vec![
            [0., 0., 0.],
            [1., 0., 0.],
            [0., 1., 0.],
            [-1., 0., 0.],
            [0., -1., 0.],
        ];
        let faces = vec![
            Plane {
                n: [1., 0., 1.],
                d: 0.,
            },
            Plane {
                n: [0., 1., 1.],
                d: 0.,
            },
            Plane {
                n: [-1., 0., 1.],
                d: 0.,
            },
            Plane {
                n: [0., -1., 1.],
                d: 0.,
            },
        ];
        let plan = PairPlan {
            polygons: vec![],
            edges: vec![[0, 1], [0, 2], [0, 3], [0, 4]],
            owners: vec![[0, 1], [1, 2], [2, 3], [3, 0]],
            joints: vec![(0, [0, 1, 2, 3])],
            reference: points.clone(),
            reference_planes: faces.clone(),
        };
        let (s, r) = plan.evaluate(&points, &faces).unwrap();
        assert_eq!(s[0].n, s[1].n);
        assert_eq!(s[0].d, s[1].d);
        for p in &points[..3] {
            assert!((v(s[0].n).dot(&v(*p)) - s[0].d).abs() < 1e-12);
        }
        assert_eq!(r.len(), 2);
        let mut collinear = points;
        collinear[2] = [-1., 0., 0.];
        assert!(plan.evaluate(&collinear, &faces).is_ok());
    }
}

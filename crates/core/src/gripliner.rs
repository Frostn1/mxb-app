//! Read-only detection of the handlebar grips, so the rider's hands can be put on them after a
//! model swap: the hands' answer to [`crate::chainliner`].
//!
//! The game holds each hand to a point in `gfx.cfg` (`steer/leftgrip`, `steer/rightgrip`), in
//! the steer's frame: +x the rider's right, +y up, +z forward. Bikes seldom give a grip a
//! useful mesh name, so it is found by its shape. The steer is cut across at a row of
//! stations out along the bar; where the cut is a closed ring about a grip's size, and the
//! rings follow one straight line for about a grip's length, that is a grip. The hand goes on
//! its axis, halfway along it.
//!
//! Both grips have to agree: the two found must mirror each other. When they don't, or
//! something else on the bike looks as much like a grip, nothing is filled.

use std::collections::HashMap;
use std::path::Path;

use serde::Serialize;

/// A grip-shaped tube on one side of the bar.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GripCandidate {
    /// "leftgrip" or "rightgrip": the `gfx.cfg` block it would fill.
    pub grip: &'static str,
    /// On its axis, halfway along it. Metres, steer frame.
    pub centre: [f64; 3],
    pub radius: f64,
    pub length: f64,
    pub score: f64,
    /// No grip modelled: the outer [`HAND`] of a bare bar.
    #[serde(skip)]
    pub bare: bool,
}

/// What auto-align found. Never writes the file.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GripLine {
    /// The new `steer/leftgrip/pos`, rounded to 4 decimals. None leaves the current value.
    pub left: Option<[f64; 3]>,
    pub right: Option<[f64; 3]>,
    /// "high" | "medium"; None when nothing was filled.
    pub confidence: Option<String>,
    /// Best first, at most 6, both sides.
    pub candidates: Vec<GripCandidate>,
    /// What went wrong, as codes the app words in its own language: `gfx_unreadable`,
    /// `hrc_unreadable`, `model_unreadable` (missing, packed or protected), `no_grips`,
    /// `one_grip` (only one side found), `grips_uneven` (the two sides don't mirror each other),
    /// `grips_unsure` (something else fits as well), `grips_misplaced` (not where bars sit on a
    /// steer: a mesh stored turned over or in another frame) and `on_grips` (the file's own grips
    /// already sit on them).
    pub notes: Vec<String>,
    /// The nodes the grips follow (`link_obj`) in the main or first-person copy, when linked.
    pub linked: Vec<String>,
}

/// How finely the bar is cut, and between which distances from the centreline.
const STEP: f64 = 0.0025;
const FROM: f64 = 0.15;
const TO: f64 = 0.5;
/// A grip or a bare bar end, in radius: a 22 mm bar is 11 mm, rubber on it 14 to 18 mm.
const RADIUS: [f64; 2] = [0.009, 0.0215];
/// Below this there is no rubber on the bar.
const RUBBER: f64 = 0.0125;
/// A grip is 11 to 14 cm. Shorter than this is a clamp or a bar plug.
const SHORTEST: f64 = 0.08;
/// Longer than this is the bar itself, with no grip modelled: the hand takes the outer [`HAND`].
const LONGEST: f64 = 0.15;
/// A gloved hand is about 9.5 cm across, its outer edge at the bar end.
const HAND: f64 = 0.095;
/// The other side's grip, mirrored, has to be this close (along the bar, and across it).
const EVEN: [f64; 2] = [0.02, 0.012];
/// The game hangs a hand from its palm, not the bar's axis: on the stock bikes the grip point
/// sits this far above (y) and ahead (z) of the axis, and this far inboard of the middle of
/// modelled rubber (the glove stops short of the bar end).
const PALM: [f64; 2] = [0.006, 0.0075];
const INBOARD: f64 = 0.007;
/// The bars are the top of a steer (2 to 5 cm under its highest point on every stock bike),
/// clamped on its axis and swept back (z 0 to -7 cm): grips anywhere else are on a mesh stored
/// turned over or in another frame.
const BELOW_TOP: f64 = 0.1;
const AXIS_Z: [f64; 2] = [-0.12, 0.03];
/// A file's own grip point within this of a found grip's rubber, and along it, is on the grip.
const ON_GRIP: f64 = 0.01;

#[derive(Debug, Clone, Copy)]
struct Ring {
    station: usize,
    y: f64,
    z: f64,
    radius: f64,
    /// How far round it goes, 0..1.
    coverage: f64,
    /// How far from a circle, as a share of the radius.
    rough: f64,
}

fn at_station(k: usize) -> f64 {
    // Off the round numbers people put vertices on.
    FROM + (k as f64 + 0.5) * STEP + 1.37e-5
}

fn root_of(parent: &mut [usize], mut i: usize) -> usize {
    while parent[i] != i {
        parent[i] = parent[parent[i]];
        i = parent[i];
    }
    i
}

/// One piece of a cut: the two mesh edges it runs between, and where it crosses them (y, z).
struct Cut {
    edges: [(u32, u32); 2],
    ends: [[f64; 2]; 2],
}

/// Where the mesh crosses each station on one side (`side` -1 the left, +1 the right).
fn cuts(points: &[[f64; 3]], tris: &[u32], side: f64) -> Vec<Vec<Cut>> {
    let stations = ((TO - FROM) / STEP) as usize;
    let mut out: Vec<Vec<Cut>> = (0..stations).map(|_| Vec::new()).collect();
    // A seam splits a vertex in two: weld by place, so a ring closes across it.
    let mut ids = HashMap::<(i64, i64, i64), u32>::new();
    let weld: Vec<u32> = points
        .iter()
        .map(|p| {
            let key = p.map(|v| (v * 5000.0).round() as i64);
            let next = ids.len() as u32;
            *ids.entry((key[0], key[1], key[2])).or_insert(next)
        })
        .collect();
    for tri in tris.chunks_exact(3) {
        let t = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
        if t.iter().any(|&i| i >= points.len() || !points[i].iter().all(|v| v.is_finite())) {
            continue;
        }
        let u = t.map(|i| points[i][0] * side);
        let (lo, hi) = (u[0].min(u[1]).min(u[2]), u[0].max(u[1]).max(u[2]));
        if hi < FROM || lo > TO {
            continue;
        }
        let first = ((lo - FROM) / STEP - 1.0).max(0.0) as usize;
        for (k, station) in out.iter_mut().enumerate().skip(first) {
            let x = at_station(k);
            if x > hi {
                break;
            }
            let mut hit: Vec<((u32, u32), [f64; 2])> = Vec::with_capacity(2);
            for (a, b) in [(0, 1), (1, 2), (2, 0)] {
                if (u[a] > x) == (u[b] > x) {
                    continue;
                }
                let s = (x - u[a]) / (u[b] - u[a]);
                let (p, q) = (points[t[a]], points[t[b]]);
                let (wa, wb) = (weld[t[a]], weld[t[b]]);
                hit.push(((wa.min(wb), wa.max(wb)), [p[1] + s * (q[1] - p[1]), p[2] + s * (q[2] - p[2])]));
            }
            if let [a, b] = hit[..] {
                station.push(Cut { edges: [a.0, b.0], ends: [a.1, b.1] });
            }
        }
    }
    out
}

/// The least-squares circle through weighted points: centre and radius.
fn circle(points: &[([f64; 2], f64)]) -> Option<([f64; 2], f64)> {
    let total: f64 = points.iter().map(|p| p.1).sum();
    if total <= 0.0 {
        return None;
    }
    let mean = |f: &dyn Fn([f64; 2]) -> f64| points.iter().map(|(p, w)| w * f(*p)).sum::<f64>() / total;
    let (my, mz) = (mean(&|p| p[0]), mean(&|p| p[1]));
    let (yy, zz, yz) = (
        mean(&|p| (p[0] - my).powi(2)),
        mean(&|p| (p[1] - mz).powi(2)),
        mean(&|p| (p[0] - my) * (p[1] - mz)),
    );
    let sq = |p: [f64; 2]| (p[0] - my).powi(2) + (p[1] - mz).powi(2);
    let (ys, zs) = (mean(&|p| (p[0] - my) * sq(p)), mean(&|p| (p[1] - mz) * sq(p)));
    let det = 2.0 * (yy * zz - yz * yz);
    if det.abs() < 1e-18 {
        return None;
    }
    let (cy, cz) = ((ys * zz - zs * yz) / det, (zs * yy - ys * yz) / det);
    Some(([my + cy, mz + cz], (cy * cy + cz * cz + yy + zz).sqrt()))
}

/// The grip-sized rings of one station, the outermost where one sits inside another (the bar
/// inside its grip).
fn rings(station: usize, cuts: &[Cut]) -> Vec<Ring> {
    // Pieces that meet on a mesh edge are one outline.
    let mut parent: Vec<usize> = (0..cuts.len()).collect();
    let mut by_edge = HashMap::<(u32, u32), usize>::new();
    for (i, cut) in cuts.iter().enumerate() {
        for edge in cut.edges {
            let j = *by_edge.entry(edge).or_insert(i);
            let (a, b) = (root_of(&mut parent, i), root_of(&mut parent, j));
            parent[a] = b;
        }
    }
    let mut outlines = HashMap::<usize, Vec<&Cut>>::new();
    for (i, cut) in cuts.iter().enumerate() {
        outlines.entry(root_of(&mut parent, i)).or_default().push(cut);
    }
    let mut found: Vec<Ring> = outlines
        .values()
        .filter_map(|outline| {
            // Corners and middles, by length: a square's middles are well inside its corners,
            // a low-poly tube's are not.
            let mut samples = Vec::with_capacity(outline.len() * 3);
            for Cut { ends: [a, b], .. } in outline {
                let l = (a[0] - b[0]).hypot(a[1] - b[1]);
                samples.push((*a, l / 4.0));
                samples.push((*b, l / 4.0));
                samples.push(([(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0], l / 2.0));
            }
            let ([y, z], radius) = circle(&samples)?;
            if !(RADIUS[0]..=RADIUS[1]).contains(&radius) {
                return None;
            }
            let total: f64 = samples.iter().map(|s| s.1).sum();
            let off: f64 = samples.iter().map(|(p, w)| w * ((p[0] - y).hypot(p[1] - z) - radius).powi(2)).sum();
            let rough = (off / total).sqrt() / radius;
            let mut bins = 0u64;
            for Cut { ends: [a, b], .. } in outline {
                let from = (a[1] - z).atan2(a[0] - y);
                let mut turn = (b[1] - z).atan2(b[0] - y) - from;
                turn -= (turn / std::f64::consts::TAU).round() * std::f64::consts::TAU;
                for i in 0..=8 {
                    let angle = (from + turn * i as f64 / 8.0).rem_euclid(std::f64::consts::TAU);
                    bins |= 1 << ((angle / std::f64::consts::TAU * 36.0) as u64 % 36);
                }
            }
            let coverage = bins.count_ones() as f64 / 36.0;
            (rough <= 0.12 && coverage >= 0.6).then_some(Ring { station, y, z, radius, coverage, rough })
        })
        .collect();
    found.sort_by(|a, b| b.radius.total_cmp(&a.radius).then(a.y.total_cmp(&b.y)).then(a.z.total_cmp(&b.z)));
    let mut kept: Vec<Ring> = Vec::new();
    for ring in found {
        if !kept.iter().any(|k| (k.y - ring.y).hypot(k.z - ring.z) < 0.003) {
            kept.push(ring);
        }
    }
    kept
}

/// Rings that follow one another out along the bar.
fn tubes(stations: Vec<Vec<Ring>>) -> Vec<Vec<Ring>> {
    let mut out: Vec<Vec<Ring>> = Vec::new();
    for ring in stations.into_iter().flatten() {
        let next = out
            .iter_mut()
            .filter_map(|tube| {
                let last = tube.last()?;
                let gap = ring.station.checked_sub(last.station).filter(|g| (1..=4).contains(g))?;
                let off = (ring.y - last.y).hypot(ring.z - last.z);
                // A bar end sweeps back and up, up to about 35 degrees.
                (off < 0.0015 + 0.7 * STEP * gap as f64).then_some((off, tube))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0));
        match next {
            Some((_, tube)) => tube.push(ring),
            None => out.push(vec![ring]),
        }
    }
    out
}

/// The grip at the outer end of a tube: its outermost stretch of one thickness.
fn grip_on(tube: &[Ring], side: f64) -> Option<GripCandidate> {
    let end = tube.last()?.station;
    let within = |r: &&Ring, m: f64| (end - r.station) as f64 * STEP <= m;
    let mut outer: Vec<f64> = tube.iter().filter(|r| within(r, 0.07)).map(|r| r.radius).collect();
    outer.sort_by(f64::total_cmp);
    let thick = outer[outer.len() / 2];
    let mut grip: Vec<Ring> = Vec::new();
    for ring in tube.iter().rev() {
        let fits = (0.8..=1.25).contains(&(ring.radius / thick));
        match grip.last() {
            // The end itself may be a flange, a plug or a guard's mount.
            None if !fits && within(&ring, 0.03) => {}
            None if !fits => return None,
            // More than two stations of anything else is where it ends: the flange at the inner
            // end, then bare bar. Less is a groove, or the gap by a lock-on collar.
            Some(last) if last.station - ring.station > 3 => break,
            _ if fits => grip.push(*ring),
            _ => {}
        }
    }
    let (outermost, innermost) = (grip.first()?.station, grip.last()?.station);
    let mut length = (outermost - innermost + 1) as f64 * STEP;
    if length < SHORTEST {
        return None;
    }
    let bare = length > LONGEST;
    if bare {
        length = HAND;
        grip.retain(|r| (outermost - r.station) as f64 * STEP <= HAND);
    }
    // Its axis: a straight line through the rings' centres.
    let n = grip.len() as f64;
    let mean = |f: &dyn Fn(&Ring) -> f64| grip.iter().map(f).sum::<f64>() / n;
    let x = |r: &Ring| at_station(r.station);
    let (mx, my, mz) = (mean(&x), mean(&|r| r.y), mean(&|r| r.z));
    let xx = mean(&|r| (x(r) - mx).powi(2));
    let (sy, sz) = (mean(&|r| (x(r) - mx) * (r.y - my)) / xx, mean(&|r| (x(r) - mx) * (r.z - mz)) / xx);
    let bend = grip
        .iter()
        .map(|r| (r.y - my - sy * (x(r) - mx)).hypot(r.z - mz - sz * (x(r) - mx)))
        .fold(0.0, f64::max);
    if bend > 0.004 {
        return None;
    }
    let mid = at_station(outermost) + STEP / 2.0 - length / 2.0;
    if !(0.22..=0.42).contains(&mid) {
        return None;
    }
    let radius = mean(&|r| r.radius);
    let rubber = if radius >= RUBBER { 1.0 } else { 0.7 };
    let score = mean(&|r| r.coverage) * (1.0 - 4.0 * mean(&|r| r.rough)) * (length / 0.11).min(1.0) * rubber;
    Some(GripCandidate {
        grip: if side < 0.0 { "leftgrip" } else { "rightgrip" },
        centre: [side * mid, my + sy * (mid - mx), mz + sz * (mid - mx)],
        radius,
        length,
        score,
        bare,
    })
}

/// The grip-shaped tubes on both sides of a steer mesh, best first.
pub fn find_grips(points: &[[f64; 3]], tris: &[u32]) -> Vec<GripCandidate> {
    let mut out: Vec<GripCandidate> = [-1.0, 1.0]
        .into_iter()
        .flat_map(|side| {
            let stations = cuts(points, tris, side).iter().enumerate().map(|(k, c)| rings(k, c)).collect();
            tubes(stations).into_iter().filter_map(move |tube| grip_on(&tube, side)).collect::<Vec<_>>()
        })
        .collect();
    out.sort_by(|a, b| b.score.total_cmp(&a.score).then(a.centre[0].total_cmp(&b.centre[0])));
    out
}

/// What to fill from the candidates: the left and right grip, and how sure that is, or the
/// note saying why not.
type Pick = (Option<[f64; 3]>, Option<[f64; 3]>, Option<&'static str>, Option<&'static str>);

/// Where the game wants the grip point for a grip found at `c`: see [`PALM`].
fn hand_on(c: &GripCandidate) -> [f64; 3] {
    let inboard = if c.bare || c.radius < RUBBER { 0.0 } else { INBOARD };
    [c.centre[0] - c.centre[0].signum() * inboard, c.centre[1] + PALM[0], c.centre[2] + PALM[1]]
}

fn pick(candidates: &[GripCandidate]) -> Pick {
    let side = |grip: &str| candidates.iter().filter(|c| c.grip == grip).collect::<Vec<_>>();
    let (left, right) = (side("leftgrip"), side("rightgrip"));
    if left.is_empty() && right.is_empty() {
        return (None, None, None, Some("no_grips"));
    }
    if left.is_empty() || right.is_empty() {
        let only = if left.is_empty() { &right } else { &left };
        if only.get(1).is_some_and(|c| c.score > 0.8 * only[0].score) {
            return (None, None, None, Some("grips_unsure"));
        }
        let at = |c: &[&GripCandidate]| c.first().map(|c| hand_on(c));
        return (at(&left), at(&right), Some("medium"), Some("one_grip"));
    }
    let mut pairs: Vec<(f64, &GripCandidate, &GripCandidate)> = Vec::new();
    for l in &left {
        for r in &right {
            let along = (l.centre[0] + r.centre[0]).abs();
            let across = (l.centre[1] - r.centre[1]).hypot(l.centre[2] - r.centre[2]);
            if along <= EVEN[0] && across <= EVEN[1] {
                pairs.push((l.score + r.score, l, r));
            }
        }
    }
    pairs.sort_by(|a, b| b.0.total_cmp(&a.0));
    let Some((best, l, r)) = pairs.first().copied() else {
        return (None, None, None, Some("grips_uneven"));
    };
    if pairs.get(1).is_some_and(|p| p.0 > 0.8 * best) {
        return (None, None, None, Some("grips_unsure"));
    }
    let sure = [l, r].iter().all(|c| c.radius >= RUBBER && c.score > 0.7);
    // Mirrored, as every bike's own grips are: a lever clamp on one side doesn't move one hand.
    let (a, b) = (hand_on(l), hand_on(r));
    let [x, y, z] = [(b[0] - a[0]) / 2.0, (a[1] + b[1]) / 2.0, (a[2] + b[2]) / 2.0];
    (Some([-x, y, z]), Some([x, y, z]), Some(if sure { "high" } else { "medium" }), None)
}

/// Read the model layers around `gfx_path` and propose where both hands go.
pub fn auto_align(gfx_path: &Path, bike_dir: &Path) -> GripLine {
    let mut out =
        GripLine { left: None, right: None, confidence: None, candidates: Vec::new(), notes: Vec::new(), linked: Vec::new() };
    let mut own: [Option<[f64; 3]>; 2] = [None, None];
    let mut own_linked = [false; 2];
    match std::fs::read(gfx_path) {
        Ok(bytes) => {
            let doc = crate::gfxedit::Doc::parse(&crate::gfxedit::decode(&bytes).0);
            for (i, grip) in crate::gfxedit::GRIPS.into_iter().enumerate() {
                let at = |k| doc.get(&format!("steer/{grip}/pos/{k}")).and_then(|v| v.trim().parse::<f64>().ok());
                own[i] = (|| Some([at("x")?, at("y")?, at("z")?]))();
                own_linked[i] = doc.get(&format!("steer/{grip}/link_obj")).is_some();
            }
            for prefix in ["", "cockpit/"] {
                for grip in crate::gfxedit::GRIPS {
                    if let Some(node) = doc.get(&format!("{prefix}steer/{grip}/link_obj")) {
                        if !out.linked.iter().any(|l| l == node) {
                            out.linked.push(node.to_string());
                        }
                    }
                }
            }
        }
        Err(_) => out.notes.push("gfx_unreadable".to_string()),
    }
    let model_dir = gfx_path.parent().unwrap_or(bike_dir);
    let packed = crate::viewer::packed_layer(bike_dir);
    let hrc = crate::chainliner::loose_file(model_dir, bike_dir, "steer.hrc")
        .or_else(|| crate::chainliner::packed_named(&packed, "steer.hrc"));
    let (points, tris) = match crate::chainliner::part_mesh(model_dir, bike_dir, &packed, hrc, "steer") {
        Ok(mesh) => mesh,
        Err(note) => {
            out.notes.push(note.to_string());
            return out;
        }
    };
    let mut candidates = find_grips(&points, &tris);
    let (mut left, mut right, mut confidence, mut note) = pick(&candidates);
    let top = points.iter().map(|p| p[1]).fold(f64::MIN, f64::max);
    if [left, right].iter().flatten().any(|p| p[1] < top - BELOW_TOP || !(AXIS_Z[0]..=AXIS_Z[1]).contains(&p[2])) {
        (left, right, confidence, note) = (None, None, None, Some("grips_misplaced"));
    }
    // A file whose own grips already sit on the ones found keeps them: they are the modder's
    // pick. Linked to a node, the game doesn't use them, so they are written back as numbers.
    let on_grip = |p: [f64; 3], grip: &str| {
        candidates.iter().filter(|c| c.grip == grip).any(|c| {
            (p[1] - c.centre[1]).hypot(p[2] - c.centre[2]) <= c.radius + ON_GRIP && (p[0] - c.centre[0]).abs() <= c.length / 2.0
        })
    };
    if (left.is_some() || right.is_some())
        && crate::gfxedit::GRIPS.into_iter().enumerate().all(|(i, g)| own[i].is_some_and(|p| on_grip(p, g)))
    {
        if own_linked.iter().any(|&l| l) {
            (left, right) = (own[0], own[1]);
        } else {
            (left, right, confidence, note) = (None, None, None, Some("on_grips"));
        }
    }
    let round = |p: [f64; 3]| p.map(|v| (v * 10_000.0).round() / 10_000.0);
    out.left = left.map(round);
    out.right = right.map(round);
    out.confidence = confidence.map(str::to_string);
    out.notes.extend(note.map(str::to_string));
    candidates.truncate(6);
    out.candidates = candidates;
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    type V3 = [f64; 3];

    /// A steer built from simple shapes, both sides: no real bike's mesh ships with the repo.
    #[derive(Default)]
    struct Steer {
        points: Vec<V3>,
        tris: Vec<u32>,
    }

    impl Steer {
        /// A tube along `path`, `radii` at each point of it, `n` sides. `knurl` pushes every
        /// other side in by that much. The seam is split, as a UV seam splits it.
        fn tube(&mut self, path: &[V3], radii: &[f64], n: usize, knurl: f64) {
            let base = self.points.len() as u32;
            for (i, (p, r)) in path.iter().zip(radii).enumerate() {
                let (a, b) = (path[i.saturating_sub(1)], path[(i + 1).min(path.len() - 1)]);
                let d = unit([b[0] - a[0], b[1] - a[1], b[2] - a[2]]);
                let e1 = unit(cross(d, if d[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] }));
                let e2 = cross(d, e1);
                for k in 0..=n {
                    let t = (k % n) as f64 / n as f64 * std::f64::consts::TAU;
                    let r = r - if k % 2 == 1 { knurl } else { 0.0 };
                    self.points.push([0, 1, 2].map(|c| p[c] + r * (t.cos() * e1[c] + t.sin() * e2[c])));
                }
            }
            let row = n as u32 + 1;
            for i in 0..path.len() as u32 - 1 {
                for k in 0..n as u32 {
                    let a = base + i * row + k;
                    self.tris.extend([a, a + 1, a + row, a + 1, a + row + 1, a + row]);
                }
            }
        }

        fn slab(&mut self, lo: V3, hi: V3) {
            let base = self.points.len() as u32;
            for i in 0..8 {
                self.points.push([0, 1, 2].map(|c| if i >> c & 1 == 1 { hi[c] } else { lo[c] }));
            }
            for q in [[0, 1, 3, 2], [4, 5, 7, 6], [0, 1, 5, 4], [2, 3, 7, 6], [0, 2, 6, 4], [1, 3, 7, 5]] {
                self.tris.extend([q[0], q[1], q[2], q[0], q[2], q[3]].map(|v: u32| base + v));
            }
        }

        /// What every steer has besides grips: fork tubes, clamps, a plate, a crossbar.
        fn front_end(&mut self) {
            for x in [-0.11, 0.11] {
                self.tube(&[[x, -0.35, 0.03], [x, 0.03, 0.03]], &[0.027, 0.027], 20, 0.0);
            }
            self.slab([-0.14, -0.02, -0.03], [0.14, 0.02, 0.06]);
            self.slab([-0.12, 0.05, 0.08], [0.12, 0.22, 0.085]);
            self.tube(&[[-0.13, 0.19, 0.0], [0.13, 0.19, 0.0]], &[0.0065, 0.0065], 12, 0.0);
        }

        fn grips(&self) -> Vec<GripCandidate> {
            find_grips(&self.points, &self.tris)
        }
    }

    fn cross(a: V3, b: V3) -> V3 {
        [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
    }
    fn unit(a: V3) -> V3 {
        let l = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt();
        a.map(|v| v / l)
    }

    /// A bar's outer end on one side: straight, from `inner` to `outer` (right-hand numbers).
    #[derive(Clone, Copy)]
    struct Bar {
        side: f64,
        inner: V3,
        outer: V3,
    }

    impl Bar {
        /// The point `m` metres in from the end.
        fn from_end(&self, m: f64) -> V3 {
            let d = unit([0, 1, 2].map(|c| self.inner[c] - self.outer[c]));
            let p = [0, 1, 2].map(|c| self.outer[c] + d[c] * m);
            [p[0] * self.side, p[1], p[2]]
        }
        fn span(&self, a: f64, b: f64) -> [V3; 2] {
            [self.from_end(a), self.from_end(b)]
        }
    }

    fn bars(inner: V3, outer: V3) -> [Bar; 2] {
        [-1.0, 1.0].map(|side| Bar { side, inner, outer })
    }

    /// A lever ahead of the grip: a flat blade, and its perch clamped round the bar.
    fn lever(s: &mut Steer, bar: &Bar) {
        let [a, b] = bar.span(0.05, 0.17);
        s.slab(
            [a[0].min(b[0]), a[1].min(b[1]) - 0.004, a[2].min(b[2]) + 0.05],
            [a[0].max(b[0]), a[1].max(b[1]) + 0.004, a[2].max(b[2]) + 0.062],
        );
        s.tube(&bar.span(0.16, 0.185), &[0.0175, 0.0175], 16, 0.0);
    }

    /// The 2027 KTM's bars, near enough: swept back, 40 cm to the end, 32 mm rubber with a flange.
    fn motocross() -> (Steer, [V3; 2]) {
        let mut s = Steer::default();
        s.front_end();
        let mut want = [[0.0; 3]; 2];
        for (i, bar) in bars([0.2, 0.235, 0.0], [0.4, 0.262, -0.045]).iter().enumerate() {
            s.tube(&[[0.0, 0.17, 0.02], [bar.side * 0.08, 0.17, 0.02], bar.from_end(0.2), bar.from_end(0.0)], &[0.014, 0.014, 0.011, 0.011], 24, 0.0);
            // Rubber over the bar, then its flange at the inner end.
            let g = [0.0, 0.118, 0.1185, 0.123];
            s.tube(&g.map(|m| bar.from_end(m)), &[0.016, 0.016, 0.027, 0.027], 24, 0.0);
            lever(&mut s, bar);
            want[i] = bar.from_end(0.059);
        }
        (s, want)
    }

    /// Eight-sided grips drawn straight onto the end of an eight-sided bar, bars straight across.
    fn low_poly() -> (Steer, [V3; 2]) {
        let mut s = Steer::default();
        s.front_end();
        let mut want = [[0.0; 3]; 2];
        for (i, bar) in bars([0.2, 0.205, -0.04], [0.385, 0.205, -0.04]).iter().enumerate() {
            let at = [0.19, 0.1201, 0.12, 0.0].map(|m| bar.from_end(m));
            s.tube(&at, &[0.011, 0.011, 0.0165, 0.0165], 8, 0.0);
            want[i] = bar.from_end(0.06);
        }
        (s, want)
    }

    /// Knurled lock-on grips with a collar at both ends, and wrap-around guards that reach past
    /// them: a round tube bolted into the bar end and bent round the front.
    fn enduro() -> (Steer, [V3; 2]) {
        let mut s = Steer::default();
        s.front_end();
        let mut want = [[0.0; 3]; 2];
        for (i, bar) in bars([0.2, 0.25, -0.01], [0.405, 0.27, -0.06]).iter().enumerate() {
            s.tube(&bar.span(0.2, 0.0), &[0.011, 0.011], 16, 0.0);
            s.tube(&bar.span(0.008, 0.128), &[0.0165, 0.0165], 32, 0.0015);
            s.tube(&bar.span(0.0, 0.0075), &[0.019, 0.019], 16, 0.0);
            s.tube(&bar.span(0.1285, 0.136), &[0.024, 0.024], 16, 0.0);
            lever(&mut s, bar);
            let [e, m] = [bar.from_end(-0.012), bar.from_end(0.1)];
            let guard = [e, [e[0], e[1], e[2] + 0.06], [m[0], m[1], m[2] + 0.11], [m[0] * 0.6, m[1], m[2] + 0.07]];
            s.tube(&guard, &[0.01; 4], 16, 0.0);
            want[i] = bar.from_end(0.064);
        }
        (s, want)
    }

    fn off(a: V3, b: V3) -> f64 {
        [0, 1, 2].iter().map(|&c| (a[c] - b[c]).powi(2)).sum::<f64>().sqrt()
    }

    /// The grip point for a spot on a grip's axis (see [`PALM`]).
    fn hand(p: V3, bare: bool) -> V3 {
        [p[0] - p[0].signum() * if bare { 0.0 } else { INBOARD }, p[1] + PALM[0], p[2] + PALM[1]]
    }

    #[test]
    fn the_hands_go_halfway_along_each_grip_on_three_kinds_of_bars() {
        for (name, (steer, want)) in [("motocross", motocross()), ("low poly", low_poly()), ("enduro", enduro())] {
            let found = steer.grips();
            let (left, right, confidence, note) = pick(&found);
            assert_eq!((confidence, note), (Some("high"), None), "{name}: {found:#?}");
            for (got, want) in [left.unwrap(), right.unwrap()].into_iter().zip(want) {
                assert!(off(got, hand(want, false)) < 0.005, "{name}: {got:?}, not {want:?}");
            }
        }
    }

    /// Bars and grips of every usual size, coarse and fine, the throttle side with its housing
    /// hard against the grip. Never more than 8 mm off, on either side.
    #[test]
    fn any_usual_size_of_bar_and_grip_is_found() {
        for end in [0.36, 0.39, 0.42] {
            for (rise, sweep) in [(0.0, 0.0), (0.03, -0.05), (0.05, -0.08)] {
                for sides in [6, 8, 12, 24, 48] {
                    for (radius, length) in [(0.014, 0.105), (0.016, 0.12), (0.018, 0.135)] {
                        let mut s = Steer::default();
                        s.front_end();
                        let ends = bars([0.18, 0.24, -0.01], [end, 0.24 + rise, -0.01 + sweep]);
                        for bar in &ends {
                            s.tube(&bar.span(0.18, 0.0), &[0.011, 0.011], sides, 0.0);
                            s.tube(&bar.span(length, 0.0), &[radius, radius], sides, 0.0);
                            lever(&mut s, bar);
                        }
                        s.tube(&ends[1].span(length + 0.035, length), &[0.026, 0.026], sides, 0.0);
                        let what = format!("end {end} sweep {sweep} sides {sides} radius {radius}");
                        let found = s.grips();
                        let (left, right, confidence, _) = pick(&found);
                        assert!(confidence.is_some(), "{what}: {found:#?}");
                        for (got, bar) in [left, right].into_iter().zip(&ends) {
                            let want = hand(bar.from_end(length / 2.0), false);
                            assert!(off(got.unwrap(), want) < 0.008, "{what}: {got:?}, not {want:?}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn a_bar_with_no_grips_modelled_takes_the_hand_near_its_end_and_is_less_sure() {
        let mut s = Steer::default();
        s.front_end();
        let ends = bars([0.12, 0.2, 0.0], [0.4, 0.25, -0.03]);
        for bar in &ends {
            s.tube(&bar.span(0.28, 0.0), &[0.011, 0.011], 20, 0.0);
        }
        let (left, right, confidence, _) = pick(&s.grips());
        assert_eq!(confidence, Some("medium"));
        for (got, bar) in [left, right].into_iter().zip(&ends) {
            assert!(off(got.unwrap(), hand(bar.from_end(HAND / 2.0), true)) < 0.005, "{got:?}");
        }
    }

    #[test]
    fn a_steer_with_no_bars_places_nothing() {
        let mut s = Steer::default();
        s.front_end();
        assert_eq!(pick(&s.grips()), (None, None, None, Some("no_grips")));
    }

    #[test]
    fn one_grip_is_filled_alone() {
        let mut s = Steer::default();
        let [left, _] = bars([0.2, 0.22, -0.02], [0.4, 0.22, -0.02]);
        s.tube(&left.span(0.12, 0.0), &[0.016, 0.016], 20, 0.0);
        let (l, r, confidence, note) = pick(&s.grips());
        assert!(off(l.unwrap(), hand(left.from_end(0.06), false)) < 0.004 && r.is_none());
        assert_eq!((confidence, note), (Some("medium"), Some("one_grip")));
    }

    #[test]
    fn grips_that_do_not_mirror_each_other_are_left_alone() {
        let mut s = Steer::default();
        let [left, _] = bars([0.2, 0.22, -0.02], [0.4, 0.22, -0.02]);
        let [_, right] = bars([0.2, 0.3, 0.05], [0.4, 0.3, 0.05]);
        s.tube(&left.span(0.12, 0.0), &[0.016, 0.016], 20, 0.0);
        s.tube(&right.span(0.12, 0.0), &[0.016, 0.016], 20, 0.0);
        let found = s.grips();
        assert_eq!(found.len(), 2);
        assert_eq!(pick(&found), (None, None, None, Some("grips_uneven")));
    }

    #[test]
    fn two_things_that_look_like_grips_are_not_guessed_between() {
        let (mut s, _) = motocross();
        for bar in bars([0.2, 0.24, 0.09], [0.4, 0.24, 0.09]) {
            s.tube(&bar.span(0.12, 0.0), &[0.016, 0.016], 20, 0.0);
        }
        let found = s.grips();
        assert_eq!(pick(&found), (None, None, None, Some("grips_unsure")));
        assert_eq!(found.len(), 4);
    }

    /// An `.edf` holding one node named `steer`.
    fn edf(steer: &Steer) -> Vec<u8> {
        let mut b = vec![0u8; 0x54];
        b[..4].copy_from_slice(b"EDF\0");
        b.extend((steer.points.len() as u32).to_le_bytes());
        b.extend(steer.points.iter().flatten().flat_map(|v| (*v as f32).to_le_bytes()));
        b.extend(vec![0u8; steer.points.len() * (72 - 12)]);
        b.extend((steer.tris.len() as u32 / 3).to_le_bytes());
        b.extend(steer.tris.iter().flat_map(|i| i.to_le_bytes()));
        b.extend(1u32.to_le_bytes());
        b.extend(b"steer\0");
        b
    }

    const GFX: &str = "steer\n{\n\tleftgrip\n\t{\n\t\tlink_obj = grip_l\n\t}\n}\n";
    const HRC: &str = "level0\n{\n\tname = steer\n\tscene = model.edf\n}\n";

    #[test]
    fn a_bike_folder_is_read_and_a_model_missing_its_mesh_uses_the_bikes() {
        let root = std::env::temp_dir().join(format!("mxb-gripliner-{}", std::process::id()));
        let bike = root.join("KTM250");
        let blend = bike.join("FrostMod Models").join("Blend");
        std::fs::create_dir_all(&blend).unwrap();
        std::fs::write(blend.join("gfx.cfg"), GFX).unwrap();
        let gone = auto_align(&blend.join("gfx.cfg"), &bike);
        assert_eq!(gone.notes, vec!["hrc_unreadable".to_string()]);
        assert_eq!((gone.left, gone.confidence), (None, None));

        std::fs::write(bike.join("Steer.hrc"), HRC).unwrap();
        let gone = auto_align(&blend.join("gfx.cfg"), &bike);
        assert_eq!(gone.notes, vec!["model_unreadable".to_string()]);

        let (steer, want) = motocross();
        std::fs::write(bike.join("model.edf"), edf(&steer)).unwrap();
        let found = auto_align(&blend.join("gfx.cfg"), &bike);
        assert_eq!((found.confidence.as_deref(), found.notes.len()), (Some("high"), 0));
        assert!(off(found.left.unwrap(), hand(want[0], false)) < 0.005 && off(found.right.unwrap(), hand(want[1], false)) < 0.005);
        assert_eq!(found.linked, vec!["grip_l".to_string()]);
        std::fs::remove_dir_all(root).unwrap();
    }

    /// A bike folder holding `steer` as its model and `gfx` as its gfx.cfg, auto-aligned.
    fn align(name: &str, steer: &Steer, gfx: &str) -> GripLine {
        let bike = std::env::temp_dir().join(format!("mxb-gripliner-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&bike).unwrap();
        std::fs::write(bike.join("gfx.cfg"), gfx).unwrap();
        std::fs::write(bike.join("steer.hrc"), HRC).unwrap();
        std::fs::write(bike.join("model.edf"), edf(steer)).unwrap();
        let found = auto_align(&bike.join("gfx.cfg"), &bike);
        std::fs::remove_dir_all(bike).unwrap();
        found
    }

    #[test]
    fn a_steer_stored_turned_over_or_in_another_frame_is_refused() {
        let (mut s, _) = motocross();
        // The hoses hang back behind the bars, as on a real front end.
        s.tube(&[[0.0, 0.1, -0.05], [0.0, -0.1, -0.25]], &[0.006, 0.006], 8, 0.0);
        assert_eq!(align("upright", &s, "").confidence.as_deref(), Some("high"));
        let refused = |name: &str, f: fn(V3) -> V3| {
            let moved = Steer { points: s.points.iter().map(|&p| f(p)).collect(), tris: s.tris.clone() };
            let found = align(name, &moved, "");
            (found.left, found.confidence, found.notes) == (None, None, vec!["grips_misplaced".to_string()])
        };
        assert!(refused("turned", |p| [-p[0], -p[2], -p[1]]));
        assert!(refused("ahead", |p| [p[0], p[1], p[2] + 0.1]));
    }

    #[test]
    fn grips_the_file_already_has_on_the_bars_stay_and_linked_ones_turn_to_numbers() {
        let (s, want) = motocross();
        let grip = |name: &str, p: V3, link: &str| {
            format!("\t{name}\n\t{{\n{link}\t\tpos\n\t\t{{\n\t\t\tx = {}\n\t\t\ty = {}\n\t\t\tz = {}\n\t\t}}\n\t}}\n", p[0], p[1], p[2])
        };
        let own = [[want[0][0] + 0.012, want[0][1] - 0.008, want[0][2] + 0.006], [want[1][0] - 0.012, want[1][1] - 0.008, want[1][2] + 0.006]]
            .map(|p| p.map(|v| (v * 10_000.0).round() / 10_000.0));
        let gfx = |link: &str| format!("steer\n{{\n{}{}}}\n", grip("leftgrip", own[0], link), grip("rightgrip", own[1], link));
        let kept = align("kept", &s, &gfx(""));
        assert_eq!((kept.left, kept.right, kept.notes), (None, None, vec!["on_grips".to_string()]));
        let linked = align("linked", &s, &gfx("\t\tlink_obj = steer\n"));
        assert_eq!((linked.left, linked.right), (Some(own[0]), Some(own[1])));
        // Off the grips (another bike's numbers), they are replaced.
        let far = gfx("").replace(&format!("y = {}", own[0][1]), "y = 0.15").replace(&format!("y = {}", own[1][1]), "y = 0.15");
        assert!(align("far", &s, &far).left.is_some_and(|p| off(p, hand(want[0], false)) < 0.005));
    }

    /// A real bike's folder, against the grips its own `gfx.cfg` has now:
    /// `MXB_GRIP_DIR='C:\...\bikes\KTM250' cargo test -p mxb-app-core gripliner -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn real_bike_from_env() {
        let dir = PathBuf::from(std::env::var("MXB_GRIP_DIR").expect("MXB_GRIP_DIR"));
        let bike = std::env::var("MXB_GRIP_BIKE_DIR").map(PathBuf::from).unwrap_or_else(|_| dir.clone());
        let found = auto_align(&dir.join("gfx.cfg"), &bike);
        println!("{}", serde_json::to_string_pretty(&found).unwrap());
        let (text, _) = crate::gfxedit::decode(&std::fs::read(dir.join("gfx.cfg")).unwrap());
        for (k, v) in crate::gfxedit::read_fields(&text).iter().filter(|(k, _)| k.contains("grip/pos")) {
            println!("{k} = {v}");
        }
    }
}

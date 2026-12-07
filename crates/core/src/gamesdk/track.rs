//! FrostMod's track block (`frostmod/src/gamefeed.h`, `TrackBlock`): the game's
//! `TrackCenterline` segments, walked into a line of points so an extension has the whole track
//! the moment the rider joins, with no lap to record first.

use serde::Serialize;

/// Must match `frostmod::gamefeed::kTrackVersion`.
pub const VERSION: u32 = 1;
/// Must match `frostmod::gamefeed::kTrackMappingName`.
pub const MAPPING_NAME: &[u8] = b"Local\\FrostModTrack\0";
const MAX_SEGMENTS: usize = 4096;
const SEGMENT_SIZE: usize = 28;
const O_SEGMENTS: usize = 32;
/// The whole block, as `sizeof(frostmod::gamefeed::TrackBlock)`.
pub const BLOCK_BYTES: usize = O_SEGMENTS + MAX_SEGMENTS * SEGMENT_SIZE;
/// Metres between points.
pub const STEP_M: f32 = 2.0;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Track {
    /// Centreline length in metres.
    pub length: f32,
    /// World [x, z] every [`STEP_M`] along the centreline, from the start/finish line, so point
    /// `i` is at lap progress `i * STEP_M / length`.
    pub points: Vec<[f32; 2]>,
}

fn f32_at(b: &[u8], at: usize) -> f32 {
    f32::from_le_bytes(b[at..at + 4].try_into().unwrap())
}

/// The track in a byte copy of the block, or None when there is none (no event, another version).
pub fn parse(b: &[u8]) -> Option<Track> {
    if b.len() < BLOCK_BYTES || u32::from_le_bytes(b[0..4].try_into().unwrap()) != VERSION {
        return None;
    }
    let count = u32::from_le_bytes(b[12..16].try_into().unwrap()) as usize;
    if count == 0 || count > MAX_SEGMENTS {
        return None;
    }
    // (start of the segment along the centreline, x, z, heading in degrees, radius)
    let mut segs = Vec::with_capacity(count);
    let at = |i: usize, o: usize| f32_at(b, O_SEGMENTS + i * SEGMENT_SIZE + o);
    let (mut x, mut z, mut heading, mut total) = (at(0, 16), at(0, 20), at(0, 12), 0.0f32);
    for i in 0..count {
        let len = at(i, 4);
        let straight = u32::from_le_bytes(b[O_SEGMENTS + i * SEGMENT_SIZE..][..4].try_into().unwrap()) == 0;
        let radius = if straight { 0.0 } else { at(i, 8) };
        if !(len >= 0.0 && radius.is_finite() && x.is_finite() && z.is_finite() && heading.is_finite()) {
            return None;
        }
        segs.push((total, x, z, heading, radius));
        (x, z, heading) = advance(x, z, heading, radius, len);
        total += len;
    }
    if !(total > 0.0) {
        return None;
    }
    let line = f32_at(b, 16);
    let line = if line.is_finite() && line > 0.0 && line <= total { line } else { 0.0 };
    let n = (total / STEP_M) as usize;
    let mut points = Vec::with_capacity(n);
    for k in 0..n {
        let d = (line + k as f32 * STEP_M) % total;
        let i = segs.partition_point(|s| s.0 <= d) - 1;
        let (from, x, z, h, r) = segs[i];
        let (x, z, _) = advance(x, z, h, r, d - from);
        points.push([x, z]);
    }
    Some(Track { length: total, points })
}

/// The SDK's own walk along one segment: heading 0 is north (+z), a positive radius turns right.
fn advance(x: f32, z: f32, heading: f32, radius: f32, d: f32) -> (f32, f32, f32) {
    let h0 = heading.to_radians();
    if radius.abs() < 0.01 {
        return (x + h0.sin() * d, z + h0.cos() * d, heading);
    }
    let th = d / radius;
    (x + radius * (h0.cos() - (h0 + th).cos()), z + radius * ((h0 + th).sin() - h0.sin()), heading + th.to_degrees())
}

/// The track FrostMod has now, None without FrostMod, an event or a layout.
#[cfg(windows)]
pub fn read() -> Option<Track> {
    parse(&super::hub::live::Mapped::open_named(MAPPING_NAME, BLOCK_BYTES)?.bytes()?)
}

#[cfg(not(windows))]
pub fn read() -> Option<Track> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block(segs: &[(u32, f32, f32)], line: f32) -> Vec<u8> {
        let mut b = vec![0u8; BLOCK_BYTES];
        b[0..4].copy_from_slice(&VERSION.to_le_bytes());
        b[12..16].copy_from_slice(&(segs.len() as u32).to_le_bytes());
        b[16..20].copy_from_slice(&line.to_le_bytes());
        for (i, &(kind, len, radius)) in segs.iter().enumerate() {
            let o = O_SEGMENTS + i * SEGMENT_SIZE;
            b[o..o + 4].copy_from_slice(&kind.to_le_bytes());
            b[o + 4..o + 8].copy_from_slice(&len.to_le_bytes());
            b[o + 8..o + 12].copy_from_slice(&radius.to_le_bytes());
        }
        b
    }

    #[test]
    fn walks_a_loop_from_the_start_line() {
        // A 100 m north straight, a right half circle of radius 50, back south, the other half:
        // a closed stadium 200 + 100 pi long, starting at the origin heading north.
        let pi = std::f32::consts::PI;
        let b = block(&[(0, 100.0, 0.0), (1, 50.0 * pi, 50.0), (0, 100.0, 0.0), (1, 50.0 * pi, 50.0)], 100.0);
        let t = parse(&b).unwrap();
        assert!((t.length - (200.0 + 100.0 * pi)).abs() < 0.01);
        assert_eq!(t.points.len(), (t.length / STEP_M) as usize);
        let near = |p: [f32; 2], x: f32, z: f32| (p[0] - x).abs() < 0.05 && (p[1] - z).abs() < 0.05;
        // Point 0 is the start line, 100 m in: the top of the first straight.
        assert!(near(t.points[0], 0.0, 100.0), "{:?}", t.points[0]);
        // 40 points (80 m) into the bend of radius 50, turning right from north.
        let th = 80.0 / 50.0f32;
        assert!(near(t.points[40], 50.0 * (1.0 - th.cos()), 100.0 + 50.0 * th.sin()), "{:?}", t.points[40]);
        // Past the end it wraps onto the first straight.
        let k = ((t.length - 100.0) / STEP_M).ceil() as usize;
        assert!(near(t.points[k], 0.0, 100.0 + k as f32 * STEP_M - t.length), "{:?}", t.points[k]);
    }

    #[test]
    fn refuses_no_track_or_another_version() {
        assert_eq!(parse(&block(&[], 0.0)), None);
        let mut b = block(&[(0, 10.0, 0.0)], 0.0);
        b[0] = 2;
        assert_eq!(parse(&b), None);
    }
}

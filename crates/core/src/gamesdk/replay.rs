//! An MXB Coach recording (`.mxbc`) played back as if it were FrostMod's live feed.
//!
//! For developing against the SDK without the game running: the recorder stores the same raw
//! plugin payloads the feed carries (coachrec.h, others.h), so playing one back exercises the
//! same decoder, engine and fairness rules as a live session. What a recording lacks is
//! synthesised and said to be: the timing screen (from each rider's laps and progress, with
//! approximate gaps), and the race session (from the bike session's index).

use super::feed::{kind, Entry, Feed, Record, RING_SIZE};
use std::collections::HashMap;

mod tag {
    pub const EVENT: u8 = 1;
    pub const SESSION: u8 = 2;
    pub const SAMPLE: u8 = 4;
    pub const LAP: u8 = 5;
    pub const SPLIT: u8 = 6;
    pub const END: u8 = 9;
    pub const ENTRY: u8 = 12;
    pub const POSITIONS: u8 = 13;
    pub const RACE_LAP: u8 = 14;
    pub const RACE_SPLIT: u8 = 15;
}

struct Rec {
    t: f32,
    tag: u8,
    p: Vec<u8>,
}

#[derive(Default, Clone, Copy)]
struct Standing {
    laps: i32,
    best_ms: i32,
    best_lap: i32,
    progress: f32,
}

pub struct Replay {
    recs: Vec<Rec>,
    next: usize,
    clock: f32,
    serial: u32,
    feed: Feed,
    standing: HashMap<i32, Standing>,
    session: i32,
}

fn rd_f(p: &[u8], at: usize) -> f32 {
    p.get(at..at + 4).map(|s| f32::from_le_bytes([s[0], s[1], s[2], s[3]])).unwrap_or(0.0)
}
fn rd_i(p: &[u8], at: usize) -> i32 {
    p.get(at..at + 4).map(|s| i32::from_le_bytes([s[0], s[1], s[2], s[3]])).unwrap_or(0)
}
fn rd_u16(p: &[u8], at: usize) -> usize {
    p.get(at..at + 2).map(|s| u16::from_le_bytes([s[0], s[1]]) as usize).unwrap_or(0)
}
fn put_i(b: &mut [u8], at: usize, v: i32) {
    b[at..at + 4].copy_from_slice(&v.to_le_bytes());
}
fn put_f(b: &mut [u8], at: usize, v: f32) {
    b[at..at + 4].copy_from_slice(&v.to_le_bytes());
}
fn put_s(b: &mut [u8], at: usize, len: usize, s: &[u8]) {
    let s = &s[..s.iter().position(|&c| c == 0).unwrap_or(s.len())];
    let n = s.len().min(len - 1);
    b[at..at + n].copy_from_slice(&s[..n]);
}

impl Replay {
    /// Parse a whole recording. Fails on anything that is not one.
    pub fn open(bytes: &[u8]) -> Result<Replay, String> {
        if bytes.len() < 8 || &bytes[..4] != b"MXBC" {
            return Err("not an MXB Coach recording".into());
        }
        let mut recs = Vec::new();
        let mut t = 0.0f32;
        let mut at = 8;
        while at + 8 <= bytes.len() {
            let tg = bytes[at];
            let len = rd_i(bytes, at + 4) as u32 as usize;
            let Some(p) = bytes.get(at + 8..at + 8 + len) else { break };
            at += 8 + len;
            if matches!(tg, tag::SAMPLE | tag::POSITIONS | tag::RACE_LAP | tag::RACE_SPLIT) {
                t = rd_f(p, 0);
            }
            recs.push(Rec { t, tag: tg, p: p.to_vec() });
        }
        if !recs.iter().any(|r| r.tag == tag::SAMPLE) {
            return Err("the recording has no telemetry".into());
        }
        let clock = recs.iter().find(|r| r.tag == tag::SAMPLE).map(|r| r.t).unwrap_or(0.0);
        let mut r = Replay {
            recs,
            next: 0,
            clock,
            serial: 0,
            feed: Feed { game: 1, data_version: 8, ..Default::default() },
            standing: HashMap::new(),
            session: 0,
        };
        r.advance(0.0);
        Ok(r)
    }

    pub fn feed(&self) -> &Feed {
        &self.feed
    }

    /// Move the playback clock on by `dt` seconds of track time, looping at the end.
    pub fn advance(&mut self, dt: f32) -> &Feed {
        self.clock += dt.max(0.0);
        while let Some(r) = self.recs.get(self.next) {
            if r.t > self.clock {
                break;
            }
            let (tg, p) = (r.tag, r.p.clone());
            self.next += 1;
            self.apply(tg, &p);
        }
        if self.next >= self.recs.len() {
            // From the top, as a new event.
            self.ring(kind::RUN_DEINIT, &[]);
            self.ring(kind::EVENT_DEINIT, &[]);
            let serial = self.serial;
            let ring = std::mem::take(&mut self.feed.ring);
            self.feed = Feed { game: 1, data_version: 8, ring, ..Default::default() };
            self.serial = serial;
            self.standing.clear();
            self.next = 0;
            self.clock = self.recs.iter().find(|r| r.tag == tag::SAMPLE).map(|r| r.t).unwrap_or(0.0);
        }
        self.feed.ring_head = self.serial;
        &self.feed
    }

    fn ring(&mut self, k: u32, data: &[u8]) {
        self.serial += 1;
        self.feed.ring.push(Record { serial: self.serial, kind: k, data: data[..data.len().min(52)].to_vec() });
        if self.feed.ring.len() > RING_SIZE {
            let drop = self.feed.ring.len() - RING_SIZE;
            self.feed.ring.drain(..drop);
        }
        self.feed.ring_head = self.serial;
    }

    fn apply(&mut self, tg: u8, p: &[u8]) {
        match tg {
            tag::EVENT => {
                self.feed.event = p.to_vec();
                self.feed.entries.clear();
                self.feed.class_entries.clear();
                self.feed.positions.clear();
                self.ring(kind::EVENT_INIT, &[]);
            }
            tag::SESSION => {
                self.feed.run = p.to_vec();
                self.session = rd_i(p, 0);
                let mut rs = vec![0u8; 16];
                put_i(&mut rs, 0, self.session);
                put_i(&mut rs, 4, 16);
                self.feed.race_session = rs.clone();
                self.ring(kind::RACE_SESSION, &rs);
                self.ring(kind::RUN_INIT, &[]);
            }
            tag::SAMPLE => {
                self.feed.telemetry_time = rd_f(p, 0);
                self.feed.telemetry_pos = rd_f(p, 4);
                self.feed.telemetry = p.get(8..).unwrap_or(&[]).to_vec();
                self.feed.telemetry_tick = self.feed.telemetry_tick.wrapping_add(1);
            }
            tag::LAP => self.ring(kind::RUN_LAP, p),
            tag::SPLIT => self.ring(kind::RUN_SPLIT, p),
            tag::END => {
                self.feed.run.clear();
                self.feed.telemetry.clear();
                self.ring(kind::RUN_DEINIT, &[]);
            }
            tag::ENTRY => {
                let num = rd_i(p, 0);
                let riding = p.get(4).copied().unwrap_or(0) != 0;
                let mut e = vec![0u8; 416];
                put_i(&mut e, 0, num);
                put_s(&mut e, 4, 100, p.get(8..72).unwrap_or(&[]));
                put_s(&mut e, 104, 100, p.get(72..112).unwrap_or(&[]));
                put_s(&mut e, 204, 100, p.get(72..112).unwrap_or(&[]));
                put_s(&mut e, 304, 100, p.get(112..152).unwrap_or(&[]));
                match self.feed.entries.iter_mut().find(|x| x.num == num) {
                    Some(x) => {
                        x.active = riding;
                        x.data = e;
                    }
                    None => self.feed.entries.push(Entry { num, active: riding, data: e }),
                }
                let k = if riding { kind::RACE_ADD_ENTRY } else { kind::RACE_REMOVE_ENTRY };
                self.ring(k, &num.to_le_bytes());
            }
            tag::POSITIONS => {
                let (count, stride) = (rd_u16(p, 4), rd_u16(p, 6));
                if stride < 20 {
                    return;
                }
                self.feed.positions = (0..count)
                    .map(|i| 8 + i * stride)
                    .take_while(|&at| at + 20 <= p.len())
                    .map(|at| {
                        let num = rd_u16(p, at) as i32;
                        let crashed = p[at + 2] & 1 != 0;
                        let progress = rd_f(p, at + 4);
                        self.standing.entry(num).or_default().progress = progress;
                        let mut b = vec![0u8; 28];
                        put_i(&mut b, 0, num);
                        put_f(&mut b, 4, rd_f(p, at + 8));
                        put_f(&mut b, 8, rd_f(p, at + 12));
                        put_f(&mut b, 12, rd_f(p, at + 16));
                        put_f(&mut b, 20, progress);
                        put_i(&mut b, 24, crashed as i32);
                        b
                    })
                    .collect();
                self.feed.position_tick = self.feed.position_tick.wrapping_add(1);
                self.classify();
            }
            tag::RACE_LAP => {
                let l = p.get(4..).unwrap_or(&[]);
                let (num, lap, invalid, time) = (rd_i(l, 4), rd_i(l, 8), rd_i(l, 12) != 0, rd_i(l, 16));
                let s = self.standing.entry(num).or_default();
                s.laps = s.laps.max(lap + 1);
                if !invalid && time > 0 && (s.best_ms == 0 || time < s.best_ms) {
                    s.best_ms = time;
                    s.best_lap = lap;
                }
                self.ring(kind::RACE_LAP, l);
            }
            tag::RACE_SPLIT => self.ring(kind::RACE_SPLIT, p.get(4..).unwrap_or(&[])),
            _ => {}
        }
    }

    /// The timing screen a recording does not carry: laps done, then progress round the lap.
    /// Everyone on track counts, whatever their entry says: the recorder lists the player's own
    /// entry as not riding.
    fn classify(&mut self) {
        let on_track: Vec<i32> = self.feed.positions.iter().map(|p| rd_i(p, 0)).collect();
        for e in self.feed.entries.iter_mut().filter(|e| on_track.contains(&e.num)) {
            e.active = true;
        }
        let mut rows: Vec<(i32, Standing)> = self
            .feed
            .entries
            .iter()
            .filter(|e| e.active)
            .map(|e| (e.num, self.standing.get(&e.num).copied().unwrap_or_default()))
            .collect();
        let score = |s: &Standing| s.laps as f32 + s.progress.clamp(0.0, 1.0);
        rows.sort_by(|a, b| score(&b.1).total_cmp(&score(&a.1)));
        let lap_ms = rows.first().map(|r| r.1.best_ms).filter(|ms| *ms > 0).unwrap_or(90_000) as f32;
        let lead = rows.first().map(|r| score(&r.1)).unwrap_or(0.0);
        self.feed.class_entries = rows
            .iter()
            .map(|(num, s)| {
                let mut b = vec![0u8; 36];
                put_i(&mut b, 0, *num);
                put_i(&mut b, 8, s.best_ms);
                put_i(&mut b, 12, s.best_lap);
                put_i(&mut b, 16, s.laps);
                let behind = lead - score(s);
                put_i(&mut b, 20, (behind.fract() * lap_ms) as i32);
                put_i(&mut b, 24, behind.trunc() as i32);
                b
            })
            .collect();
        let mut hdr = vec![0u8; 16];
        put_i(&mut hdr, 0, self.session);
        put_i(&mut hdr, 4, 16);
        put_i(&mut hdr, 8, (self.clock * 1000.0) as i32);
        put_i(&mut hdr, 12, rows.len() as i32);
        self.feed.class_header = hdr;
        self.feed.class_tick = self.feed.class_tick.wrapping_add(1);
    }
}

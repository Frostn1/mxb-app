//! The MX Bikes Game SDK: live game data for extensions, local tools and AI agents.
//!
//! FrostMod copies what PiBoSo's plugin API hands it into a shared block ([`feed`]); this module
//! turns successive copies of it into one JSON-shaped [`Snapshot`] and a stream of [`GameEvent`]s.
//! Everything a consumer sees comes out of [`Engine::snapshot`] and [`Engine::apply`], and both
//! apply the fairness rules first, so no surface can forget them:
//!
//! - **Read-only.** Nothing in the SDK can send anything to the game. There is no write path.
//! - **Online, other riders are what the timing screen shows.** Name, number, bike, place,
//!   laps, lap times, gaps and penalties. Their position on track, their progress round the lap
//!   and whether they are down are withheld: a tool that knows where everyone is would be a
//!   radar the game does not give the player. Because the live feed has no authoritative offline
//!   flag, unknown, LAN, and replay sessions fail closed and are treated as online.
//! - The player's own telemetry is theirs, online or not.
//!
//! The schema is versioned ([`SCHEMA`]). Fields are only ever added within a version.

pub mod decode;
pub mod display;
pub mod feed;
pub mod hub;
pub mod mcp;
pub mod replay;
pub mod track;

use serde::Serialize;
use std::collections::{BTreeMap, HashMap, VecDeque};

pub const SCHEMA: u32 = 1;
pub const SDK_VERSION: &str = "1.1.0";

/// Capabilities advertised by the version handshake.
pub fn capabilities() -> Vec<&'static str> {
    vec!["state", "events", "laps", "stream", "mcp"]
}

/// How many local laps the engine keeps for `laps` and the AI tools.
const LAP_HISTORY: usize = 100;
/// How many recent events are kept for `events?since=`.
pub const EVENT_HISTORY: usize = 500;
/// A telemetry position within this many metres of a bike's track position is the local rider.
const LOCAL_RADIUS_M: f32 = 3.0;
/// Seconds of telemetry silence after which the rider is treated as off track.
const STALE_TELEMETRY_MS: u64 = 2_000;

// ---------------------------------------------------------------------------------------------
// The public shapes. Mirrored by `packages/game-sdk/src/types.ts`; a test there checks a frame
// produced by this code against them.
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub schema: u32,
    /// Increases with every frame the engine produces.
    pub frame: u64,
    /// Unix milliseconds.
    pub at: u64,
    /// `live` (FrostMod in a running game), `replay` (an MXB Coach recording, for development)
    /// or `none` (no feed: the game is not running, or FrostMod is not installed).
    pub source: &'static str,
    /// Whether the session is online. Online, other riders' track positions are withheld.
    pub online: bool,
    pub session: Option<Session>,
    pub local: Option<Local>,
    /// Everyone in the event, in race order when the game has one.
    pub riders: Vec<Rider>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    pub track_id: String,
    pub track_name: String,
    /// Metres, along the centreline.
    pub track_length: f32,
    /// `testing`, `race`, `straight_rhythm` or `unknown`.
    pub event_type: &'static str,
    /// The reported server name; null when the feed did not provide one.
    pub server: Option<String>,
    /// `waiting`, `practice`, `qualifying`, `warmup`, `race`, or `unknown`. Derived from
    /// `session`, the game's own index, which is passed on too.
    pub phase: &'static str,
    pub session: i32,
    /// The game's session state, raw. 16 is in progress and 32 complete; race states add
    /// further bits (sighting lap, pre-start, start sequence, race over).
    pub state: i32,
    /// Session length in ms, 0 when it runs on laps or has no limit.
    pub length_ms: i32,
    /// Session length in laps, 0 when it runs on time.
    pub laps: i32,
    /// The session clock as the timing screen shows it, ms.
    pub clock_ms: Option<i32>,
    /// `clear`, `cloudy` or `rain`; null until the bike is on track.
    pub weather: Option<&'static str>,
    pub air_temp_c: Option<f32>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Local {
    pub name: String,
    pub race_num: Option<i32>,
    pub bike: Bike,
    pub on_track: bool,
    /// On-track time, seconds.
    pub track_time: f32,
    /// 0..1 round the lap.
    pub lap_progress: f32,
    pub speed_kmh: f32,
    pub rpm: i32,
    /// 0 neutral.
    pub gear: i32,
    /// 0..1.
    pub throttle: f32,
    pub front_brake: f32,
    pub rear_brake: f32,
    /// 0 fully engaged, 1 pulled in.
    pub clutch: f32,
    /// Degrees, negative right.
    pub steer_deg: f32,
    pub suspension: Suspension,
    /// World position, metres; y is up.
    pub position: [f32; 3],
    pub velocity: [f32; 3],
    /// G, chassis frame.
    pub accel_g: [f32; 3],
    pub yaw_deg: f32,
    pub pitch_deg: f32,
    pub roll_deg: f32,
    pub airborne: bool,
    pub crashed: bool,
    pub engine_temp_c: f32,
    pub water_temp_c: f32,
    pub fuel_l: f32,
    pub lap: LapNow,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Bike {
    pub id: String,
    pub name: String,
    pub category: String,
    pub gears: i32,
    pub max_rpm: i32,
    pub limiter_rpm: i32,
    pub shift_rpm: i32,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Suspension {
    /// Compression, 0 fully extended to 1 bottomed out. Null when the bike's travel is unknown.
    pub front: Option<f32>,
    pub rear: Option<f32>,
    /// Shock length, metres.
    pub front_m: f32,
    pub rear_m: f32,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LapNow {
    /// Laps completed this run.
    pub completed: i32,
    pub last_ms: Option<i32>,
    pub best_ms: Option<i32>,
    /// Split times of the lap in progress, ms from the line.
    pub splits_ms: Vec<i32>,
    /// The lap in progress so far; null until the first line crossing of this run.
    pub current_ms: Option<i32>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Rider {
    pub race_num: i32,
    pub name: String,
    pub bike: String,
    pub category: String,
    /// False once they left the event.
    pub active: bool,
    pub local: bool,
    /// Place in the timing screen, 1 first; null before there is one.
    pub place: Option<i32>,
    pub laps: Option<i32>,
    pub best_lap_ms: Option<i32>,
    pub last_lap_ms: Option<i32>,
    /// Behind the leader. The leader's is 0.
    pub gap_ms: Option<i32>,
    pub gap_laps: Option<i32>,
    pub penalty_ms: Option<i32>,
    /// The game's rider state, raw (retired, disqualified...).
    pub status: Option<i32>,
    /// Withheld online for everyone but the local rider.
    pub track: Option<TrackSpot>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TrackSpot {
    /// 0..1 round the lap.
    pub progress: f32,
    pub position: [f32; 3],
    pub yaw_deg: f32,
    pub crashed: bool,
}

/// Something that happened. `type` says which; the other fields depend on it.
#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct GameEvent {
    /// Increases by one per event, across sessions; consumers resume with `since`.
    pub seq: u64,
    /// Unix milliseconds.
    pub at: u64,
    #[serde(rename = "type")]
    pub kind: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub race_num: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub local: Option<bool>,
    #[serde(flatten)]
    pub data: BTreeMap<&'static str, serde_json::Value>,
}

/// One completed lap of the local rider, with what the telemetry said about it.
#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LapRecord {
    pub lap: i32,
    pub time_ms: i32,
    pub valid: bool,
    /// The game marked it as a personal best.
    pub best: bool,
    pub splits_ms: Vec<i32>,
    pub top_speed_kmh: f32,
    pub avg_speed_kmh: f32,
    /// Seconds with both wheels off the ground.
    pub airtime_s: f32,
    pub crashes: u32,
    pub track: String,
    pub bike: String,
    pub at: u64,
}

// ---------------------------------------------------------------------------------------------
// The engine
// ---------------------------------------------------------------------------------------------

#[derive(Default)]
struct LapAccum {
    top: f32,
    sum: f64,
    n: u32,
    air: f32,
    crashes: u32,
    last_t: Option<f32>,
}

/// Turns feed copies into snapshots and events. One per source.
#[derive(Default)]
pub struct Engine {
    frame: u64,
    seq: u64,
    last_serial: u32,
    source: &'static str,
    event: Option<decode::Event>,
    run: Option<decode::Run>,
    race_session: Option<decode::RaceSession>,
    class_header: Option<decode::ClassHeader>,
    class: Vec<decode::ClassRow>,
    places: Vec<decode::Place>,
    entries: Vec<(decode::Entry, bool)>,
    tele: Option<decode::Telemetry>,
    tele_tick: u32,
    tele_seen_ms: u64,
    /// Track time at the last line crossing, for the running lap clock.
    lap_start_t: Option<f32>,
    on_track: bool,
    local_num: Option<i32>,
    splits: Vec<i32>,
    laps_done: i32,
    last_ms: Option<i32>,
    best_ms: Option<i32>,
    accum: LapAccum,
    laps: VecDeque<LapRecord>,
    rider_last: HashMap<i32, i32>,
    order: Vec<i32>,
    crashed: HashMap<i32, bool>,
    local_crashed: bool,
    holeshot: bool,
    events: VecDeque<GameEvent>,
}

fn phase(session: i32, event_type: i32) -> &'static str {
    if event_type == 1 {
        return "practice";
    }
    // The game's order (mxbserver docs/protocol H10): WAITING, PRACTICE, PRE-QUALIFY,
    // QUALIFYPRACTICE, QUALIFY, WARMUP, RACE1, RACE2.
    match session {
        0 => "waiting",
        1 => "practice",
        2..=4 => "qualifying",
        5 => "warmup",
        6 | 7 => "race",
        _ => "unknown",
    }
}

fn event_type(t: i32) -> &'static str {
    match t {
        1 => "testing",
        2 => "race",
        4 => "straight_rhythm",
        _ => "unknown",
    }
}

fn opt_ms(v: i32) -> Option<i32> {
    (v > 0).then_some(v)
}

impl Engine {
    pub fn new(source: &'static str) -> Self {
        Engine { source, ..Default::default() }
    }

    /// Where frames come from: `live` or `replay`. Shown in every snapshot.
    pub fn set_source(&mut self, source: &'static str) {
        self.source = source;
    }

    pub fn online(&self) -> bool {
        // The feed has no authoritative offline flag. Fail closed: once a session exists,
        // empty/unknown/LAN server names and replayed sessions are treated as online.
        self.event.is_some()
    }

    /// The local rider's completed laps, oldest first.
    pub fn laps(&self) -> Vec<LapRecord> {
        self.laps.iter().cloned().collect()
    }

    /// Events after `since`, oldest first.
    pub fn events_since(&self, since: u64) -> Vec<GameEvent> {
        self.events.iter().filter(|e| e.seq > since).cloned().collect()
    }

    pub fn last_seq(&self) -> u64 {
        self.seq
    }

    /// Nothing to read: the game closed or FrostMod went away. Says so once.
    pub fn idle(&mut self, now_ms: u64) -> Vec<GameEvent> {
        let mut out = Vec::new();
        if self.event.is_some() {
            out.push(self.emit(now_ms, "event_end", None, None, []));
        }
        let (seq, events, laps) = (self.seq, std::mem::take(&mut self.events), std::mem::take(&mut self.laps));
        *self = Engine { source: self.source, frame: self.frame, seq, events, laps, ..Default::default() };
        out
    }

    fn emit<const N: usize>(
        &mut self,
        at: u64,
        kind: &'static str,
        race_num: Option<i32>,
        local: Option<bool>,
        data: [(&'static str, serde_json::Value); N],
    ) -> GameEvent {
        self.seq += 1;
        let ev = GameEvent { seq: self.seq, at, kind, race_num, local, data: data.into_iter().collect() };
        self.events.push_back(ev.clone());
        while self.events.len() > EVENT_HISTORY {
            self.events.pop_front();
        }
        ev
    }

    fn is_local(&self, num: i32) -> bool {
        self.local_num == Some(num)
    }

    fn name_of(&self, num: i32) -> Option<String> {
        self.entries.iter().find(|(e, _)| e.num == num).map(|(e, _)| e.name.clone())
    }

    /// Fold one copy of the feed in. Returns the events it produced, already fair.
    pub fn apply(&mut self, f: &feed::Feed, now_ms: u64) -> Vec<GameEvent> {
        use feed::kind as k;
        let mut out = Vec::new();
        if f.game != 1 {
            return out; // only MX Bikes' layouts are decoded
        }
        // A feed that restarted (the game was restarted) numbers its ring from 1 again.
        if f.ring_head < self.last_serial {
            self.last_serial = 0;
        }

        // Snapshots first, so an event can name what it is about.
        let event = (!f.event.is_empty()).then(|| decode::event(&f.event));
        let event_changed = event != self.event;
        self.event = event;
        self.run = (!f.run.is_empty()).then(|| decode::run(&f.run));
        self.race_session = (!f.race_session.is_empty()).then(|| decode::race_session(&f.race_session));
        self.class_header = (!f.class_header.is_empty()).then(|| decode::class_header(&f.class_header));
        let class: Vec<_> = f.class_entries.iter().map(|e| decode::class_row(e)).collect();
        self.places = f.positions.iter().map(|p| decode::place(p)).collect();
        self.entries = f.entries.iter().map(|e| (decode::entry(&e.data), e.active)).collect();
        if event_changed && self.event.is_none() {
            self.laps_done = 0;
        }

        let new_tele = f.telemetry_tick != self.tele_tick;
        self.tele_tick = f.telemetry_tick;
        if f.telemetry.is_empty() {
            self.tele = None;
        } else if new_tele {
            let t = decode::telemetry(&f.telemetry, f.telemetry_time, f.telemetry_pos);
            if self.tele.is_some_and(|old| t.t < old.t) {
                self.lap_start_t = None; // a new run counts its time from zero again
            }
            self.tele_seen_ms = now_ms;
            self.accumulate(&t);
            self.tele = Some(t);
        }
        if self.tele.is_some() && now_ms.saturating_sub(self.tele_seen_ms) > STALE_TELEMETRY_MS {
            self.tele = None;
        }

        // Who "me" is: the bike whose track position sits on our telemetry position.
        if let Some(t) = &self.tele {
            let near = self
                .places
                .iter()
                .map(|p| (p.num, (p.pos[0] - t.pos[0]).powi(2) + (p.pos[2] - t.pos[2]).powi(2)))
                .filter(|(_, d2)| *d2 < LOCAL_RADIUS_M * LOCAL_RADIUS_M)
                .min_by(|a, b| a.1.total_cmp(&b.1));
            if let Some((num, _)) = near {
                self.local_num = Some(num);
            }
        }

        // The ring: everything that happened since the last copy.
        let fresh: Vec<feed::Record> = f.ring.iter().filter(|r| r.serial > self.last_serial).cloned().collect();
        if let Some(r) = fresh.last() {
            self.last_serial = r.serial;
        }
        for r in fresh {
            match r.kind {
                k::EVENT_INIT => {
                    self.laps_done = 0;
                    self.best_ms = None;
                    self.last_ms = None;
                    self.rider_last.clear();
                    self.order.clear();
                    self.crashed.clear();
                    let (track, server) = self
                        .event
                        .as_ref()
                        .map(|e| (e.track_name.clone(), e.server.clone()))
                        .unwrap_or_default();
                    let server = if server.is_empty() || !self.online() { None } else { Some(server) };
                    out.push(self.emit(now_ms, "event_start", None, None, [
                        ("track", track.into()),
                        ("server", server.into()),
                    ]));
                }
                k::EVENT_DEINIT => out.push(self.emit(now_ms, "event_end", None, None, [])),
                k::RUN_INIT => {
                    self.on_track = true;
                    self.splits.clear();
                    self.lap_start_t = None;
                    self.accum = LapAccum::default();
                    out.push(self.emit(now_ms, "on_track", self.local_num, Some(true), []));
                }
                k::RUN_DEINIT => {
                    self.on_track = false;
                    out.push(self.emit(now_ms, "off_track", self.local_num, Some(true), []));
                }
                k::RUN_LAP => {
                    let (lap, invalid, time_ms, best) = decode::run_lap(&r.data);
                    self.lap_start_t = self.tele.map(|t| t.t);
                    out.push(self.finish_lap(now_ms, lap, !invalid, time_ms, best));
                }
                k::RUN_SPLIT => {
                    let (split, time_ms, diff) = decode::run_split(&r.data);
                    self.splits.push(time_ms);
                    out.push(self.emit(now_ms, "split", self.local_num, Some(true), [
                        ("split", split.into()),
                        ("timeMs", time_ms.into()),
                        ("bestDiffMs", diff.into()),
                    ]));
                }
                k::RACE_ADD_ENTRY | k::RACE_REMOVE_ENTRY => {
                    let num = decode::Bytes(&r.data).i(0);
                    let join = r.kind == k::RACE_ADD_ENTRY;
                    let name = self.name_of(num);
                    let local = self.is_local(num);
                    out.push(self.emit(
                        now_ms,
                        if join { "rider_join" } else { "rider_leave" },
                        Some(num),
                        Some(local),
                        [("name", name.into())],
                    ));
                }
                k::RACE_SESSION => {
                    let s = decode::race_session(&r.data);
                    self.holeshot = false;
                    self.order.clear();
                    let et = self.event.as_ref().map(|e| e.event_type).unwrap_or(2);
                    out.push(self.emit(now_ms, "session_start", None, None, [
                        ("phase", phase(s.session, et).into()),
                        ("session", s.session.into()),
                    ]));
                }
                k::RACE_SESSION_STATE => {
                    let b = decode::Bytes(&r.data);
                    let (session, state) = (b.i(0), b.i(4));
                    out.push(self.emit(now_ms, "session_state", None, None, [
                        ("session", session.into()),
                        ("state", state.into()),
                    ]));
                    if state & 0x20 != 0 {
                        out.push(self.emit(now_ms, "session_end", None, None, [("session", session.into())]));
                    }
                }
                k::RACE_LAP => {
                    let l = decode::race_lap(&r.data);
                    if l.time_ms > 0 {
                        self.rider_last.insert(l.num, l.time_ms);
                    }
                    // The local rider's own lap arrives as RUN_LAP with the telemetry stats.
                    if !self.is_local(l.num) {
                        out.push(self.emit(now_ms, "lap", Some(l.num), Some(false), [
                            ("lap", (l.lap + 1).into()),
                            ("timeMs", l.time_ms.into()),
                            ("valid", (!l.invalid).into()),
                            ("best", (l.best > 0).into()),
                            ("overallBest", (l.best == 2).into()),
                        ]));
                    }
                }
                k::RACE_SPLIT => {
                    let (_, num, lap, split, time_ms) = decode::race_split(&r.data);
                    // The holeshot never reaches plugins (mxbserver H-session-and-timing: its
                    // dispatch entry is empty), so it is derived: who leads the timing screen at
                    // the first split of a race.
                    if !self.holeshot && self.phase_now() == "race" && lap == 0 && split == 0 {
                        self.holeshot = true;
                        let leader = class.first().map(|c| c.num).unwrap_or(num);
                        let local = self.is_local(leader);
                        let name = self.name_of(leader);
                        out.push(self.emit(now_ms, "holeshot", Some(leader), Some(local), [
                            ("name", name.into()),
                            ("derived", true.into()),
                        ]));
                    }
                    if !self.is_local(num) {
                        out.push(self.emit(now_ms, "split", Some(num), Some(false), [
                            ("split", split.into()),
                            ("timeMs", time_ms.into()),
                        ]));
                    }
                }
                k::RACE_COMMUNICATION => {
                    let c = decode::communication(&r.data);
                    let what = match (c.kind, c.status) {
                        (1, 4) => "disqualified",
                        (1, _) => "retired",
                        (2, _) => "penalty",
                        _ => "notice",
                    };
                    let penalty = match c.penalty {
                        1 => Some("jump_start"),
                        2 => Some("cutting"),
                        _ => None,
                    };
                    let local = self.is_local(c.num);
                    out.push(self.emit(now_ms, "communication", Some(c.num), Some(local), [
                        ("what", what.into()),
                        ("penalty", penalty.into()),
                        ("seconds", (c.kind == 2).then_some(c.seconds).into()),
                    ]));
                }
                _ => {}
            }
        }

        // Derived from snapshot changes: crashes, and places gained in a race.
        if let Some(t) = self.tele {
            if t.crashed != self.local_crashed {
                self.local_crashed = t.crashed;
                if t.crashed {
                    self.accum.crashes += 1;
                }
                out.push(self.emit(now_ms, if t.crashed { "crash" } else { "recover" }, self.local_num, Some(true), []));
            }
        }
        let online = self.online();
        let places = self.places.clone();
        for p in &places {
            if self.is_local(p.num) {
                continue;
            }
            let was = self.crashed.insert(p.num, p.crashed).unwrap_or(false);
            // Online, another rider going down anywhere on track is not something the game tells
            // the player, so it is not an event either.
            if p.crashed && !was && !online {
                out.push(self.emit(now_ms, "crash", Some(p.num), Some(false), []));
            }
        }
        if !class.is_empty() {
            let order: Vec<i32> = class.iter().map(|c| c.num).collect();
            if self.phase_now() == "race" && !self.order.is_empty() && order != self.order {
                for (i, c) in class.iter().enumerate() {
                    let Some(before) = self.order.iter().position(|n| *n == c.num) else { continue };
                    if i < before && c.laps > 0 {
                        let passed: Vec<i32> =
                            self.order[i..before].iter().copied().filter(|n| *n != c.num).collect();
                        let local = self.is_local(c.num);
                        out.push(self.emit(now_ms, "overtake", Some(c.num), Some(local), [
                            ("place", (i as i32 + 1).into()),
                            ("passed", passed.into()),
                        ]));
                    }
                }
            }
            self.order = order;
        }
        self.class = class;
        out
    }

    fn phase_now(&self) -> &'static str {
        let et = self.event.as_ref().map(|e| e.event_type).unwrap_or(0);
        match (&self.race_session, &self.class_header) {
            (Some(s), _) => phase(s.session, et),
            (None, Some(h)) => phase(h.session, et),
            _ if et == 1 => "practice",
            _ => "unknown",
        }
    }

    fn accumulate(&mut self, t: &decode::Telemetry) {
        let a = &mut self.accum;
        let kmh = t.speed * 3.6;
        a.top = a.top.max(kmh);
        a.sum += kmh as f64;
        a.n += 1;
        if let Some(prev) = a.last_t {
            let dt = t.t - prev;
            if t.airborne() && dt > 0.0 && dt < 0.5 {
                a.air += dt;
            }
        }
        a.last_t = Some(t.t);
    }

    fn finish_lap(&mut self, now_ms: u64, lap: i32, valid: bool, time_ms: i32, best: bool) -> GameEvent {
        let a = std::mem::take(&mut self.accum);
        let (track, bike) =
            self.event.as_ref().map(|e| (e.track_name.clone(), e.bike_name.clone())).unwrap_or_default();
        let rec = LapRecord {
            lap: lap + 1,
            time_ms,
            valid,
            best,
            splits_ms: std::mem::take(&mut self.splits),
            top_speed_kmh: a.top,
            avg_speed_kmh: if a.n > 0 { (a.sum / a.n as f64) as f32 } else { 0.0 },
            airtime_s: a.air,
            crashes: a.crashes,
            track,
            bike,
            at: now_ms,
        };
        self.accum.last_t = a.last_t;
        // The game's own lap number, not a count of the laps we saw: joining mid-stint, or a
        // lap the feed started after, would otherwise put us behind the timing screen.
        self.laps_done = self.laps_done.max(lap + 1);
        if time_ms > 0 {
            self.last_ms = Some(time_ms);
            if valid && self.best_ms.is_none_or(|b| time_ms < b) {
                self.best_ms = Some(time_ms);
            }
        }
        self.laps.push_back(rec.clone());
        while self.laps.len() > LAP_HISTORY {
            self.laps.pop_front();
        }
        let local_num = self.local_num;
        self.emit(now_ms, "lap", local_num, Some(true), [
            ("lap", rec.lap.into()),
            ("timeMs", time_ms.into()),
            ("valid", valid.into()),
            ("best", best.into()),
            ("splitsMs", rec.splits_ms.clone().into()),
            ("topSpeedKmh", rec.top_speed_kmh.into()),
            ("avgSpeedKmh", rec.avg_speed_kmh.into()),
        ])
    }

    /// The current state, with the fairness rules applied.
    pub fn snapshot(&mut self, now_ms: u64) -> Snapshot {
        self.frame += 1;
        let online = self.online();
        let et = self.event.as_ref().map(|e| e.event_type).unwrap_or(0);
        let session = self.event.as_ref().map(|e| {
            let rs = self.race_session;
            let hdr = self.class_header;
            Session {
                track_id: e.track_id.clone(),
                track_name: e.track_name.clone(),
                track_length: e.track_length,
                event_type: event_type(e.event_type),
                server: (!e.server.is_empty()).then(|| e.server.clone()),
                phase: self.phase_now(),
                session: rs.map(|s| s.session).or(hdr.map(|h| h.session)).unwrap_or(0),
                state: hdr.map(|h| h.state).or(rs.map(|s| s.state)).unwrap_or(0),
                length_ms: rs.map(|s| s.length_ms).unwrap_or(0),
                laps: rs.map(|s| s.laps).unwrap_or(0),
                clock_ms: hdr.map(|h| h.time_ms),
                weather: self.run.as_ref().map(|r| match r.conditions {
                    0 => "clear",
                    1 => "cloudy",
                    _ => "rain",
                }),
                air_temp_c: self.run.as_ref().map(|r| r.air_temp),
            }
        });
        let local = match (&self.event, &self.tele) {
            (Some(e), Some(t)) => Some(Local {
                name: e.rider.clone(),
                race_num: self.local_num,
                bike: Bike {
                    id: e.bike_id.clone(),
                    name: e.bike_name.clone(),
                    category: e.category.clone(),
                    gears: e.gears,
                    max_rpm: e.max_rpm,
                    limiter_rpm: e.limiter,
                    shift_rpm: e.shift_rpm,
                },
                on_track: true,
                track_time: t.t,
                lap_progress: t.lap_pos.clamp(0.0, 1.0),
                speed_kmh: t.speed * 3.6,
                rpm: t.rpm,
                gear: t.gear,
                throttle: t.throttle,
                front_brake: t.front_brake,
                rear_brake: t.rear_brake,
                clutch: t.clutch,
                steer_deg: t.steer,
                suspension: Suspension {
                    front: (e.susp_max[0] > 0.0).then(|| (1.0 - t.susp[0] / e.susp_max[0]).clamp(0.0, 1.0)),
                    rear: (e.susp_max[1] > 0.0).then(|| (1.0 - t.susp[1] / e.susp_max[1]).clamp(0.0, 1.0)),
                    front_m: t.susp[0],
                    rear_m: t.susp[1],
                },
                position: t.pos,
                velocity: t.vel,
                accel_g: t.acc,
                yaw_deg: t.yaw,
                pitch_deg: t.pitch,
                roll_deg: t.roll,
                airborne: t.airborne(),
                crashed: t.crashed,
                engine_temp_c: t.engine_temp,
                water_temp_c: t.water_temp,
                fuel_l: t.fuel,
                lap: LapNow {
                    completed: self.laps_done,
                    last_ms: self.last_ms,
                    best_ms: self.best_ms,
                    splits_ms: self.splits.clone(),
                    current_ms: self.lap_start_t.map(|s| ((t.t - s).max(0.0) * 1000.0) as i32),
                },
            }),
            _ => None,
        };
        let _ = et;
        let mut riders: Vec<Rider> = Vec::new();
        let mut seen = std::collections::HashSet::new();
        let row = |num: i32, place: Option<i32>, c: Option<&decode::ClassRow>| -> Rider {
            let entry = self.entries.iter().find(|(e, _)| e.num == num);
            let local = self.is_local(num);
            let track = self.places.iter().find(|p| p.num == num).and_then(|p| {
                (local || !online).then(|| TrackSpot {
                    progress: p.track_pos.clamp(0.0, 1.0),
                    position: p.pos,
                    yaw_deg: p.yaw,
                    crashed: p.crashed,
                })
            });
            Rider {
                race_num: num,
                name: entry.map(|(e, _)| e.name.clone()).unwrap_or_default(),
                bike: entry.map(|(e, _)| e.bike.clone()).unwrap_or_default(),
                category: entry.map(|(e, _)| e.category.clone()).unwrap_or_default(),
                active: entry.map(|(_, a)| *a).unwrap_or(true),
                local,
                place,
                laps: c.map(|c| c.laps),
                best_lap_ms: c.and_then(|c| opt_ms(c.best_ms)),
                last_lap_ms: self.rider_last.get(&num).copied(),
                gap_ms: c.map(|c| c.gap_ms),
                gap_laps: c.map(|c| c.gap_laps),
                penalty_ms: c.map(|c| c.penalty_ms),
                status: c.map(|c| c.state),
                track,
            }
        };
        for (i, c) in self.class.iter().enumerate() {
            if seen.insert(c.num) {
                riders.push(row(c.num, Some(i as i32 + 1), Some(c)));
            }
        }
        for (e, _) in &self.entries {
            if seen.insert(e.num) {
                riders.push(row(e.num, None, None));
            }
        }
        Snapshot {
            schema: SCHEMA,
            frame: self.frame,
            at: now_ms,
            source: if self.event.is_some() || self.tele.is_some() { self.source } else { "none" },
            online,
            session,
            local,
            riders,
        }
    }
}

#[cfg(test)]
mod tests;

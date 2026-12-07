//! Field reads over the plugin API's raw payloads, with PiBoSo's published MX Bikes layouts
//! (`mxb_api.h`, data version 8). The same offsets MXB Coach decodes its recordings with
//! (`apps/coach/src-tauri/src/telemetry.rs`). A field past the end of a short payload reads as
//! zero rather than failing.

pub(crate) struct Bytes<'a>(pub &'a [u8]);

impl Bytes<'_> {
    fn word(&self, at: usize) -> [u8; 4] {
        self.0.get(at..at + 4).and_then(|s| s.try_into().ok()).unwrap_or([0; 4])
    }
    pub fn f(&self, at: usize) -> f32 {
        let v = f32::from_le_bytes(self.word(at));
        if v.is_finite() { v } else { 0.0 }
    }
    pub fn i(&self, at: usize) -> i32 {
        i32::from_le_bytes(self.word(at))
    }
    pub fn s(&self, at: usize, len: usize) -> String {
        let end = (at + len).min(self.0.len());
        let raw = self.0.get(at..end).unwrap_or(&[]);
        let raw = &raw[..raw.iter().position(|&c| c == 0).unwrap_or(raw.len())];
        String::from_utf8_lossy(raw).trim().to_string()
    }
}

/// `SPluginsBikeEvent_t` (EventInit). The GUID at 720 is never read: it is the player's own
/// account id and has no business in an overlay.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Event {
    pub rider: String,
    pub bike_id: String,
    pub bike_name: String,
    pub gears: i32,
    pub max_rpm: i32,
    pub limiter: i32,
    pub shift_rpm: i32,
    pub susp_max: [f32; 2],
    pub category: String,
    pub track_id: String,
    pub track_name: String,
    pub track_length: f32,
    /// 1 testing, 2 race, 4 straight rhythm.
    pub event_type: i32,
    /// Empty off-line.
    pub server: String,
}

pub fn event(p: &[u8]) -> Event {
    let b = Bytes(p);
    Event {
        rider: b.s(0, 100),
        bike_id: b.s(100, 100),
        bike_name: b.s(200, 100),
        gears: b.i(300),
        max_rpm: b.i(304),
        limiter: b.i(308),
        shift_rpm: b.i(312),
        susp_max: [b.f(332), b.f(336)],
        category: b.s(344, 100),
        track_id: b.s(444, 100),
        track_name: b.s(544, 100),
        track_length: b.f(644),
        event_type: b.i(648),
        server: b.s(652, 64),
    }
}

/// `SPluginsBikeSession_t` (RunInit).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Run {
    pub session: i32,
    /// 0 clear, 1 cloudy, 2 rain.
    pub conditions: i32,
    pub air_temp: f32,
}

pub fn run(p: &[u8]) -> Run {
    let b = Bytes(p);
    Run { session: b.i(0), conditions: b.i(4), air_temp: b.f(8) }
}

/// `SPluginsBikeData_t` (RunTelemetry), with the time and lap position passed beside it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Telemetry {
    pub t: f32,
    pub lap_pos: f32,
    pub rpm: i32,
    pub gear: i32,
    pub speed: f32,
    pub pos: [f32; 3],
    pub vel: [f32; 3],
    pub acc: [f32; 3],
    pub yaw: f32,
    pub pitch: f32,
    pub roll: f32,
    pub susp: [f32; 2],
    pub crashed: bool,
    pub steer: f32,
    pub throttle: f32,
    pub front_brake: f32,
    pub rear_brake: f32,
    pub clutch: f32,
    pub wheel_speed: [f32; 2],
    pub wheel_material: [i32; 2],
    pub engine_temp: f32,
    pub water_temp: f32,
    pub fuel: f32,
}

impl Telemetry {
    pub fn airborne(&self) -> bool {
        self.wheel_material[0] == 0 && self.wheel_material[1] == 0
    }
}

pub fn telemetry(p: &[u8], t: f32, lap_pos: f32) -> Telemetry {
    let b = Bytes(p);
    Telemetry {
        t,
        lap_pos,
        rpm: b.i(0),
        engine_temp: b.f(4),
        water_temp: b.f(8),
        gear: b.i(12),
        fuel: b.f(16),
        speed: b.f(20),
        pos: [b.f(24), b.f(28), b.f(32)],
        vel: [b.f(36), b.f(40), b.f(44)],
        acc: [b.f(48), b.f(52), b.f(56)],
        yaw: b.f(96),
        pitch: b.f(100),
        roll: b.f(104),
        susp: [b.f(120), b.f(124)],
        crashed: b.i(136) != 0,
        steer: b.f(140),
        throttle: b.f(144),
        front_brake: b.f(148),
        rear_brake: b.f(152),
        clutch: b.f(156),
        wheel_speed: [b.f(160), b.f(164)],
        wheel_material: [b.i(168), b.i(172)],
    }
}

/// `SPluginsRaceSession_t` head (RaceSession): the fields every build agrees on.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RaceSession {
    pub session: i32,
    pub state: i32,
    pub length_ms: i32,
    pub laps: i32,
}

pub fn race_session(p: &[u8]) -> RaceSession {
    let b = Bytes(p);
    RaceSession { session: b.i(0), state: b.i(4), length_ms: b.i(8), laps: b.i(12) }
}

/// `SPluginsRaceClassification_t`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ClassHeader {
    pub session: i32,
    pub state: i32,
    pub time_ms: i32,
}

pub fn class_header(p: &[u8]) -> ClassHeader {
    let b = Bytes(p);
    ClassHeader { session: b.i(0), state: b.i(4), time_ms: b.i(8) }
}

/// `SPluginsRaceClassificationEntry_t`, MX Bikes (36 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ClassRow {
    pub num: i32,
    pub state: i32,
    pub best_ms: i32,
    pub best_lap: i32,
    pub laps: i32,
    pub gap_ms: i32,
    pub gap_laps: i32,
    pub penalty_ms: i32,
    pub pit: bool,
}

pub fn class_row(p: &[u8]) -> ClassRow {
    let b = Bytes(p);
    ClassRow {
        num: b.i(0),
        state: b.i(4),
        best_ms: b.i(8),
        best_lap: b.i(12),
        laps: b.i(16),
        gap_ms: b.i(20),
        gap_laps: b.i(24),
        penalty_ms: b.i(28),
        pit: b.i(32) != 0,
    }
}

/// `SPluginsRaceTrackPosition_t`, MX Bikes (28 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Place {
    pub num: i32,
    pub pos: [f32; 3],
    pub yaw: f32,
    pub track_pos: f32,
    pub crashed: bool,
}

pub fn place(p: &[u8]) -> Place {
    let b = Bytes(p);
    Place {
        num: b.i(0),
        pos: [b.f(4), b.f(8), b.f(12)],
        yaw: b.f(16),
        track_pos: b.f(20),
        crashed: b.i(24) != 0,
    }
}

/// `SPluginsRaceAddEntry_t`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Entry {
    pub num: i32,
    pub name: String,
    pub bike: String,
    pub bike_short: String,
    pub category: String,
}

pub fn entry(p: &[u8]) -> Entry {
    let b = Bytes(p);
    Entry {
        num: b.i(0),
        name: b.s(4, 100),
        bike: b.s(104, 100),
        bike_short: b.s(204, 100),
        category: b.s(304, 100),
    }
}

/// `SPluginsBikeLap_t` (RunLap).
pub fn run_lap(p: &[u8]) -> (i32, bool, i32, bool) {
    let b = Bytes(p);
    (b.i(0), b.i(4) != 0, b.i(8), b.i(12) != 0)
}

/// `SPluginsBikeSplit_t` (RunSplit): split index, time ms, difference to best ms.
pub fn run_split(p: &[u8]) -> (i32, i32, i32) {
    let b = Bytes(p);
    (b.i(0), b.i(4), b.i(8))
}

/// `SPluginsRaceLap_t`: session, race number, lap, invalid, time, splits, best.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RaceLap {
    pub session: i32,
    pub num: i32,
    pub lap: i32,
    pub invalid: bool,
    pub time_ms: i32,
    pub splits: [i32; 2],
    /// 1 personal best, 2 overall best.
    pub best: i32,
}

pub fn race_lap(p: &[u8]) -> RaceLap {
    let b = Bytes(p);
    RaceLap {
        session: b.i(0),
        num: b.i(4),
        lap: b.i(8),
        invalid: b.i(12) != 0,
        time_ms: b.i(16),
        splits: [b.i(20), b.i(24)],
        best: b.i(28),
    }
}

/// `SPluginsRaceSplit_t`: session, race number, lap, split, time.
pub fn race_split(p: &[u8]) -> (i32, i32, i32, i32, i32) {
    let b = Bytes(p);
    (b.i(0), b.i(4), b.i(8), b.i(12), b.i(16))
}

/// `SPluginsRaceCommunication_t`, as mxbserver's protocol notes (H7) lay it out:
/// session, race number, kind (1 retired/disqualified, 2 penalty), status, reason, penalty,
/// two unknowns, served, seconds.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Communication {
    pub num: i32,
    pub kind: i32,
    pub status: i32,
    pub reason: i32,
    pub penalty: i32,
    pub seconds: i32,
}

pub fn communication(p: &[u8]) -> Communication {
    let b = Bytes(p);
    Communication { num: b.i(4), kind: b.i(8), status: b.i(12), reason: b.i(16), penalty: b.i(20), seconds: b.i(36) }
}

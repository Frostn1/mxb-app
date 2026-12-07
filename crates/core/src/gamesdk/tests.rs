use super::feed::{kind, Entry, Feed, Record};
use super::*;

fn put_i(b: &mut [u8], at: usize, v: i32) {
    b[at..at + 4].copy_from_slice(&v.to_le_bytes());
}
fn put_f(b: &mut [u8], at: usize, v: f32) {
    b[at..at + 4].copy_from_slice(&v.to_le_bytes());
}
fn put_s(b: &mut [u8], at: usize, s: &str) {
    b[at..at + s.len()].copy_from_slice(s.as_bytes());
}

fn event_bytes(server: &str) -> Vec<u8> {
    let mut e = vec![0u8; 820];
    put_s(&mut e, 0, "Frost");
    put_s(&mut e, 200, "KTM 450 SX-F");
    put_i(&mut e, 300, 5);
    put_f(&mut e, 332, 0.31);
    put_f(&mut e, 336, 0.32);
    put_s(&mut e, 344, "MX1");
    put_s(&mut e, 444, "club");
    put_s(&mut e, 544, "MXB Club");
    put_f(&mut e, 644, 1800.0);
    put_i(&mut e, 648, 2);
    put_s(&mut e, 652, server);
    put_s(&mut e, 720, "SECRET-GUID-1234");
    e
}

fn tele_bytes(speed: f32, pos: [f32; 3], crashed: bool) -> Vec<u8> {
    let mut t = vec![0u8; 188];
    put_i(&mut t, 0, 9000);
    put_i(&mut t, 12, 3);
    put_f(&mut t, 20, speed);
    put_f(&mut t, 24, pos[0]);
    put_f(&mut t, 28, pos[1]);
    put_f(&mut t, 32, pos[2]);
    put_f(&mut t, 120, 0.2);
    put_i(&mut t, 136, crashed as i32);
    put_f(&mut t, 144, 0.8);
    put_i(&mut t, 168, 1);
    t
}

fn place(num: i32, x: f32, crashed: bool) -> Vec<u8> {
    let mut b = vec![0u8; 28];
    put_i(&mut b, 0, num);
    put_f(&mut b, 4, x);
    put_f(&mut b, 20, 0.5);
    put_i(&mut b, 24, crashed as i32);
    b
}

fn entry(num: i32, name: &str) -> Entry {
    let mut e = vec![0u8; 416];
    put_i(&mut e, 0, num);
    put_s(&mut e, 4, name);
    Entry { num, active: true, data: e }
}

fn row(num: i32, laps: i32) -> Vec<u8> {
    let mut b = vec![0u8; 36];
    put_i(&mut b, 0, num);
    put_i(&mut b, 16, laps);
    b
}

/// Two riders in a session: me (#12, at x=0) and #7 at x=50.
fn base(server: &str) -> Feed {
    Feed {
        game: 1,
        telemetry_tick: 1,
        telemetry: tele_bytes(20.0, [0.0, 0.0, 0.0], false),
        event: event_bytes(server),
        positions: vec![place(12, 0.0, false), place(7, 50.0, false)],
        entries: vec![entry(12, "Frost"), entry(7, "Other")],
        ..Default::default()
    }
}

fn push(f: &mut Feed, k: u32, data: Vec<u8>) {
    f.ring_head += 1;
    f.ring.push(Record { serial: f.ring_head, kind: k, data });
}

fn lap_events_between_polls() -> (Engine, Feed, Vec<GameEvent>) {
    let mut e = Engine::new("live");
    let mut f = base("");
    push(&mut f, kind::RUN_INIT, vec![]);
    e.apply(&f, 1);
    for (lap, ms) in [(0, 95_000), (1, 93_500)] {
        let mut l = vec![0u8; 16];
        put_i(&mut l, 0, lap);
        put_i(&mut l, 8, ms);
        push(&mut f, kind::RUN_LAP, l);
    }
    let laps = e.apply(&f, 2).into_iter().filter(|ev| ev.kind == "lap").collect();
    (e, f, laps)
}

fn schema_valid(value: &serde_json::Value, schema: &serde_json::Value, root: &serde_json::Value) -> bool {
    if let Some(reference) = schema.get("$ref").and_then(|v| v.as_str()) {
        let target = reference
            .strip_prefix("#/")
            .and_then(|path| path.split('/').try_fold(root, |at, part| at.get(part)));
        return target.is_some_and(|target| schema_valid(value, target, root));
    }
    if let Some(expected) = schema.get("const") {
        if value != expected {
            return false;
        }
    }
    if let Some(values) = schema.get("enum").and_then(|v| v.as_array()) {
        if !values.contains(value) {
            return false;
        }
    }
    if let Some(options) = schema.get("oneOf").and_then(|v| v.as_array()) {
        if options.iter().filter(|option| schema_valid(value, option, root)).count() != 1 {
            return false;
        }
    }
    if let Some(types) = schema.get("type") {
        let matches = |kind: &str| match kind {
            "null" => value.is_null(),
            "boolean" => value.is_boolean(),
            "integer" => value.as_i64().is_some() || value.as_u64().is_some(),
            "number" => value.is_number(),
            "string" => value.is_string(),
            "array" => value.is_array(),
            "object" => value.is_object(),
            _ => false,
        };
        let valid_type = types.as_str().is_some_and(|kind| matches(kind))
            || types
                .as_array()
                .is_some_and(|types| types.iter().filter_map(|v| v.as_str()).any(|kind| matches(kind)));
        if !valid_type {
            return false;
        }
    }
    if let Some(object) = value.as_object() {
        if let Some(required) = schema.get("required").and_then(|v| v.as_array()) {
            if required.iter().filter_map(|v| v.as_str()).any(|key| !object.contains_key(key)) {
                return false;
            }
        }
        if let Some(properties) = schema.get("properties").and_then(|v| v.as_object()) {
            if properties
                .iter()
                .any(|(key, property)| object.get(key).is_some_and(|v| !schema_valid(v, property, root)))
            {
                return false;
            }
        }
    }
    if let Some(array) = value.as_array() {
        if let Some(prefix) = schema.get("prefixItems").and_then(|v| v.as_array()) {
            if array.len() != prefix.len()
                || array.iter().zip(prefix).any(|(item, item_schema)| !schema_valid(item, item_schema, root))
            {
                return false;
            }
        } else if let Some(items) = schema.get("items").filter(|v| v.is_object()) {
            if array.iter().any(|item| !schema_valid(item, items, root)) {
                return false;
            }
        }
    }
    true
}

#[test]
fn online_withholds_other_riders_track_positions() {
    let mut e = Engine::new("live");
    e.apply(&base("Some Server"), 1);
    let s = e.snapshot(1);
    assert!(s.online);
    let me = s.riders.iter().find(|r| r.race_num == 12).unwrap();
    let other = s.riders.iter().find(|r| r.race_num == 7).unwrap();
    assert!(me.local && me.track.is_some(), "my own position is mine");
    assert!(other.track.is_none(), "online, nobody else's position leaves the engine");
    assert_eq!(s.session.as_ref().unwrap().server.as_deref(), Some("Some Server"));

    for source in ["live", "replay"] {
        let mut e = Engine::new(source);
        e.apply(&base(""), 1);
        let s = e.snapshot(1);
        assert!(s.online, "an unknown server must fail closed for {source}");
        assert!(s.riders.iter().filter(|r| !r.local).all(|r| r.track.is_none()));
        assert!(s.session.as_ref().unwrap().server.is_none());
    }
}

#[test]
fn the_guid_never_leaves() {
    let mut e = Engine::new("live");
    e.apply(&base("S"), 1);
    let json = serde_json::to_string(&e.snapshot(1)).unwrap();
    assert!(!json.contains("SECRET-GUID"), "{json}");
}

#[test]
fn other_riders_crashing_is_never_exposed_when_server_is_unknown() {
    for (server, expect) in [("S", 0), ("", 0), ("LAN", 0)] {
        let mut e = Engine::new("live");
        let mut f = base(server);
        e.apply(&f, 1);
        f.positions[1] = place(7, 50.0, true);
        let crashes = e.apply(&f, 2).into_iter().filter(|ev| ev.kind == "crash").count();
        assert_eq!(crashes, expect, "server {server:?}");
    }
}

#[test]
fn my_crash_is_always_mine() {
    let mut e = Engine::new("live");
    let mut f = base("S");
    e.apply(&f, 1);
    f.telemetry = tele_bytes(0.0, [0.0, 0.0, 0.0], true);
    f.telemetry_tick += 1;
    let evs = e.apply(&f, 2);
    assert!(evs.iter().any(|ev| ev.kind == "crash" && ev.local == Some(true) && ev.race_num == Some(12)));
}

#[test]
fn laps_between_polls_all_arrive_with_stats() {
    let (mut e, f, laps) = lap_events_between_polls();
    assert_eq!(laps.len(), 2, "both laps, though they arrived in one poll");
    assert_eq!(e.laps().len(), 2);
    let s = e.snapshot(2);
    let lap = &s.local.unwrap().lap;
    assert_eq!((lap.completed, lap.last_ms, lap.best_ms), (2, Some(93_500), Some(93_500)));
    // The same ring read again produces nothing new.
    assert!(e.apply(&f, 3).iter().all(|ev| ev.kind != "lap"));
}

#[test]
fn public_snapshot_and_lap_events_match_the_schema() {
    let schema: serde_json::Value =
        serde_json::from_str(include_str!("../../../../schema/game-sdk.schema.json")).unwrap();
    let snapshot_schema = &schema["$defs"]["Snapshot"];
    let event_schema = &schema["$defs"]["GameEvent"];

    let mut snapshot_engine = Engine::new("live");
    snapshot_engine.apply(&base("S"), 1);
    let snapshot = serde_json::to_value(snapshot_engine.snapshot(1)).unwrap();
    assert!(schema_valid(&snapshot, snapshot_schema, &schema), "snapshot: {snapshot}");

    let (_, _, events) = lap_events_between_polls();
    for event in events {
        let event = serde_json::to_value(event).unwrap();
        assert!(schema_valid(&event, event_schema, &schema), "event: {event}");
    }
}

#[test]
fn overtakes_and_holeshot_in_a_race() {
    let mut e = Engine::new("live");
    let mut f = base("S");
    let mut rs = vec![0u8; 16];
    put_i(&mut rs, 0, 6);
    f.race_session = rs.clone();
    push(&mut f, kind::RACE_SESSION, rs);
    f.class_entries = vec![row(7, 1), row(12, 1)];
    e.apply(&f, 1);
    let mut split = vec![0u8; 20];
    put_i(&mut split, 4, 7);
    push(&mut f, kind::RACE_SPLIT, split);
    let evs = e.apply(&f, 2);
    let hs = evs.iter().find(|ev| ev.kind == "holeshot").expect("holeshot");
    assert_eq!(hs.race_num, Some(7));
    f.class_entries = vec![row(12, 1), row(7, 1)];
    let evs = e.apply(&f, 3);
    let pass = evs.iter().find(|ev| ev.kind == "overtake").expect("overtake");
    assert_eq!((pass.race_num, pass.local), (Some(12), Some(true)));
    assert_eq!(pass.data["passed"], serde_json::json!([7]));
}

#[test]
fn a_restarted_feed_is_read_from_its_start() {
    let mut e = Engine::new("live");
    let mut f = base("");
    for _ in 0..5 {
        push(&mut f, kind::RUN_START, vec![]);
    }
    e.apply(&f, 1);
    let mut g = base("");
    push(&mut g, kind::EVENT_INIT, vec![]);
    assert!(e.apply(&g, 2).iter().any(|ev| ev.kind == "event_start"));
}

struct Data(Engine);
impl mcp::GameData for Data {
    fn snapshot(&self) -> serde_json::Value {
        serde_json::json!({})
    }
    fn laps(&self) -> Vec<LapRecord> {
        self.0.laps()
    }
    fn events(&self) -> Vec<GameEvent> {
        self.0.events_since(0)
    }
}

#[test]
fn mcp_answers_how_was_my_last_lap() {
    let mut e = Engine::new("live");
    let mut f = base("");
    for (lap, ms) in [(0, 95_000), (1, 96_250)] {
        let mut l = vec![0u8; 16];
        put_i(&mut l, 0, lap);
        put_i(&mut l, 8, ms);
        push(&mut f, kind::RUN_LAP, l);
    }
    e.apply(&f, 1);
    let data = Data(e);
    let init = mcp::handle(&serde_json::json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}), &data, "1");
    assert!(init.unwrap()["result"]["capabilities"]["tools"].is_object());
    assert!(mcp::handle(&serde_json::json!({"jsonrpc":"2.0","method":"notifications/initialized"}), &data, "1").is_none());
    let r = mcp::handle(
        &serde_json::json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"get_last_lap","arguments":{}}}),
        &data,
        "1",
    )
    .unwrap();
    let s = r["result"]["structuredContent"]["summary"].as_str().unwrap();
    assert_eq!(s, "Lap 2 on MXB Club: 1:36.250, +1.250s to your best (1:35.000).");
    let list = mcp::handle(&serde_json::json!({"jsonrpc":"2.0","id":3,"method":"tools/list"}), &data, "1").unwrap();
    assert_eq!(list["result"]["tools"].as_array().unwrap().len(), 5);
    let refused = mcp::handle(
        &serde_json::json!({"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"write_game","arguments":{}}}),
        &data,
        "1",
    )
    .unwrap();
    assert_eq!(refused["error"]["code"], -32602);
}

/// A small recording in the recorder's own format, played back through the engine.
#[test]
fn a_coach_recording_plays_back_as_a_feed() {
    fn rec(out: &mut Vec<u8>, tag: u8, p: &[u8]) {
        out.extend_from_slice(&[tag, 0, 0, 0]);
        out.extend_from_slice(&(p.len() as u32).to_le_bytes());
        out.extend_from_slice(p);
    }
    let mut file = b"MXBC".to_vec();
    file.extend_from_slice(&1u32.to_le_bytes());
    rec(&mut file, 1, &event_bytes("Srv"));
    let mut sess = vec![0u8; 112];
    put_i(&mut sess, 0, 6);
    rec(&mut file, 2, &sess);
    let mut ent = vec![0u8; 152];
    put_i(&mut ent, 0, 12);
    ent[4] = 1;
    put_s(&mut ent, 8, "Frost");
    rec(&mut file, 12, &ent);
    for i in 0..100 {
        let t = i as f32 * 0.02;
        let mut s = vec![0u8; 8];
        put_f(&mut s, 0, t);
        s.extend(tele_bytes(15.0, [0.0, 0.0, 0.0], false));
        rec(&mut file, 4, &s);
        if i % 5 == 0 {
            let mut p = vec![0u8; 8 + 20];
            put_f(&mut p, 0, t);
            p[4] = 1;
            p[6] = 20;
            p[8] = 12;
            p[10] = 2;
            rec(&mut file, 13, &p);
        }
    }
    let mut lap = vec![0u8; 16];
    put_i(&mut lap, 8, 91_000);
    rec(&mut file, 5, &lap);

    let mut r = replay::Replay::open(&file).unwrap();
    let mut e = Engine::new("replay");
    let mut evs = Vec::new();
    for i in 0..60 {
        let f = r.advance(0.05).clone();
        evs.extend(e.apply(&f, i));
    }
    let s = e.snapshot(99);
    assert_eq!(s.source, "replay");
    assert!(s.online, "the recording was on a server");
    assert!((s.local.as_ref().unwrap().speed_kmh - 54.0).abs() < 0.01);
    assert_eq!(s.riders[0].place, Some(1));
    assert!(evs.iter().any(|ev| ev.kind == "lap"), "{evs:?}");
    assert!(evs.iter().any(|ev| ev.kind == "session_start" && ev.data["phase"] == "race"));
}

//! The Game SDK's MCP tools: JSON-RPC in, JSON-RPC out, no transport.
//!
//! MXB App serves this at `POST /mcp` on the local Game SDK endpoint (Streamable HTTP, JSON
//! responses only), and `packages/game-sdk`'s `mxb-game-mcp` bridges it to stdio for clients that
//! only launch processes. Every tool reads; none can change anything, in the app or the game.
//! What the tools return went through the engine's fairness rules like every other surface.

use super::{GameEvent, LapRecord};
use serde_json::{json, Value};

pub const PROTOCOL_VERSION: &str = "2025-06-18";

/// What the tools read. The app's hub implements it over the live engine.
pub trait GameData {
    fn snapshot(&self) -> Value;
    fn laps(&self) -> Vec<LapRecord>;
    fn events(&self) -> Vec<GameEvent>;
}

fn tools() -> Value {
    let none = json!({ "type": "object", "properties": {}, "additionalProperties": false });
    json!([
        {
            "name": "get_game_state",
            "description": "The live MX Bikes state: track, session, the player's speed/gear/rpm/lap, and the timing screen (place, laps, best lap, gap per rider). Online, other riders' track positions are not included.",
            "inputSchema": none,
            "annotations": { "readOnlyHint": true }
        },
        {
            "name": "get_last_lap",
            "description": "The player's most recent completed lap: time, valid or not, splits, top and average speed, airtime and crashes, compared with their best and average lap this session. Use for questions like 'how was my last lap'.",
            "inputSchema": none,
            "annotations": { "readOnlyHint": true }
        },
        {
            "name": "get_session_laps",
            "description": "Every lap the player completed this session (up to the last 100), oldest first, with time, validity, splits and speeds.",
            "inputSchema": {
                "type": "object",
                "properties": { "limit": { "type": "integer", "minimum": 1, "maximum": 100 } },
                "additionalProperties": false
            },
            "annotations": { "readOnlyHint": true }
        },
        {
            "name": "get_standings",
            "description": "The timing screen right now: each rider's place, race number, name, laps, best and last lap, and gap to the leader.",
            "inputSchema": none,
            "annotations": { "readOnlyHint": true }
        },
        {
            "name": "get_recent_events",
            "description": "Recent game events, newest last: laps, splits, crashes, overtakes, holeshot, riders joining or leaving, session start and end, penalties.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "limit": { "type": "integer", "minimum": 1, "maximum": 200 },
                    "type": { "type": "string", "description": "Only events of this type, e.g. lap, crash, overtake." }
                },
                "additionalProperties": false
            },
            "annotations": { "readOnlyHint": true }
        }
    ])
}

fn fmt_ms(ms: i32) -> String {
    if ms <= 0 {
        return "-".into();
    }
    format!("{}:{:02}.{:03}", ms / 60_000, (ms / 1000) % 60, ms % 1000)
}

fn call(name: &str, args: &Value, data: &dyn GameData) -> Result<Value, String> {
    let limit = |max: u64, def: u64| args.get("limit").and_then(Value::as_u64).unwrap_or(def).clamp(1, max) as usize;
    match name {
        "get_game_state" => Ok(data.snapshot()),
        "get_standings" => {
            let s = data.snapshot();
            Ok(json!({ "session": s.get("session"), "riders": s.get("riders") }))
        }
        "get_session_laps" => {
            let laps = data.laps();
            let n = limit(100, 100);
            Ok(json!({ "laps": laps[laps.len().saturating_sub(n)..] }))
        }
        "get_recent_events" => {
            let filter = args.get("type").and_then(Value::as_str);
            let evs: Vec<GameEvent> = data.events().into_iter().filter(|e| filter.is_none_or(|t| e.kind == t)).collect();
            let n = limit(200, 50);
            Ok(json!({ "events": evs[evs.len().saturating_sub(n)..] }))
        }
        "get_last_lap" => {
            let laps = data.laps();
            let Some(last) = laps.last() else {
                return Ok(json!({ "lap": null, "note": "No completed lap yet this session." }));
            };
            let same: Vec<&LapRecord> = laps.iter().filter(|l| l.track == last.track && l.valid && l.time_ms > 0).collect();
            let best = same.iter().map(|l| l.time_ms).min();
            let avg = (!same.is_empty()).then(|| same.iter().map(|l| l.time_ms as i64).sum::<i64>() / same.len() as i64);
            let delta_best = best.map(|b| last.time_ms - b);
            let summary = format!(
                "Lap {} on {}: {}{}{}.",
                last.lap,
                last.track,
                fmt_ms(last.time_ms),
                if last.valid { "" } else { " (invalid)" },
                match delta_best {
                    Some(0) if last.valid => ", your best this session".to_string(),
                    Some(d) => format!(", {:+.3}s to your best ({})", d as f32 / 1000.0, fmt_ms(best.unwrap_or(0))),
                    None => String::new(),
                }
            );
            Ok(json!({
                "summary": summary,
                "lap": last,
                "bestMs": best,
                "averageMs": avg,
                "deltaToBestMs": delta_best,
                "lapsThisSession": laps.len(),
            }))
        }
        other => Err(format!("unknown tool {other}")),
    }
}

/// Answer one JSON-RPC message. `None` for a notification, which gets no reply.
pub fn handle(req: &Value, data: &dyn GameData, version: &str) -> Option<Value> {
    let id = req.get("id").cloned();
    let method = req.get("method").and_then(Value::as_str).unwrap_or("");
    let id = id?; // notifications (initialized, cancelled) need nothing back
    let ok = |result: Value| json!({ "jsonrpc": "2.0", "id": id, "result": result });
    let err = |code: i64, msg: &str| json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": msg } });
    Some(match method {
        "initialize" => ok(json!({
            "protocolVersion": req.pointer("/params/protocolVersion").and_then(Value::as_str).unwrap_or(PROTOCOL_VERSION),
            "capabilities": { "tools": { "listChanged": false } },
            "serverInfo": { "name": "mxb-game", "title": "MX Bikes (MXB App)", "version": version },
            "instructions": "Read-only live data from MX Bikes, through MXB App. Lap times are milliseconds; speeds km/h."
        })),
        "ping" => ok(json!({})),
        "tools/list" => ok(json!({ "tools": tools() })),
        "tools/call" => {
            let name = req.pointer("/params/name").and_then(Value::as_str).unwrap_or("");
            let args = req.pointer("/params/arguments").cloned().unwrap_or(json!({}));
            match call(name, &args, data) {
                Ok(v) => ok(json!({
                    "content": [{ "type": "text", "text": v.to_string() }],
                    "structuredContent": v,
                    "isError": false
                })),
                Err(e) if e.starts_with("unknown tool") => err(-32602, &e),
                Err(e) => ok(json!({ "content": [{ "type": "text", "text": e }], "isError": true })),
            }
        }
        _ => err(-32601, "method not found"),
    })
}

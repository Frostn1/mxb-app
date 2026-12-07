//! FrostMod's Game SDK feed block (`frostmod/src/gamefeed.h`), parsed out of a byte copy.
//!
//! The block holds the plugin API's payloads raw, so this module only splits it into pieces;
//! [`super::decode`] reads the fields. Offsets are pinned by `tests/gamefeed_test.cpp` on the
//! FrostMod side and by the tests below on this one.

/// Must match `frostmod::gamefeed::kVersion`.
pub const VERSION: u32 = 1;
/// Must match `frostmod::gamefeed::kMappingName`.
pub const MAPPING_NAME: &[u8] = b"Local\\FrostModGameFeed\0";

pub const MAX_RIDERS: usize = 64;
pub const RING_SIZE: usize = 256;
const RECORD_SIZE: usize = 64;
const ENTRY_SIZE: usize = 428;

const O_RING_HEAD: usize = 16;
const O_TELE_TICK: usize = 20;
const O_CLASS_TICK: usize = 24;
const O_POS_TICK: usize = 28;
const O_TELE_TIME: usize = 64;
const O_TELE: usize = 72; // len, then 512 bytes
const O_EVENT: usize = 588; // len, then 1024
const O_RUN: usize = 1616; // len, then 512
const O_RACE_EVENT: usize = 2132; // len, then 256
const O_RACE_SESSION: usize = 2392; // len, then 1024
const O_CLASS_HDR: usize = 3420; // len, then 32
const O_CLASS: usize = 3456; // entry size, count, then 64 * 48
const O_POS: usize = 6536; // size, count, then 64 * 32
const O_ENTRIES: usize = 8592; // count, then 64 * 428
const O_RING: usize = 8596 + MAX_RIDERS * ENTRY_SIZE;
/// The whole block, as `sizeof(frostmod::gamefeed::Block)`.
pub const BLOCK_BYTES: usize = O_RING + RING_SIZE * RECORD_SIZE;

/// Ring record kinds (`frostmod::gamefeed::Kind`).
pub mod kind {
    pub const EVENT_INIT: u32 = 1;
    pub const EVENT_DEINIT: u32 = 2;
    pub const RUN_INIT: u32 = 3;
    pub const RUN_DEINIT: u32 = 4;
    pub const RUN_START: u32 = 5;
    pub const RUN_STOP: u32 = 6;
    pub const RUN_LAP: u32 = 7;
    pub const RUN_SPLIT: u32 = 8;
    pub const RACE_EVENT: u32 = 9;
    pub const RACE_DEINIT: u32 = 10;
    pub const RACE_ADD_ENTRY: u32 = 11;
    pub const RACE_REMOVE_ENTRY: u32 = 12;
    pub const RACE_SESSION: u32 = 13;
    pub const RACE_SESSION_STATE: u32 = 14;
    pub const RACE_LAP: u32 = 15;
    pub const RACE_SPLIT: u32 = 16;
    pub const RACE_COMMUNICATION: u32 = 17;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Record {
    pub serial: u32,
    pub kind: u32,
    pub data: Vec<u8>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Entry {
    pub num: i32,
    pub active: bool,
    pub data: Vec<u8>,
}

/// One whole copy of the block, split into its payloads. Also what the replay source builds.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Feed {
    /// 1 MX Bikes, 2 GP Bikes, 3 Kart Racing Pro. Only MX Bikes is decoded.
    pub game: u32,
    pub data_version: u32,
    pub ring_head: u32,
    pub telemetry_tick: u32,
    pub class_tick: u32,
    pub position_tick: u32,
    pub telemetry_time: f32,
    pub telemetry_pos: f32,
    pub telemetry: Vec<u8>,
    pub event: Vec<u8>,
    pub run: Vec<u8>,
    pub race_event: Vec<u8>,
    pub race_session: Vec<u8>,
    pub class_header: Vec<u8>,
    pub class_entries: Vec<Vec<u8>>,
    pub positions: Vec<Vec<u8>>,
    pub entries: Vec<Entry>,
    /// Every record still in the ring, oldest first.
    pub ring: Vec<Record>,
}

fn u32_at(b: &[u8], at: usize) -> u32 {
    b.get(at..at + 4).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]])).unwrap_or(0)
}

fn sized(b: &[u8], len_at: usize, cap: usize) -> Vec<u8> {
    let len = (u32_at(b, len_at) as usize).min(cap);
    b.get(len_at + 4..len_at + 4 + len).map(<[u8]>::to_vec).unwrap_or_default()
}

/// The sequence counter: `None` while a write is in flight (odd).
pub fn sequence(block: &[u8]) -> Option<u32> {
    let seq = u32_at(block, 4);
    (seq & 1 == 0).then_some(seq)
}

/// Split a whole, consistent copy of the block. `None` for a block of another version.
pub fn parse(b: &[u8]) -> Option<Feed> {
    if b.len() < BLOCK_BYTES || u32_at(b, 0) != VERSION {
        return None;
    }
    let array = |at: usize, cap: usize| -> Vec<Vec<u8>> {
        let size = (u32_at(b, at) as usize).min(cap);
        let count = (u32_at(b, at + 4) as usize).min(MAX_RIDERS);
        if size == 0 {
            return Vec::new();
        }
        (0..count).map(|i| b[at + 8 + i * size..at + 8 + (i + 1) * size].to_vec()).collect()
    };
    let entries = (0..(u32_at(b, O_ENTRIES) as usize).min(MAX_RIDERS))
        .map(|i| {
            let at = O_ENTRIES + 4 + i * ENTRY_SIZE;
            let len = (u32_at(b, at + 8) as usize).min(416);
            Entry {
                num: u32_at(b, at) as i32,
                active: u32_at(b, at + 4) != 0,
                data: b[at + 12..at + 12 + len].to_vec(),
            }
        })
        .collect();
    let mut ring: Vec<Record> = (0..RING_SIZE)
        .map(|i| {
            let at = O_RING + i * RECORD_SIZE;
            let len = (u32_at(b, at + 8) as usize).min(52);
            Record { serial: u32_at(b, at), kind: u32_at(b, at + 4), data: b[at + 12..at + 12 + len].to_vec() }
        })
        .filter(|r| r.serial != 0)
        .collect();
    ring.sort_by_key(|r| r.serial);
    Some(Feed {
        game: u32_at(b, 8),
        data_version: u32_at(b, 12),
        ring_head: u32_at(b, O_RING_HEAD),
        telemetry_tick: u32_at(b, O_TELE_TICK),
        class_tick: u32_at(b, O_CLASS_TICK),
        position_tick: u32_at(b, O_POS_TICK),
        telemetry_time: f32::from_bits(u32_at(b, O_TELE_TIME)),
        telemetry_pos: f32::from_bits(u32_at(b, O_TELE_TIME + 4)),
        telemetry: sized(b, O_TELE, 512),
        event: sized(b, O_EVENT, 1024),
        run: sized(b, O_RUN, 512),
        race_event: sized(b, O_RACE_EVENT, 256),
        race_session: sized(b, O_RACE_SESSION, 1024),
        class_header: sized(b, O_CLASS_HDR, 32),
        class_entries: array(O_CLASS, 48),
        positions: array(O_POS, 32),
        entries,
        ring,
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) fn put(b: &mut [u8], at: usize, v: u32) {
        b[at..at + 4].copy_from_slice(&v.to_le_bytes());
    }

    #[test]
    fn block_size_matches_the_cpp_struct() {
        // sizeof(frostmod::gamefeed::Block), pinned in tests/gamefeed_test.cpp.
        assert_eq!(BLOCK_BYTES, 8596 + 64 * 428 + 256 * 64);
    }

    #[test]
    fn parses_snapshots_entries_and_ring() {
        let mut b = vec![0u8; BLOCK_BYTES];
        put(&mut b, 0, VERSION);
        put(&mut b, 8, 1);
        put(&mut b, O_RING_HEAD, 2);
        put(&mut b, O_TELE, 8);
        put(&mut b, O_TELE + 4, 6000); // rpm
        put(&mut b, O_CLASS, 36);
        put(&mut b, O_CLASS + 4, 2);
        put(&mut b, O_CLASS + 8 + 36, 7); // second row's race number
        put(&mut b, O_ENTRIES, 1);
        put(&mut b, O_ENTRIES + 4, 12);
        put(&mut b, O_ENTRIES + 8, 1);
        put(&mut b, O_ENTRIES + 12, 416);
        // ring slots 1 and 2
        for (serial, k) in [(1u32, kind::RUN_START), (2, kind::RACE_LAP)] {
            let at = O_RING + serial as usize * RECORD_SIZE;
            put(&mut b, at, serial);
            put(&mut b, at + 4, k);
            put(&mut b, at + 8, 4);
        }
        let f = parse(&b).expect("parses");
        assert_eq!(f.telemetry.len(), 8);
        assert_eq!(u32_at(&f.telemetry, 0), 6000);
        assert_eq!(f.class_entries.len(), 2);
        assert_eq!(u32_at(&f.class_entries[1], 0), 7);
        assert_eq!(f.entries, vec![Entry { num: 12, active: true, data: vec![0; 416] }]);
        assert_eq!(f.ring.iter().map(|r| r.kind).collect::<Vec<_>>(), vec![kind::RUN_START, kind::RACE_LAP]);
    }

    #[test]
    fn refuses_another_version_and_odd_sequence() {
        let mut b = vec![0u8; BLOCK_BYTES];
        put(&mut b, 0, VERSION + 1);
        assert!(parse(&b).is_none());
        put(&mut b, 4, 3);
        assert_eq!(sequence(&b), None);
        put(&mut b, 4, 4);
        assert_eq!(sequence(&b), Some(4));
    }
}

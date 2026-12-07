//! Display channels: pictures extensions draw for `frost_custom1`..`8` parts of bike and gear
//! models in the game.
//!
//! An extension with the `display.write` permission calls `mxb.display.draw(channel, canvas)`.
//! The app writes the frame into a shared block (`Local\FrostModDisplays`, this Windows user
//! only), one slot per channel, with a seqlock: the count goes odd, the pixels are copied, the
//! count goes even. The game integration reads the block and puts each frame on every
//! `frost_custom<n>` part with the same number.
//!
//! The other way round, the game counts presses of the display buttons (`]` next, `[` previous)
//! in the header, at bytes 20 and 24: [`presses`] reads them, and the app never writes there.
//!
//! The layout is a wire contract with `src/displayfeed.h` in the game integration's repository:
//! a 32-byte header, then 8 channels of a 32-byte header and 512 x 256 RGBA pixels, rows top first.

pub const MAPPING_NAME: &[u8] = b"Local\\FrostModDisplays\0";
pub const MAGIC: u32 = 0x5053_4446; // "FDSP"
pub const VERSION: u32 = 1;
pub const CHANNELS: u32 = 8;
pub const MAX_W: u32 = 512;
pub const MAX_H: u32 = 256;
const HEADER: usize = 32;
const CHANNEL_HEADER: usize = 32;
pub const FRAME_BYTES: usize = (MAX_W * MAX_H * 4) as usize;
pub const CHANNEL_BYTES: usize = CHANNEL_HEADER + FRAME_BYTES;
pub const BLOCK_BYTES: usize = HEADER + CHANNELS as usize * CHANNEL_BYTES;

/// Where channel `ch` (1..=8) starts in the block.
pub fn channel_offset(ch: u32) -> usize {
    HEADER + (ch as usize - 1) * CHANNEL_BYTES
}

/// The block's header, as the game integration checks it: the five fields before the presses.
pub fn header() -> [u8; 20] {
    let mut h = [0u8; 20];
    for (i, v) in [MAGIC, VERSION, CHANNELS, MAX_W, MAX_H].iter().enumerate() {
        h[i * 4..i * 4 + 4].copy_from_slice(&v.to_le_bytes());
    }
    h
}

/// Why a frame can't go out. The message is what the extension sees.
pub fn check(ch: u32, w: u32, h: u32, len: usize) -> Result<(), String> {
    if !(1..=CHANNELS).contains(&ch) {
        return Err(format!("display channels are 1 to {CHANNELS}"));
    }
    if w == 0 || h == 0 || w > MAX_W || h > MAX_H {
        return Err(format!("a display frame is at most {MAX_W} x {MAX_H}"));
    }
    if len != (w * h * 4) as usize {
        return Err("the pixels don't match the frame's size".into());
    }
    Ok(())
}

/// One frame into channel `ch` of `block` (BLOCK_BYTES long), the seqlock around the copy.
/// The count is read and written with volatile accesses and fenced, so the reader in the game
/// never sees an even count with half a frame behind it.
///
/// # Safety
/// `block` must point at BLOCK_BYTES writable bytes, and this must be the only writer.
pub unsafe fn write_frame(block: *mut u8, ch: u32, w: u32, h: u32, rgba: &[u8], pid: u32, stamp_ms: u64) {
    use std::sync::atomic::{fence, Ordering};
    let head = header();
    std::ptr::copy_nonoverlapping(head.as_ptr(), block, head.len());
    let c = block.add(channel_offset(ch));
    let seq = c as *mut u32;
    let mut s = std::ptr::read_volatile(seq);
    if s & 1 == 1 {
        s += 1; // a writer that stopped half way
    }
    std::ptr::write_volatile(seq, s + 1);
    fence(Ordering::Release);
    std::ptr::write_unaligned(c.add(4) as *mut u32, w);
    std::ptr::write_unaligned(c.add(8) as *mut u32, h);
    std::ptr::write_unaligned(c.add(12) as *mut u32, pid);
    std::ptr::write_unaligned(c.add(16) as *mut u64, stamp_ms);
    std::ptr::copy_nonoverlapping(rgba.as_ptr(), c.add(CHANNEL_HEADER), rgba.len());
    fence(Ordering::Release);
    std::ptr::write_volatile(seq, s + 2);
}

/// How many times the rider has pressed next and previous since the block was made.
///
/// # Safety
/// `block` must point at BLOCK_BYTES readable bytes.
pub unsafe fn presses(block: *const u8) -> [u32; 2] {
    [std::ptr::read_volatile(block.add(20) as *const u32), std::ptr::read_volatile(block.add(24) as *const u32)]
}

/// The rider's cursor and keys on a display, from the game: it hit-tests the cursor against
/// the `frost_custom<n>` parts and writes what it does there into a second block. The game is
/// the only writer. The layout is a wire contract with the game integration: a 16-byte header
/// (magic "FDIN", version, how many events were ever written, slots) and a ring of 256 64-byte
/// slots, event `n` in slot `n % 256` behind its own seqlock, which ends at `2 * (n + 1)`.
pub const INPUT_NAME: &[u8] = b"Local\\FrostModDisplayInput\0";
pub const INPUT_MAGIC: u32 = 0x4E49_4446; // "FDIN"
const INPUT_SLOTS: u32 = 256;
const INPUT_SLOT: usize = 64;
pub const INPUT_BYTES: usize = 16 + INPUT_SLOTS as usize * INPUT_SLOT;

/// One thing the rider did on a display. `u` and `v` (0..1, from the top left) are where on
/// the channel's picture the cursor is, on every kind.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct Input {
    pub channel: u16,
    /// 1 move, 2 button down, 3 button up, 4 wheel, 5 key down, 6 key up, 7 text.
    pub kind: u16,
    pub u: f32,
    pub v: f32,
    /// 0 left, 1 right, 2 middle.
    pub button: u8,
    /// 1 shift, 2 ctrl, 4 alt.
    pub mods: u8,
    /// Windows virtual-key code.
    pub vk: u16,
    /// 120 a notch, positive away from the rider (scroll up).
    pub wheel: i16,
    pub text: String,
}

/// The events written since `last` (the count when this last read), oldest first; `last` moves
/// on to the count. Events the ring has already written over are lost, and so is one being
/// written over as it's read.
///
/// # Safety
/// `block` must point at INPUT_BYTES readable bytes.
pub unsafe fn read_input(block: *const u8, last: &mut u32) -> Vec<Input> {
    use std::sync::atomic::{fence, Ordering};
    let word = |at: usize| std::ptr::read_volatile(block.add(at) as *const u32);
    if word(0) != INPUT_MAGIC {
        return Vec::new();
    }
    let count = word(8);
    fence(Ordering::Acquire);
    let mut out = Vec::new();
    let mut n = if count.wrapping_sub(*last) > INPUT_SLOTS { count.wrapping_sub(INPUT_SLOTS) } else { *last };
    while n != count {
        let at = 16 + (n % INPUT_SLOTS) as usize * INPUT_SLOT;
        let done = n.wrapping_add(1).wrapping_mul(2);
        if word(at) == done {
            let mut s = [0u8; INPUT_SLOT];
            std::ptr::copy_nonoverlapping(block.add(at), s.as_mut_ptr(), INPUT_SLOT);
            fence(Ordering::Acquire);
            if word(at) == done {
                let u16_at = |i: usize| u16::from_le_bytes([s[i], s[i + 1]]);
                let f32_at = |i: usize| f32::from_le_bytes(s[i..i + 4].try_into().unwrap());
                let text = &s[24..];
                out.push(Input {
                    channel: u16_at(4),
                    kind: u16_at(6),
                    u: f32_at(8),
                    v: f32_at(12),
                    button: s[16],
                    mods: s[17],
                    vk: u16_at(18),
                    wheel: u16_at(20) as i16,
                    text: String::from_utf8_lossy(&text[..text.iter().position(|&b| b == 0).unwrap_or(text.len())]).into_owned(),
                });
            }
        }
        n = n.wrapping_add(1);
    }
    *last = count;
    out
}

/// The app's end: the block, created on the first frame and kept for the app's life.
#[cfg(windows)]
pub mod writer {
    use super::*;
    use std::ffi::c_void;
    use std::sync::Mutex;

    extern "system" {
        fn CreateFileMappingA(file: *mut c_void, attrs: *const c_void, protect: u32, hi: u32, lo: u32, name: *const u8) -> *mut c_void;
        fn MapViewOfFile(m: *mut c_void, access: u32, hi: u32, lo: u32, bytes: usize) -> *mut c_void;
    }
    const PAGE_READWRITE: u32 = 0x04;
    const FILE_MAP_WRITE: u32 = 0x0002;
    const FILE_MAP_READ: u32 = 0x0004;
    const INVALID_HANDLE_VALUE: *mut c_void = -1isize as *mut c_void;

    struct Block(*mut u8);
    // SAFETY: the view lives for the process; every access goes through the mutex.
    unsafe impl Send for Block {}

    static BLOCK: Mutex<Option<Block>> = Mutex::new(None);

    fn open() -> Result<*mut u8, String> {
        // SAFETY: a pagefile-backed mapping with a NUL-terminated name; the default security
        // descriptor limits it to this user's logon session.
        let handle = unsafe {
            CreateFileMappingA(INVALID_HANDLE_VALUE, std::ptr::null(), PAGE_READWRITE, 0, BLOCK_BYTES as u32, MAPPING_NAME.as_ptr())
        };
        if handle.is_null() {
            return Err("couldn't open the display channels".into());
        }
        // SAFETY: the mapping we just created, BLOCK_BYTES long. The handle is kept open (never
        // closed) so the block outlives every frame; the process exit releases it.
        let view = unsafe { MapViewOfFile(handle, FILE_MAP_WRITE, 0, 0, BLOCK_BYTES) };
        if view.is_null() {
            return Err("couldn't map the display channels".into());
        }
        Ok(view as *mut u8)
    }

    fn block() -> Result<std::sync::MutexGuard<'static, Option<Block>>, String> {
        let mut guard = BLOCK.lock().map_err(|_| "display channels unavailable".to_string())?;
        if guard.is_none() {
            *guard = Some(Block(open()?));
        }
        Ok(guard)
    }

    pub fn draw(ch: u32, w: u32, h: u32, rgba: &[u8]) -> Result<(), String> {
        check(ch, w, h, rgba.len())?;
        let guard = block()?;
        let block = guard.as_ref().map(|b| b.0).ok_or("display channels unavailable")?;
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);
        // SAFETY: BLOCK_BYTES mapped above; the mutex makes this the only writer in the app.
        unsafe { write_frame(block, ch, w, h, rgba, std::process::id(), stamp) };
        Ok(())
    }

    pub fn presses() -> Result<[u32; 2], String> {
        let guard = block()?;
        let block = guard.as_ref().map(|b| b.0).ok_or("display channels unavailable")?;
        // SAFETY: BLOCK_BYTES mapped by block().
        Ok(unsafe { super::presses(block) })
    }

    /// The input block and the count it was last read at.
    static INPUT: Mutex<Option<(Block, u32, std::time::Instant)>> = Mutex::new(None);

    /// What the rider did on the displays since the last call. Nothing from before a pause of
    /// over a second: those clicks were meant for whatever was showing then.
    pub fn input() -> Result<Vec<Input>, String> {
        let mut guard = INPUT.lock().map_err(|_| "display input unavailable".to_string())?;
        if guard.is_none() {
            // SAFETY: as in open(), for the input block; whichever of the game and the app
            // comes first creates it, zeroed, so its magic is 0 until the game writes.
            let view = unsafe {
                let handle =
                    CreateFileMappingA(INVALID_HANDLE_VALUE, std::ptr::null(), PAGE_READWRITE, 0, INPUT_BYTES as u32, INPUT_NAME.as_ptr());
                if handle.is_null() {
                    return Err("couldn't open the display input".into());
                }
                MapViewOfFile(handle, FILE_MAP_READ, 0, 0, INPUT_BYTES)
            };
            if view.is_null() {
                return Err("couldn't map the display input".into());
            }
            *guard = Some((Block(view as *mut u8), 0, std::time::Instant::now()));
        }
        let (block, last, at) = guard.as_mut().ok_or("display input unavailable")?;
        let stale = at.elapsed() > std::time::Duration::from_secs(1);
        *at = std::time::Instant::now();
        // SAFETY: INPUT_BYTES mapped above.
        let events = unsafe { read_input(block.0, last) };
        Ok(if stale { Vec::new() } else { events })
    }
}

#[cfg(not(windows))]
pub mod writer {
    pub fn draw(_ch: u32, _w: u32, _h: u32, _rgba: &[u8]) -> Result<(), String> {
        Err("displays in the game need Windows".into())
    }
    pub fn presses() -> Result<[u32; 2], String> {
        Err("displays in the game need Windows".into())
    }
    pub fn input() -> Result<Vec<super::Input>, String> {
        Err("displays in the game need Windows".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_matches_the_game_integration() {
        assert_eq!(channel_offset(1), 32);
        assert_eq!(channel_offset(2), 32 + 32 + 512 * 256 * 4);
        assert_eq!(BLOCK_BYTES, 32 + 8 * (32 + 512 * 256 * 4));
        assert_eq!(&header()[0..4], b"FDSP");
    }

    #[test]
    fn frames_are_checked() {
        assert!(check(1, 4, 2, 32).is_ok());
        assert!(check(0, 4, 2, 32).is_err());
        assert!(check(9, 4, 2, 32).is_err());
        assert!(check(1, 513, 1, 513 * 4).is_err());
        assert!(check(1, 4, 2, 31).is_err());
    }

    #[test]
    fn a_frame_goes_in_behind_an_even_count() {
        let mut block = vec![0u8; BLOCK_BYTES];
        let px: Vec<u8> = (0..4 * 2 * 4).map(|i| i as u8).collect();
        unsafe { write_frame(block.as_mut_ptr(), 3, 4, 2, &px, 7, 9) };
        let c = channel_offset(3);
        assert_eq!(u32::from_le_bytes(block[c..c + 4].try_into().unwrap()), 2);
        assert_eq!(u32::from_le_bytes(block[c + 4..c + 8].try_into().unwrap()), 4);
        assert_eq!(&block[c + 32..c + 32 + px.len()], &px[..]);
        // A count left odd by a dead writer is recovered.
        block[c..c + 4].copy_from_slice(&5u32.to_le_bytes());
        unsafe { write_frame(block.as_mut_ptr(), 3, 4, 2, &px, 7, 9) };
        assert_eq!(u32::from_le_bytes(block[c..c + 4].try_into().unwrap()), 8);
    }

    #[test]
    fn frames_leave_the_games_presses_alone() {
        let mut block = vec![0u8; BLOCK_BYTES];
        block[20..24].copy_from_slice(&3u32.to_le_bytes());
        block[24..28].copy_from_slice(&1u32.to_le_bytes());
        let px = [0u8; 4];
        unsafe { write_frame(block.as_mut_ptr(), 1, 1, 1, &px, 7, 9) };
        assert_eq!(unsafe { presses(block.as_ptr()) }, [3, 1]);
    }

    /// An input block as the game writes it: event n with its seqlock count at 2 * (n + 1).
    fn put(block: &mut [u8], n: u32, kind: u16, text: &str) {
        block[0..4].copy_from_slice(&INPUT_MAGIC.to_le_bytes());
        let at = 16 + (n % 256) as usize * 64;
        block[at..at + 4].copy_from_slice(&(2 * (n + 1)).to_le_bytes());
        block[at + 4..at + 6].copy_from_slice(&5u16.to_le_bytes());
        block[at + 6..at + 8].copy_from_slice(&kind.to_le_bytes());
        block[at + 8..at + 12].copy_from_slice(&0.25f32.to_le_bytes());
        block[at + 20..at + 22].copy_from_slice(&(-120i16).to_le_bytes());
        block[at + 24..at + 64].fill(0);
        block[at + 24..at + 24 + text.len()].copy_from_slice(text.as_bytes());
        block[8..12].copy_from_slice(&(n + 1).to_le_bytes());
    }

    #[test]
    fn input_reads_new_events_once() {
        let mut block = vec![0u8; INPUT_BYTES];
        let mut last = 0;
        assert!(unsafe { read_input(block.as_ptr(), &mut last) }.is_empty());
        put(&mut block, 0, 2, "");
        put(&mut block, 1, 7, "héllo");
        let got = unsafe { read_input(block.as_ptr(), &mut last) };
        assert_eq!(got.iter().map(|e| e.kind).collect::<Vec<_>>(), [2, 7]);
        assert_eq!((got[0].channel, got[0].u, got[0].wheel), (5, 0.25, -120));
        assert_eq!(got[1].text, "héllo");
        assert!(unsafe { read_input(block.as_ptr(), &mut last) }.is_empty());
    }

    #[test]
    fn input_skips_what_the_ring_wrote_over() {
        let mut block = vec![0u8; INPUT_BYTES];
        let mut last = 0;
        for n in 0..300 {
            put(&mut block, n, if n == 299 { 3 } else { 1 }, "");
        }
        // Slot of event 298 caught half written.
        let at = 16 + (298 % 256) * 64;
        block[at..at + 4].copy_from_slice(&(2 * 299 - 1u32).to_le_bytes());
        let got = unsafe { read_input(block.as_ptr(), &mut last) };
        assert_eq!(got.len(), 255);
        assert_eq!(got.last().unwrap().kind, 3);
        assert_eq!(last, 300);
    }
}

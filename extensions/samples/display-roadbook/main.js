// Display: Roadbook. A rally roadbook on every frost_custom5 part of your bike model: a roll of
// numbered boxes, one per corner, with the total and partial distance, a tulip of the corner and
// danger marks, beside a trip meter and your CAP (compass heading).
//   mxb.game.subscribe(fn, { rate })  live telemetry (needs game.read)
//   mxb.game.track()                  the track's centreline, every 2 m (game.read)
//   mxb.display.draw(channel, canvas) the canvas onto frost_custom<channel> parts (display.write)
//
// The notes come from the centreline the way Track Nav finds its turns. Laps follow each other on
// one long roll, so box numbers and totals keep counting; the trip meter starts at 0.00 where you
// first ride.

const CHANNEL = 5;
const STEP_M = 2;         // centreline point spacing
const LOOK_M = 10;        // half-window for the heading change that makes a corner
const TURN_RAD = 0.5;     // ~30 degrees over 2 x LOOK_M
const ROW = 86;           // a box's height: three on screen
const STRIP = 320;        // the roll is the left part, trip and CAP the right

const c = document.getElementById("roadbook");
const g = c.getContext("2d");
const W = c.width, H = c.height;

let latest = null;
let trackId = null;
let book = null;          // { pts, s, len, notes: [{ s, deg, dir, danger, cap }] }
let laps = 0, lastS = null, startS = null;
let heading = 0, roll = null;

const wrapAngle = (a) => Math.atan2(Math.sin(a), Math.cos(a));
const bearing = (a, b) => Math.atan2(b[0] - a[0], b[1] - a[1]);
const compass = (rad) => String(Math.round(((rad * 180) / Math.PI + 360) % 360) % 360).padStart(3, "0");

function build(pts) {
  const n = pts.length, s = [0];
  for (let i = 1; i < n; i++) s.push(s[i - 1] + Math.hypot(pts[i][0] - pts[i - 1][0], pts[i][1] - pts[i - 1][1]));
  const len = s[n - 1] + Math.hypot(pts[0][0] - pts[n - 1][0], pts[0][1] - pts[n - 1][1]);
  const at = (i) => pts[((i % n) + n) % n];
  const k = Math.max(1, Math.round(LOOK_M / STEP_M));
  const dh = pts.map((_, i) => wrapAngle(bearing(at(i), at(i + k)) - bearing(at(i - k), at(i))));
  const notes = [];
  for (let i = 0; i < n; i++) {
    if (Math.abs(dh[i]) < TURN_RAD || (i > 0 && Math.sign(dh[i - 1]) === Math.sign(dh[i]) && Math.abs(dh[i - 1]) >= TURN_RAD)) continue;
    let j = i;
    while (j + 1 < n && Math.sign(dh[j + 1]) === Math.sign(dh[i]) && Math.abs(dh[j + 1]) >= TURN_RAD) j++;
    const deg = Math.abs(wrapAngle(bearing(at(j), at(j + k)) - bearing(at(i - k), at(i)))) * 180 / Math.PI;
    notes.push({ s: s[i], deg, dir: Math.sign(dh[i]), danger: deg >= 120 ? 3 : deg >= 80 ? 2 : deg >= 50 ? 1 : 0, cap: compass(bearing(at(j), at(j + k))) });
    i = j;
  }
  return { pts, s, len, notes };
}

// the point nearest to us among those near our lap progress
function locate(me) {
  const { pts } = book, n = pts.length;
  let lo = 0, hi = n - 1;
  while (lo < hi) { const m = (lo + hi) >> 1; if (pts[m][2] < me.lapProgress) lo = m + 1; else hi = m; }
  let best = lo, bd = Infinity;
  for (let d = -15; d <= 15; d++) {
    const i = (((lo + d) % n) + n) % n;
    const e = Math.hypot(pts[i][0] - me.position[0], pts[i][1] - me.position[2]);
    if (e < bd) { bd = e; best = i; }
  }
  return best;
}

// Box g is note g % N on lap floor(g / N), as metres of trip.
const total = (gi) => {
  const N = book.notes.length;
  return Math.floor(gi / N) * book.len + book.notes[((gi % N) + N) % N].s - startS;
};
const km = (m) => (m / 1000).toFixed(2);

const PAPER = "#f6f4ee", INK = "#16181b", AMBER = "#ffb000";
const FONT = "'Segoe UI', Arial, sans-serif";

function tulip(note, cx, cy) {
  g.strokeStyle = g.fillStyle = INK;
  g.lineWidth = 7; g.lineCap = "butt"; g.lineJoin = "round";
  let ex, ey, sx, sy;
  g.beginPath();
  if (note.deg >= 120) {
    // a hairpin: up, round and back down beside the way in, so the arrow never folds onto itself
    const d = note.dir, r = 14;
    cx -= d * r;
    ex = cx + d * 2 * r; ey = cy + 8; sx = 0; sy = 1;
    g.moveTo(cx, cy + 30); g.lineTo(cx, cy - 8);
    g.arc(cx + d * r, cy - 8, r, d > 0 ? Math.PI : 0, d > 0 ? 0 : Math.PI, d < 0);
    g.lineTo(ex, ey);
  } else {
    const a = note.dir * note.deg * Math.PI / 180;
    sx = Math.sin(a); sy = -Math.cos(a);
    ex = cx + sx * 24; ey = cy + sy * 24;
    g.moveTo(cx, cy + 30); g.lineTo(cx, cy); g.lineTo(ex, ey);
  }
  g.stroke();
  g.beginPath(); g.arc(cx, cy + 30, 6, 0, 2 * Math.PI); g.fill();
  g.beginPath();
  g.moveTo(ex + sx * 17, ey + sy * 17);
  g.lineTo(ex - sy * 11, ey + sx * 11);
  g.lineTo(ex + sy * 11, ey - sx * 11);
  g.closePath(); g.fill();
}

function box(gi, y, next) {
  const N = book.notes.length, note = book.notes[((gi % N) + N) % N];
  g.fillStyle = PAPER;
  g.fillRect(0, y, STRIP, ROW);
  g.fillStyle = INK;
  g.fillRect(0, y + ROW - 2, STRIP, 2);
  g.fillRect(92, y, 2, ROW);
  g.fillRect(220, y, 2, ROW);
  g.fillStyle = "#b9b5aa";
  g.fillRect(14, y + 47, 64, 1);
  if (next) { g.fillStyle = AMBER; g.fillRect(0, y, 6, ROW - 2); }
  g.textAlign = "center"; g.fillStyle = INK;
  g.font = `bold 30px ${FONT}`;
  g.fillText(km(total(gi)), 47, y + 38);
  g.fillStyle = "#4a4d52"; g.font = `600 21px ${FONT}`;
  g.fillText(km(total(gi) - Math.max(0, total(gi - 1))), 47, y + 72);
  tulip(note, 157, y + 42);
  g.textAlign = "right"; g.fillStyle = "#8b877c"; g.font = `bold 12px ${FONT}`;
  g.fillText(String(gi + 1), 313, y + 15);
  g.textAlign = "center";
  if (note.danger) {
    g.fillStyle = "#d3180c"; g.font = `900 38px ${FONT}`;
    g.fillText("!".repeat(note.danger), 270, y + 48);
  }
  g.strokeStyle = INK; g.lineWidth = 1;
  g.strokeRect(234.5, y + 59.5, 71, 19);
  g.fillStyle = INK; g.font = `bold 13px ${FONT}`;
  g.fillText(`CAP ${note.cap}`, 270, y + 74);
}

// Seven-segment digits, like a rally trip computer: lit segments over faint unlit ones.
const SEGS = { 0: "abcdef", 1: "bc", 2: "abged", 3: "abgcd", 4: "fgbc", 5: "afgcd", 6: "afgedc", 7: "abc", 8: "abcdefg", 9: "abcdfg", "-": "g" };
function lcd(text, cx, top, h) {
  const w = h * 0.48, gap = h * 0.17, dot = h * 0.3, t = h * 0.11;
  const width = [...text].reduce((sum, ch) => sum + (ch === "." ? dot : w + gap), -gap);
  let x = cx - width / 2;
  g.save();
  g.transform(1, 0, -0.08, 1, 0.08 * (top + h), 0);
  g.lineWidth = t; g.lineCap = "round";
  for (const ch of text) {
    if (ch === ".") {
      g.fillStyle = AMBER; g.beginPath(); g.arc(x - gap / 2 + dot / 2, top + h - t * 0.5, t * 0.75, 0, 2 * Math.PI); g.fill();
      x += dot;
      continue;
    }
    const p = { a: [0, 0, w, 0], b: [w, 0, w, h / 2], c: [w, h / 2, w, h], d: [0, h, w, h], e: [0, h / 2, 0, h], f: [0, 0, 0, h / 2], g: [0, h / 2, w, h / 2] };
    for (const [k, [x1, y1, x2, y2]] of Object.entries(p)) {
      const ix = Math.sign(x2 - x1) * t * 0.9, iy = Math.sign(y2 - y1) * t * 0.9;
      g.strokeStyle = SEGS[ch].includes(k) ? AMBER : "rgba(255, 176, 0, 0.09)";
      g.beginPath(); g.moveTo(x + x1 + ix, top + y1 + iy); g.lineTo(x + x2 - ix, top + y2 - iy); g.stroke();
    }
    x += w + gap;
  }
  g.restore();
}

function panel(trip, cap) {
  const rx = STRIP + (W - STRIP) / 2;
  g.fillStyle = "#0c0e11";
  g.fillRect(STRIP, 0, W - STRIP, H);
  g.fillStyle = "#1a1d22";
  g.beginPath(); g.roundRect(STRIP + 10, 30, W - STRIP - 20, 92, 6); g.fill();
  g.beginPath(); g.roundRect(STRIP + 10, 158, W - STRIP - 20, 88, 6); g.fill();
  g.fillStyle = "#9aa1ab"; g.font = `bold 14px ${FONT}`; g.textAlign = "center";
  g.letterSpacing = "3px";
  g.fillText("TRIP  KM", rx, 22);
  g.fillText("CAP", rx, 150);
  g.letterSpacing = "0px";
  lcd(trip, rx, 48, trip.length > 5 ? 44 : 54);
  lcd(cap, rx, 175, 54);
}

function draw(s) {
  const me = s && s.local;
  if (!me || !me.onTrack || !book || !book.notes.length || startS == null) {
    g.fillStyle = PAPER;
    g.fillRect(0, 0, STRIP, H);
    g.fillStyle = INK; g.textAlign = "center";
    g.font = `bold 40px ${FONT}`;
    g.fillText("ROADBOOK", STRIP / 2, H / 2 + 4);
    g.fillStyle = "#6d6a62"; g.font = `600 20px ${FONT}`;
    g.fillText("waiting for track", STRIP / 2, H / 2 + 38);
    panel("-.--", "---");
    return;
  }
  const trip = laps * book.len + lastS - startS;
  // the next box is the first one ahead of the trip meter; the roll eases up to it
  const N = book.notes.length;
  let next = laps * N;
  while (total(next) <= trip) next++;
  roll = roll == null || Math.abs(next - roll) > 4 ? next : roll + (next - roll) * 0.25;
  g.fillStyle = PAPER;
  g.fillRect(0, 0, STRIP, H);
  for (let gi = Math.floor(roll); gi < roll + 4; gi++) {
    if (total(gi) >= 0) box(gi, Math.round((gi - roll) * ROW), gi === next);
  }
  panel(km(Math.max(0, trip)), compass(heading));
}

function onState(s) {
  latest = s;
  const id = s && s.session && s.session.trackId;
  if (id !== trackId) {
    trackId = id; book = null; laps = 0; lastS = null; startS = null; roll = null;
    if (id) {
      mxb.game.track().then((t) => {
        if (trackId !== id || !t || t.points.length < 50) return;
        book = build(t.points.map((p, i) => [p[0], p[1], (i * STEP_M) / t.length]));
      }).catch(() => {});
    }
  }
  const me = s && s.local;
  if (!me || !me.onTrack || me.crashed || !book) return;
  const [vx, , vz] = me.velocity;
  if (Math.hypot(vx, vz) > 1) heading = Math.atan2(vx, vz);
  const here = book.s[locate(me)];
  if (startS == null) startS = here;
  else if (lastS > book.len * 0.7 && here < book.len * 0.3) laps++;
  else if (lastS < book.len * 0.3 && here > book.len * 0.7 && laps > 0) laps--;
  lastS = here;
}

mxb.game.read().then(onState).catch(() => {});
mxb.game.subscribe(onState, { rate: 20 });
// 34 ms: just under the 30 frames a second a channel takes
setInterval(() => {
  draw(latest);
  mxb.display.draw(CHANNEL, c).catch(() => {});
}, 34);

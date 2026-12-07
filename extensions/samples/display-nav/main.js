// Display: Track Nav. A nav screen on every frost_custom5 part of your bike or gear model:
// the track as a map that turns with you, your position and heading, and the next turn or jump
// with an arrow and the distance to it.
//   mxb.game.subscribe(fn, { rate })  live telemetry (needs game.read)
//   mxb.game.track()                  the track's centreline (game.read)
//   mxb.storage.get/set               where the jumps are, one list per track
//   mxb.display.draw(channel, canvas) the canvas onto frost_custom<channel> parts (display.write)
//
// The map is the track's centreline, there from the first second. The centreline doesn't say
// where the jumps are, so those are learned as you ride: every point the bike leaves the ground
// over is kept per track. With a FrostMod too old to share the centreline, the first lap you ride
// draws the map instead.

const CHANNEL = 5;
const STEP_M = 2;         // spacing of the recorded points
const LOOK_M = 10;        // half-window for the heading change that makes a turn
const TURN_RAD = 0.5;     // ~30 degrees over 2 x LOOK_M
const MIN_AIR_M = 4;      // shorter hops are bumps, not jumps
const PX_PER_M = 1.1;
const MAP = 256;          // the map is the left square, the next manoeuvre the right half

const c = document.getElementById("nav");
const g = c.getContext("2d");
const W = c.width, H = c.height;

let latest = null;
let trackId = null;
let path = null;          // { pts: [[x, z, progress, air]], s: [metres along], len, moves }
let rec = [], tail = null, lastProg = null;
let heading = 0;
let centre = false, wasAir = false;

const wrapAngle = (a) => Math.atan2(Math.sin(a), Math.cos(a));
const bearing = (a, b) => Math.atan2(b[0] - a[0], b[1] - a[1]);

function build(pts) {
  const n = pts.length, s = [0];
  for (let i = 1; i < n; i++) s.push(s[i - 1] + Math.hypot(pts[i][0] - pts[i - 1][0], pts[i][1] - pts[i - 1][1]));
  const len = s[n - 1] + Math.hypot(pts[0][0] - pts[n - 1][0], pts[0][1] - pts[n - 1][1]);
  const at = (i) => pts[((i % n) + n) % n];
  const k = Math.max(1, Math.round(LOOK_M / STEP_M));
  const dh = pts.map((_, i) => wrapAngle(bearing(at(i), at(i + k)) - bearing(at(i - k), at(i))));

  const moves = [];
  // turns: runs of points whose heading swings past TURN_RAD the same way; the arrow points at
  // the run's start, and the swing from before the run to after it says how sharp it is
  for (let i = 0; i < n; i++) {
    if (Math.abs(dh[i]) < TURN_RAD || (i > 0 && Math.sign(dh[i - 1]) === Math.sign(dh[i]) && Math.abs(dh[i - 1]) >= TURN_RAD)) continue;
    let j = i;
    while (j + 1 < n && Math.sign(dh[j + 1]) === Math.sign(dh[i]) && Math.abs(dh[j + 1]) >= TURN_RAD) j++;
    const swing = wrapAngle(bearing(at(j), at(j + k)) - bearing(at(i - k), at(i)));
    moves.push({ i, kind: "turn", dir: Math.sign(dh[i]), deg: Math.abs(swing) * 180 / Math.PI });
    i = j;
  }
  // jumps: where the bike left the ground for at least MIN_AIR_M
  for (let i = 0; i < n; i++) {
    if (!pts[i][3] || (i > 0 && pts[i - 1][3])) continue;
    let j = i;
    while (j + 1 < n && pts[j + 1][3]) j++;
    if (s[j] - s[i] >= MIN_AIR_M) moves.push({ i, kind: "jump", air: s[j] - s[i] });
    i = j;
  }
  moves.sort((a, b) => a.i - b.i);
  return { pts, s, len, moves };
}

function record(me) {
  const p = me.lapProgress, pos = [me.position[0], me.position[2]];
  const wrapped = lastProg != null && lastProg > 0.8 && p < 0.2;
  if (lastProg != null && !wrapped && p < lastProg - 0.02) { rec = []; tail = null; }  // reset to the gate
  lastProg = p;
  if (wrapped) {
    if (rec.length && rec[0][2] < 0.03) return freeze(rec);
    tail = rec;   // started mid-lap: keep this part and close the loop when we get back to it
    rec = [];
  }
  const last = rec[rec.length - 1];
  if (last && Math.hypot(pos[0] - last[0], pos[1] - last[1]) < STEP_M) return;
  rec.push([+pos[0].toFixed(1), +pos[1].toFixed(1), +p.toFixed(5), me.airborne ? 1 : 0]);
  if (tail && p >= tail[0][2]) freeze(rec.concat(tail));
}

function freeze(pts) {
  rec = []; tail = null;
  if (pts.length < 50) return;
  path = build(pts);
  mxb.storage.set(`track:${trackId}`, pts).catch(() => {});
}

function learnAir(me) {
  const i = locate(me);
  if (me.airborne) path.pts[i][3] = 1;
  else if (wasAir) {
    path = build(path.pts);
    mxb.storage.set(`air:${trackId}`, path.pts.flatMap((p, k) => (p[3] ? [k] : []))).catch(() => {});
  }
  wasAir = me.airborne;
}

// where we are on the map: the point nearest to us among those near our lap progress
function locate(me) {
  const { pts } = path, n = pts.length;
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

function ahead(from, i) {
  const d = path.s[i] - path.s[from];
  return d < 0 ? d + path.len : d;
}

const fmtDist = (m) => (m >= 1000 ? `${(m / 1000).toFixed(1)} km` : `${m < 100 ? Math.round(m / 5) * 5 : Math.round(m / 10) * 10} m`);

function label(mv) {
  if (mv.kind === "jump") return "JUMP";
  const side = mv.dir > 0 ? "RIGHT" : "LEFT";
  return mv.deg >= 110 ? `SHARP ${side}` : mv.deg >= 50 ? side : `KEEP ${side}`;
}

function arrowHead(x, y, ang, size) {
  g.beginPath();
  g.moveTo(x + Math.sin(ang) * size, y - Math.cos(ang) * size);
  g.lineTo(x + Math.sin(ang + 2.4) * size, y - Math.cos(ang + 2.4) * size);
  g.lineTo(x + Math.sin(ang - 2.4) * size, y - Math.cos(ang - 2.4) * size);
  g.closePath();
  g.fill();
}

function icon(mv, cx, cy) {
  g.strokeStyle = g.fillStyle = "#ffffff";
  g.lineWidth = 16;
  g.lineCap = "round";
  g.lineJoin = "round";
  g.beginPath();
  if (!mv) {
    g.moveTo(cx, cy + 46); g.lineTo(cx, cy - 22); g.stroke();
    arrowHead(cx, cy - 34, 0, 30);
  } else if (mv.kind === "jump") {
    g.fillStyle = "#3a4350";
    g.beginPath(); g.moveTo(cx - 60, cy + 48); g.lineTo(cx - 14, cy + 48); g.lineTo(cx - 14, cy + 14); g.closePath(); g.fill();
    g.fillStyle = "#ffffff";
    g.beginPath(); g.moveTo(cx - 20, cy + 8); g.quadraticCurveTo(cx + 12, cy - 60, cx + 44, cy + 14); g.stroke();
    arrowHead(cx + 50, cy + 26, 2.6, 26);
  } else if (mv.deg >= 110) {
    const d = mv.dir;
    g.moveTo(cx - d * 26, cy + 48); g.lineTo(cx - d * 26, cy - 8);
    g.arc(cx, cy - 8, 26, Math.PI, 0, d < 0); g.lineTo(cx + d * 26, cy + 14); g.stroke();
    arrowHead(cx + d * 26, cy + 30, Math.PI, 28);
  } else {
    const d = mv.dir, bend = mv.deg >= 50 ? 1 : 0.5;
    g.moveTo(cx, cy + 48); g.lineTo(cx, cy + 4);
    g.quadraticCurveTo(cx, cy - 26, cx + d * 40 * bend, cy - 26 - (1 - bend) * 22); g.stroke();
    const ang = d * (bend === 1 ? Math.PI / 2 : Math.PI / 4);
    arrowHead(cx + d * 40 * bend + Math.sin(ang) * 12, cy - 26 - (1 - bend) * 22 - Math.cos(ang) * 12, ang, 28);
  }
}

function drawMap(me, pts, here, nextAt) {
  const [mx, mz] = [me.position[0], me.position[2]];
  const cx = MAP / 2, cy = H * 0.74;
  const sin = Math.sin(heading), cos = Math.cos(heading);
  const xy = (p) => {
    const dx = p[0] - mx, dz = p[1] - mz;
    return [cx + (dx * cos - dz * sin) * PX_PER_M, cy - (dx * sin + dz * cos) * PX_PER_M];
  };
  g.save();
  g.beginPath(); g.rect(0, 0, MAP, H); g.clip();
  g.lineCap = g.lineJoin = "round";
  const line = (list, width, color, closed) => {
    if (list.length < 2) return;
    g.strokeStyle = color; g.lineWidth = width; g.beginPath();
    list.forEach((p, k) => { const [x, y] = xy(p); if (k) g.lineTo(x, y); else g.moveTo(x, y); });
    if (closed) g.closePath();
    g.stroke();
  };
  line(pts, 16, "#2c3540", !!path);
  line(pts, 10, "#4a5563", !!path);
  if (path && here != null) {
    // the route from here up to the next manoeuvre, in the accent colour
    const route = [], n = pts.length;
    for (let i = here; route.length < n; i = (i + 1) % n) { route.push(pts[i]); if (i === nextAt) break; }
    line(route, 10, "#3d9bff");
    for (const mv of path.moves) {
      const [x, y] = xy(pts[mv.i]);
      g.fillStyle = mv.kind === "jump" ? "#ffb020" : "#3d9bff";
      g.beginPath(); g.arc(x, y, mv.i === nextAt ? 7 : 4, 0, 2 * Math.PI); g.fill();
    }
  }
  // the rider: always at the same spot, nose up, the map turns under it
  g.fillStyle = "#ffffff"; g.strokeStyle = "#11161c"; g.lineWidth = 3;
  g.beginPath(); g.moveTo(cx, cy - 16); g.lineTo(cx + 12, cy + 12); g.lineTo(cx, cy + 5); g.lineTo(cx - 12, cy + 12); g.closePath();
  g.fill(); g.stroke();
  g.restore();
}

function draw(s) {
  const me = s && s.local;
  g.fillStyle = "#11161c";
  g.fillRect(0, 0, W, H);
  g.textAlign = "center";
  if (!me || !me.onTrack) {
    g.fillStyle = "#8a93a0";
    g.font = "bold 56px sans-serif";
    g.fillText("NAV", W / 2, H / 2);
    g.font = "bold 24px sans-serif";
    g.fillText("waiting for track", W / 2, H / 2 + 40);
    return;
  }
  const here = path && locate(me);
  const next = path && path.moves.map((mv) => ({ mv, d: ahead(here, mv.i) })).filter((x) => x.d > 3).sort((a, b) => a.d - b.d)[0];
  drawMap(me, path ? path.pts : (tail || []).concat(rec), here, next ? next.mv.i : null);

  const rx = MAP + (W - MAP) / 2;
  g.fillStyle = "#0b0e12";
  g.fillRect(MAP, 0, W - MAP, H);
  if (!path) {
    g.fillStyle = "#ffffff"; g.font = "bold 36px sans-serif";
    g.fillText("MAPPING", rx, 110);
    g.fillStyle = "#8a93a0"; g.font = "bold 22px sans-serif";
    g.fillText("ride one lap", rx, 146);
  } else {
    icon(next && next.mv, rx, 72);
    g.fillStyle = "#ffffff"; g.font = "bold 50px sans-serif";
    g.fillText(next ? fmtDist(next.d) : "", rx, 178);
    g.fillStyle = "#c7ced8"; g.font = "bold 24px sans-serif";
    g.fillText(next ? label(next.mv) : "STRAIGHT", rx, 210);
  }
  g.fillStyle = "#8a93a0"; g.font = "bold 20px sans-serif";
  g.fillText(`${Math.round(me.speedKmh || 0)} km/h`, rx, 244);
}

function onState(s) {
  latest = s;
  const id = s && s.session && s.session.trackId;
  if (id !== trackId) {
    trackId = id; path = null; rec = []; tail = null; lastProg = null; centre = false; wasAir = false;
    if (id) {
      const none = () => null;
      Promise.all([mxb.game.track().catch(none), mxb.storage.get(`air:${id}`).catch(none), mxb.storage.get(`track:${id}`).catch(none)])
        .then(([t, air, saved]) => {
          if (trackId !== id || path) return;
          if (t && t.points.length >= 50) {
            const pts = t.points.map((p, i) => [p[0], p[1], (i * STEP_M) / t.length, 0]);
            for (const i of air || []) if (pts[i]) pts[i][3] = 1;
            path = build(pts);
            centre = true;
          } else if (saved) path = build(saved);
        });
    }
  }
  const me = s && s.local;
  if (!me || !me.onTrack || me.crashed) return;
  const [vx, , vz] = me.velocity;
  if (Math.hypot(vx, vz) > 1) heading = Math.atan2(vx, vz);
  if (centre) learnAir(me);
  else if (!path && trackId) record(me);
}

mxb.game.read().then(onState).catch(() => {});
mxb.game.subscribe(onState, { rate: 20 });
setInterval(() => {
  draw(latest);
  mxb.display.draw(CHANNEL, c).catch(() => {});
}, 50);

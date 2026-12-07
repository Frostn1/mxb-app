// Display: Race Graphics. Animated graphics on every frost_custom5 part of your bike or gear model
// (a landscape screen, 512 x 256): your number on a plate that leans with the bike, your name, lap
// and speed, a pinstripe pattern and a light along the bottom that run with your speed, and a burst
// when you finish a lap, set a best, take the holeshot or go P1.
//   mxb.game.subscribe(fn, { rate })  live telemetry (needs game.read)
//   mxb.game.onEvent(fn)              laps, overtakes, the holeshot
//   mxb.display.draw(channel, canvas) the canvas onto frost_custom<channel> parts (display.write)
//
// Telemetry comes 20 times a second and the display takes 30 frames, so everything that moves is
// eased towards the latest values every frame instead of jumping when a sample lands.

const CHANNEL = 5;
const ACCENT = "#ff5a1f";
const GOLD = "#ffc53d";
const INK = "#0a0c0f";
const BURST_S = 2.6;
const FONT = '"Bahnschrift Condensed", Bahnschrift, Impact, sans-serif';

const c = document.getElementById("anim");
const g = c.getContext("2d");
const W = c.width, H = c.height, CX = W / 2, CY = H / 2;
const PLATE_X = 138, SIDE_X = 384;   // the plate on the left, name, lap and speed on the right
const TICKS = 48;

let latest = null;
const ease = { speed: 0, lean: 0, air: 0 };
let stripe = 0, chase = 0, last = performance.now();
let burst = null;
const queue = [];

const fmt = (ms) => `${Math.floor(ms / 60000)}:${((ms % 60000) / 1000).toFixed(3).padStart(6, "0")}`;
const clamp = (v, lo, hi) => Math.max(lo, Math.min(hi, v));
const outBack = (t) => 1 + 2.7 * (t - 1) ** 3 + 1.7 * (t - 1) ** 2;
const outCubic = (t) => 1 - (1 - t) ** 3;

let shown = true;
// onScreen came in MXB App 0.20.27; before it the screen counts as always shown
mxb.display.onScreen?.(({ channel, index }) => {
  if (channel !== CHANNEL) return;
  // a burst from while another screen was up would come in late, so it is dropped
  shown = index >= 0;
  if (!shown) { burst = null; queue.length = 0; }
});

function celebrate(kind, title, sub) {
  if (!shown) return;
  // a burst never cuts another short; at most two wait, the newest win
  queue.push({ kind, title, sub });
  if (queue.length > 2) queue.shift();
}

function startBurst(now) {
  const b = queue.shift();
  const gold = b.kind !== "lap";
  b.color = gold ? GOLD : ACCENT;
  b.t0 = now;
  b.parts = Array.from({ length: 46 }, (_, i) => {
    const a = (i / 46) * Math.PI * 2 + Math.random() * 0.3;
    return { a, v: 260 + Math.random() * 360, spin: (Math.random() - 0.5) * 12, len: 5 + Math.random() * 9,
      col: i % 3 === 0 ? "#ffffff" : i % 3 === 1 ? b.color : gold ? ACCENT : "#ffd9c7" };
  });
  burst = b;
}

// the front plate: wider at the top, rounded corners
function platePath(w, h) {
  const top = w / 2, bot = w / 2 - 16, y0 = -h / 2, y1 = h / 2, r = 16;
  g.beginPath();
  g.moveTo(0, y0);
  g.arcTo(top, y0, bot, y1, r);
  g.arcTo(bot, y1, -bot, y1, r + 6);
  g.arcTo(-bot, y1, -top, y0, r + 6);
  g.arcTo(-top, y0, 0, y0, r);
  g.closePath();
}

function slanted(text, x, y, size, fill, shadow) {
  g.save();
  g.translate(x, y);
  g.transform(1, 0, -0.2, 1, 0, 0);
  g.font = `700 ${size}px ${FONT}`;
  g.textAlign = "center";
  g.textBaseline = "middle";
  if (shadow) { g.fillStyle = shadow; g.fillText(text, 4, 4); }
  g.fillStyle = fill;
  g.fillText(text, 0, 0);
  g.restore();
}

function background(now, s) {
  const bg = g.createLinearGradient(0, 0, 0, H);
  bg.addColorStop(0, "#1a1f26");
  bg.addColorStop(1, INK);
  g.fillStyle = bg;
  g.fillRect(0, 0, W, H);

  // pinstripes at the plate's slant, scrolling faster and brighter with speed
  g.save();
  g.translate(CX, CY); g.rotate(-0.35);
  const gap = 18;
  for (let x = -W - (stripe % gap); x < W; x += gap) {
    const k = Math.round((x + stripe) / gap);
    g.fillStyle = k % 4 === 0 ? `rgba(255,90,31,${0.10 + 0.35 * s})` : `rgba(255,255,255,${0.035 + 0.06 * s})`;
    g.fillRect(x, -W, k % 4 === 0 ? 5 : 2, W * 2);
  }
  g.restore();

  // speed lines from the middle once you're moving
  if (s > 0.15) {
    g.save();
    g.translate(CX, CY);
    g.lineCap = "round";
    for (let i = 0; i < 36; i++) {
      const a = i * 2.399;
      const p = ((now / 1000) * (0.6 + 2.2 * s) + i * 0.137) % 1;
      const r0 = 50 + p * 240, r1 = r0 + 10 + 50 * s * p;
      g.strokeStyle = `rgba(255,255,255,${(s - 0.15) * 0.5 * p})`;
      g.lineWidth = 1.5;
      g.beginPath();
      g.moveTo(Math.cos(a) * r0, Math.sin(a) * r0);
      g.lineTo(Math.cos(a) * r1, Math.sin(a) * r1);
      g.stroke();
    }
    g.restore();
  }

  // along the bottom: ticks and a light that runs across with your speed
  for (let i = 0; i < TICKS; i++) {
    const behind = (((chase - i) % TICKS) + TICKS) % TICKS;
    const lit = behind < 12 ? 1 - behind / 12 : 0;
    g.fillStyle = lit > 0 ? `rgba(255,${Math.round(90 + 120 * lit)},${Math.round(31 + 160 * lit)},${0.25 + 0.75 * lit})` : "rgba(255,255,255,0.13)";
    const x = 12 + i * ((W - 24) / TICKS), tall = i % 4 === 0;
    g.fillRect(x, tall ? H - 22 : H - 16, 5, tall ? 14 : 8);
  }
}

function plate(me, now, dim) {
  const num = me && me.raceNum > 0 ? String(me.raceNum) : "--";
  g.save();
  g.translate(PLATE_X, CY - 6 - 8 * ease.air);
  g.rotate(clamp(-ease.lean * 0.012, -0.2, 0.2));
  const sc = (1 + 0.06 * ease.air) * (1 - 0.35 * dim);
  g.scale(sc, sc);
  g.globalAlpha = 1 - 0.75 * dim;

  const pw = 216, ph = 124;
  g.save(); g.translate(5, 6); platePath(pw, ph); g.fillStyle = "rgba(0,0,0,0.55)"; g.fill(); g.restore();
  platePath(pw, ph);
  const fill = g.createLinearGradient(0, -ph / 2, 0, ph / 2);
  fill.addColorStop(0, "#ff7a3d");
  fill.addColorStop(1, "#e2400c");
  g.fillStyle = fill;
  g.fill();
  g.save();
  g.clip();
  // the plate's own graphics: a dark slash, and a shine that sweeps across every few seconds
  g.fillStyle = "rgba(10,12,15,0.22)";
  g.beginPath(); g.moveTo(-pw / 2, ph * 0.18); g.lineTo(pw / 2, -ph * 0.05); g.lineTo(pw / 2, ph * 0.12); g.lineTo(-pw / 2, ph * 0.38); g.fill();
  const sweep = ((now / 1000) % 4) / 0.9;
  if (sweep < 1) {
    const x = -pw + sweep * pw * 2;
    const sh = g.createLinearGradient(x - 30, 0, x + 30, 0);
    sh.addColorStop(0, "rgba(255,255,255,0)");
    sh.addColorStop(0.5, "rgba(255,255,255,0.45)");
    sh.addColorStop(1, "rgba(255,255,255,0)");
    g.fillStyle = sh;
    g.save(); g.transform(1, 0, -0.5, 1, 0, 0); g.fillRect(x - 30, -ph, 60, ph * 2); g.restore();
  }
  g.restore();
  g.lineWidth = 3;
  g.strokeStyle = "rgba(255,255,255,0.85)";
  platePath(pw - 10, ph - 10);
  g.stroke();

  slanted(num, 3, 5, num.length > 2 ? 86 : 108, "#ffffff", INK);
  g.restore();
}

function nameBar(me, dim) {
  const name = ((me && me.name) || "MX BIKES").toUpperCase();
  const y = CY - 6, bw = 220, bh = 36;
  g.save();
  g.globalAlpha = 1 - 0.85 * dim;
  g.translate(SIDE_X, y);
  g.transform(1, 0, -0.2, 1, 0, 0);
  g.fillStyle = INK;
  g.fillRect(-bw / 2, -bh / 2, bw, bh);
  g.fillStyle = ACCENT;
  g.fillRect(-bw / 2, -bh / 2, 7, bh);
  g.textBaseline = "middle";
  g.textAlign = "center";
  g.fillStyle = "#ffffff";
  const room = bw - 22;
  // shrink to fit, down to 16px; past that, cut at the end so the start always shows
  let size = 25, text = name;
  for (; size > 16; size--) {
    g.font = `600 ${size}px ${FONT}`;
    g.letterSpacing = size > 20 ? "2px" : "1px";
    if (g.measureText(text).width <= room) break;
  }
  while (g.measureText(text).width > room) text = text.slice(0, -2) + "…";
  g.fillText(text, 4, 1);
  g.restore();
}

function sideLines(s, dim) {
  const me = s && s.local;
  g.save();
  g.globalAlpha = 1 - 0.85 * dim;
  g.textAlign = "center";
  g.textBaseline = "middle";
  if (me && me.lap) {
    const total = s.session && s.session.laps;
    g.font = `600 20px ${FONT}`;
    g.letterSpacing = "4px";
    g.fillStyle = "rgba(255,255,255,0.6)";
    g.fillText(`LAP ${me.lap.completed + 1}${total ? ` / ${total}` : ""}`, SIDE_X, CY - 58);
  }
  g.letterSpacing = "0px";
  slanted(String(Math.round(ease.speed)), SIDE_X - 22, CY + 52, 54, "#ffffff", null);
  g.font = `600 18px ${FONT}`;
  g.letterSpacing = "2px";
  g.textAlign = "left";
  g.fillStyle = ACCENT;
  g.fillText("KM/H", SIDE_X + 16, CY + 58);
  g.restore();
}

function drawBurst(now) {
  const t = (now - burst.t0) / 1000;
  if (t > BURST_S) { burst = null; return; }
  const out = t > BURST_S - 0.4 ? (BURST_S - t) / 0.4 : 1;

  g.save();
  if (t < 0.18) { g.fillStyle = `rgba(255,255,255,${0.7 * (1 - t / 0.18)})`; g.fillRect(0, 0, W, H); }

  // two shock rings
  for (const d of [0, 0.14]) {
    const p = clamp((t - d) / 0.7, 0, 1);
    if (p <= 0 || p >= 1) continue;
    g.strokeStyle = burst.color;
    g.globalAlpha = 1 - p;
    g.lineWidth = 14 * (1 - p) + 1;
    g.beginPath(); g.arc(CX, CY, 24 + outCubic(p) * 300, 0, Math.PI * 2); g.stroke();
  }
  g.globalAlpha = 1;

  // shards flying out, slowing down
  const k = 1 - Math.exp(-2.2 * t);
  for (const p of burst.parts) {
    const r = 20 + (p.v / 2.2) * k;
    if (r > W) continue;
    g.save();
    g.translate(CX + Math.cos(p.a) * r, CY + Math.sin(p.a) * r);
    g.rotate(p.a + p.spin * t);
    g.globalAlpha = clamp(1.6 - t * 0.8, 0, 1) * out;
    g.fillStyle = p.col;
    g.fillRect(-p.len / 2, -1.5, p.len, 3);
    g.restore();
  }

  // the checkered band behind P1 and the holeshot
  if (burst.kind === "p1" || burst.kind === "holeshot") {
    const slide = outCubic(clamp(t / 0.5, 0, 1));
    g.save();
    g.globalAlpha = 0.9 * out;
    g.translate(CX, CY - 14);
    g.rotate(-0.06);
    const sq = 14, bw = 620;
    for (let col = 0; col < bw / sq; col++) {
      for (let row = 0; row < 4; row++) {
        g.fillStyle = (col + row) % 2 ? "#ffffff" : INK;
        g.fillRect(-bw / 2 + col * sq + (1 - slide) * -bw, -28 + row * sq, sq, sq);
      }
    }
    g.restore();
  }
  g.restore();

  // the title pops in with an overshoot, the line under it follows
  const pop = outBack(clamp(t / 0.45, 0, 1));
  g.save();
  g.globalAlpha = out;
  g.translate(CX, CY - 14);
  g.scale(pop, pop);
  const size = burst.title.length > 5 ? 80 : 110;
  slanted(burst.title, 0, 0, size, burst.color, INK);
  g.restore();
  if (burst.sub) {
    const p = outCubic(clamp((t - 0.25) / 0.4, 0, 1));
    g.save();
    g.globalAlpha = p * out;
    g.font = `600 30px ${FONT}`;
    g.letterSpacing = "3px";
    g.textAlign = "center";
    g.textBaseline = "middle";
    g.fillStyle = "#ffffff";
    g.fillText(burst.sub, CX, CY + 66 + (1 - p) * 12);
    g.restore();
  }
}

function frame() {
  const now = performance.now();
  const dt = Math.min(0.1, (now - last) / 1000);
  last = now;
  const me = latest && latest.local;
  const live = me && me.onTrack !== false;

  const f = 1 - Math.exp(-dt * 8);
  ease.speed += ((live ? me.speedKmh || 0 : 0) - ease.speed) * f;
  ease.lean += ((live ? me.rollDeg || 0 : 0) - ease.lean) * f;
  ease.air += ((live && me.airborne ? 1 : 0) - ease.air) * (1 - Math.exp(-dt * 5));
  const s = clamp(ease.speed / 90, 0, 1);
  stripe += dt * (6 + 220 * s);
  chase = (chase + dt * (3 + 60 * s)) % TICKS;

  if (!burst && queue.length) startBurst(now);
  background(now, s);
  // the plate steps back while a burst plays, and is back by its end
  const bt = burst ? (now - burst.t0) / 1000 : 0;
  const dim = !burst ? 0 : bt < 0.3 ? outCubic(bt / 0.3) : clamp((BURST_S - bt) / 0.5, 0, 1);
  plate(me, now, dim);
  nameBar(me, dim);
  sideLines(latest, dim);
  if (burst) {
    g.fillStyle = `rgba(10,12,15,${0.75 * dim})`;
    g.fillRect(0, 0, W, H);
    drawBurst(now);
  }
  mxb.display.draw(CHANNEL, c).catch(() => {});
}

mxb.game.read().then((s) => (latest = s)).catch(() => {});
mxb.game.subscribe((s) => (latest = s), { rate: 20 });
mxb.game.onEvent((e) => {
  const me = latest && latest.local;
  if (e.type === "lap" && e.local) {
    const best = e.best && e.lap > 1;   // the first lap is always the best so far
    celebrate(best ? "best" : "lap", best ? "BEST LAP" : `LAP ${e.lap}`, e.valid === false ? "CUT" : fmt(e.timeMs));
  } else if (e.type === "holeshot" && me && e.name === me.name) {
    celebrate("holeshot", "HOLESHOT", "");
  } else if (e.type === "overtake" && e.local && e.place === 1) {
    celebrate("p1", "P1", "LEADING");
  }
});
setInterval(frame, 1000 / 30);

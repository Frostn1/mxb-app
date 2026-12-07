// Display: Metrics Dash. Draws a dash with a canvas and puts it on every frost_custom1 part of
// your bike or gear model in the game:
//   mxb.game.subscribe(fn, { rate })  live telemetry (needs game.read)
//   mxb.display.draw(channel, canvas) the canvas onto frost_custom<channel> parts (display.write)

const CHANNEL = 1;
const c = document.getElementById("dash");
const g = c.getContext("2d");
const W = c.width, H = c.height;

const fmt = (ms) => {
  if (!(ms > 0)) return "-:--.---";
  const m = Math.floor(ms / 60000);
  return `${m}:${((ms % 60000) / 1000).toFixed(3).padStart(6, "0")}`;
};
const gap = (ms) => (ms == null ? "" : `${ms >= 0 ? "+" : "-"}${(Math.abs(ms) / 1000).toFixed(2)}`);

function draw(s) {
  const me = s && s.local;
  g.fillStyle = "#07090b";
  g.fillRect(0, 0, W, H);
  if (!me) {
    g.fillStyle = "#8a93a0";
    g.font = "bold 40px monospace";
    g.textAlign = "center";
    g.fillText("WAITING", W / 2, H / 2 + 14);
    return;
  }
  // rpm bar: 24 segments, green, amber, red; the whole bar flashes at the shift point
  const bike = me.bike || {};
  const max = bike.limiterRpm || bike.maxRpm || 14000;
  const shift = bike.shiftRpm || max * 0.92;
  const frac = Math.max(0, Math.min(1, (me.rpm || 0) / max));
  const flash = me.rpm >= shift && Math.floor(Date.now() / 80) % 2 === 0;
  for (let i = 0; i < 24; i++) {
    const on = i / 24 < frac;
    const t = i / 23;
    const col = t < 0.6 ? "#2bd46b" : t < 0.85 ? "#ffb020" : "#ff3b30";
    g.fillStyle = flash ? "#4aa3ff" : on ? col : "#1b2026";
    g.fillRect(12 + i * 20.5, 10, 17, 34);
  }
  // gear, big
  g.textAlign = "center";
  g.fillStyle = "#ffffff";
  g.font = "bold 150px monospace";
  g.fillText(me.gear > 0 ? String(me.gear) : "N", 96, 200);
  // speed
  g.textAlign = "right";
  g.font = "bold 64px monospace";
  g.fillText(String(Math.round(me.speedKmh || 0)), 380, 118);
  g.fillStyle = "#8a93a0";
  g.font = "bold 22px monospace";
  g.fillText("KM/H", 470, 118);
  // lap time
  g.fillStyle = "#ffffff";
  g.font = "bold 44px monospace";
  g.fillText(fmt(me.lap && me.lap.currentMs), 500, 178);
  // place and the gap to the rider ahead, from the timing screen
  const riders = (s.riders || []).filter((r) => r.active && r.place > 0).sort((a, b) => a.place - b.place);
  const mine = riders.find((r) => r.local);
  let line = "";
  if (mine) {
    const ahead = riders.find((r) => r.place === mine.place - 1);
    line = `P${mine.place}/${riders.length}`;
    if (ahead && mine.gapLaps === 0 && ahead.gapLaps === 0) line += `  ${gap(mine.gapMs - ahead.gapMs)}`;
  }
  g.fillStyle = "#4aa3ff";
  g.font = "bold 34px monospace";
  g.fillText(line || `LAP ${((me.lap && me.lap.completed) || 0) + 1}`, 500, 232);
}

let latest = null;
mxb.game.read().then((s) => (latest = s)).catch(() => {});
mxb.game.subscribe((s) => (latest = s), { rate: 20 });
setInterval(() => {
  draw(latest);
  mxb.display.draw(CHANNEL, c).catch(() => {});
}, 50);

// Display: Rev Limiter. A shift-light bar on every frost_custom5 part of your bike model: it fills
// with rpm up to the bike's own rev limit (bike.limiterRpm, from its engine data) and flashes
// while you sit on the limiter. Same telemetry as the Metrics Dash.

const CHANNEL = 5;
const LIGHTS = 16;
const c = document.getElementById("rev");
const g = c.getContext("2d");
const W = c.width, H = c.height;

let hitAt = 0;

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
  const bike = me.bike || {};
  const limit = bike.limiterRpm || bike.maxRpm || 14000;
  const rpm = me.rpm || 0;
  // the limiter cuts and catches a few times a second: hold the flash between the touches
  if (rpm >= limit * 0.985) hitAt = Date.now();
  const limiting = Date.now() - hitAt < 250;
  const blink = limiting && Math.floor(Date.now() / 80) % 2 === 0;
  if (blink) {
    g.fillStyle = "#3a0806";
    g.fillRect(0, 0, W, H);
  }

  const frac = Math.max(0, Math.min(1, rpm / limit));
  const step = (W - 24) / LIGHTS;
  for (let i = 0; i < LIGHTS; i++) {
    const t = i / (LIGHTS - 1);
    const col = t < 0.6 ? "#2bd46b" : t < 0.85 ? "#ffb020" : "#ff3b30";
    g.fillStyle = limiting ? (blink ? "#ff3b30" : "#ffffff") : (i + 0.5) / LIGHTS < frac ? col : "#1b2026";
    g.fillRect(12 + i * step + 2, 12, step - 4, 64);
  }

  g.fillStyle = limiting && !blink ? "#ff3b30" : "#ffffff";
  g.textAlign = "center";
  g.font = "bold 150px monospace";
  g.fillText(me.gear > 0 ? String(me.gear) : "N", 110, 240);
  g.textAlign = "right";
  g.font = "bold 84px monospace";
  g.fillText(String(Math.round(rpm / 10) * 10), 496, 182);
  g.fillStyle = limiting ? "#ff3b30" : "#8a93a0";
  g.font = "bold 26px monospace";
  g.fillText(limiting ? "LIMITER" : `RPM  LIMIT ${limit}`, 496, 230);
}

let latest = null;
mxb.game.read().then((s) => (latest = s)).catch(() => {});
mxb.game.subscribe((s) => (latest = s), { rate: 30 });
setInterval(() => {
  draw(latest);
  mxb.display.draw(CHANNEL, c).catch(() => {});
}, 33);

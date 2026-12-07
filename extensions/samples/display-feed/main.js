// Display: Feed. A social feed being thumb-scrolled on a tablet, drawn 30 times a second onto
// every frost_custom5 part in the game (the tablet on the FROST_VIDEO sample bike).

const CHANNEL = 5;
const v = document.getElementById("clip");
v.play().catch(() => {});
setInterval(() => {
  if (v.paused) v.play().catch(() => {});
  if (v.readyState >= 2) mxb.display.draw(CHANNEL, v).catch(() => {});
}, 33);

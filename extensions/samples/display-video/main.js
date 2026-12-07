// Display: Video Player. Plays one of the page's clips onto every frost_custom5 part in the game
// (the tablet), 30 times a second. Each clip is a screen of its own: ] and [ in the game step
// through them along with the other extensions drawing on the tablet, and the app shows the
// clip's name for a moment. The clips are <video> tags in main.html: the app packs only files
// named there, so a src set from here would load nothing.

const CHANNEL = 5;
const CLIPS = Array.from(document.querySelectorAll("video.clip"));
let current = -1;

mxb.display.onScreen(({ channel, index }) => {
  if (channel !== CHANNEL) return;
  if (current >= 0) CLIPS[current].pause();
  current = index;
  if (current >= 0) CLIPS[current].play().catch(() => {});
});
mxb.display.screens(CHANNEL, CLIPS.map((v) => v.dataset.title));

setInterval(() => {
  if (current < 0) return;
  const v = CLIPS[current];
  if (v.paused) v.play().catch(() => {});
  if (v.readyState >= 2) mxb.display.draw(CHANNEL, v).catch(() => {});
}, 33);

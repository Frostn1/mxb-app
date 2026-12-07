// Display: Web. The page in this extension's settings, live on the tablet (frost_custom5): MXB
// App loads it in a hidden browser, and each mxb.display.page call draws it as it looks now.
// While another screen is showing, the calls resolve false and the app unloads the page.

const CHANNEL = 5;
let url = "";
let busy = false;
let lastError = "";

mxb.display.screens(CHANNEL, ["Web"]);
// The address as typed in the settings: "youtube.com" is taken as https://youtube.com. A new
// address shows on the next frame; the app keeps the setting for next time.
const use = (s) => {
  const u = String(s.url ?? "").trim();
  url = !u || /^https?:\/\//i.test(u) ? u : "https://" + u;
};
mxb.settings.get().then(use);
mxb.settings.onChange(use);

// When there's no page to show, a plain card says why instead of leaving the last picture up.
const card = document.createElement("canvas");
card.width = 512;
card.height = 256;
const note = (title, line) => {
  const g = card.getContext("2d");
  g.fillStyle = "#121212";
  g.fillRect(0, 0, 512, 256);
  g.textAlign = "center";
  g.fillStyle = "#f2f2f2";
  g.font = "600 30px system-ui, sans-serif";
  g.fillText(title, 256, 118, 470);
  g.fillStyle = "#9a9a9a";
  g.font = "20px system-ui, sans-serif";
  g.fillText(line, 256, 156, 470);
  return mxb.display.draw(CHANNEL, card).catch(() => {});
};

setInterval(() => {
  if (busy) return;
  busy = true;
  (url ? mxb.display.page(CHANNEL, url) : note("Web", "Type a web address in Display: Web's settings"))
    .then(() => (lastError = ""))
    .catch((e) => {
      const why = String(e?.message ?? e);
      // Once per new error, not 30 times a second.
      if (why !== lastError) console.error((lastError = why));
      return note(url.replace(/^https?:\/\//i, "").split("/")[0], why);
    })
    .finally(() => (busy = false));
}, 33);

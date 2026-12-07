// Display: Meme. An image from the package onto every frost_custom3 part in the game.
//
// An animated GIF is decoded here, frame by frame with its own timing (ImageDecoder), because
// this frame runs hidden and a browser doesn't animate images nobody can see. A still picture
// just goes out as it is.

const CHANNEL = 3;
const img = document.getElementById("meme");

function bytesOf(dataUrl) {
  const b64 = dataUrl.slice(dataUrl.indexOf(",") + 1);
  const bin = atob(b64);
  const out = new Uint8Array(bin.length);
  for (let i = 0; i < bin.length; i++) out[i] = bin.charCodeAt(i);
  return out;
}

async function animate() {
  const decoder = new ImageDecoder({ data: bytesOf(img.src), type: "image/gif" });
  await decoder.tracks.ready;
  const count = decoder.tracks.selectedTrack.frameCount;
  for (let i = 0; ; i = (i + 1) % count) {
    const { image } = await decoder.decode({ frameIndex: i });
    await mxb.display.draw(CHANNEL, image).catch(() => {});
    const ms = Math.max(20, (image.duration || 100000) / 1000);
    image.close();
    await new Promise((r) => setTimeout(r, ms));
  }
}

function still() {
  setInterval(() => mxb.display.draw(CHANNEL, img).catch(() => {}), 500);
}

function start() {
  if (typeof ImageDecoder === "function" && img.src.startsWith("data:image/gif")) animate().catch(still);
  else still();
}

// Not img.decode(): in a hidden frame its promise never settles.
if (img.complete) start();
else img.addEventListener("load", start, { once: true });

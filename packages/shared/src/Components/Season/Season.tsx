import { useContext, useEffect, useRef, useSyncExternalStore } from "react";
import { Music, SkipForward } from "lucide-react";
import { I18nContext } from "../../i18n/context";
import { en } from "../../i18n/base/en";
import { isChristmas } from "../../lib/season";

const FLAKES = 60;
/** Slow flakes don't need the display's refresh rate; 30 fps halves the work on a 60 Hz screen. */
const FRAME_MS = 1000 / 30;

/**
 * The seasonal layer, mounted as the first child of an app's `<main>`. From Dec 1 to Jan 6 it marks
 * `<html data-season="christmas">`, which `christmas/christmas.css` keys the look off, and snows on
 * `<main>`'s ground. The canvas is fixed to `<main>`'s box rather than inside its scroll, and
 * stops whenever the window is hidden or the system asks for reduced motion.
 */
export default function Season() {
  const ref = useRef<HTMLCanvasElement>(null);
  useEffect(() => {
    const canvas = ref.current;
    const main = canvas?.parentElement;
    const ctx = canvas?.getContext("2d");
    if (!canvas || !main || !ctx) return;
    const root = document.documentElement;
    root.dataset.season = "christmas";
    const reduce = window.matchMedia("(prefers-reduced-motion: reduce)");
    const flakes = Array.from({ length: FLAKES }, () => ({
      x: Math.random(),
      y: Math.random(),
      r: 0.6 + Math.random() * 1.6,
      sway: Math.random() * Math.PI * 2,
    }));
    let w = 0;
    let h = 0;
    let frame = 0;
    let last = 0;

    const fit = () => {
      const box = main.getBoundingClientRect();
      const dpr = Math.min(window.devicePixelRatio, 1.5);
      Object.assign(canvas.style, {
        left: `${box.left}px`,
        top: `${box.top}px`,
        width: `${box.width}px`,
        height: `${box.height}px`,
      });
      w = box.width;
      h = box.height;
      canvas.width = Math.round(w * dpr);
      canvas.height = Math.round(h * dpr);
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    };

    const draw = (now: number) => {
      frame = requestAnimationFrame(draw);
      if (now - last < FRAME_MS) return;
      const dt = Math.min(now - last, 100) / 1000;
      last = now;
      ctx.clearRect(0, 0, w, h);
      ctx.fillStyle = root.classList.contains("dark") ? "rgba(255,255,255,0.5)" : "rgba(96,116,148,0.35)";
      ctx.beginPath();
      for (const f of flakes) {
        // Bigger flakes are nearer, so they fall faster: 15–35 px/s.
        f.y += ((f.r * 12 + 8) * dt) / h;
        f.sway += dt * 0.6;
        if (f.y > 1.02) {
          f.y = -0.02;
          f.x = Math.random();
        }
        const x = f.x * w + Math.sin(f.sway) * 12;
        const y = f.y * h;
        ctx.moveTo(x + f.r, y);
        ctx.arc(x, y, f.r, 0, Math.PI * 2);
      }
      ctx.fill();
    };

    const run = () => {
      cancelAnimationFrame(frame);
      ctx.clearRect(0, 0, w, h);
      if (document.hidden || reduce.matches) return;
      last = 0;
      frame = requestAnimationFrame(draw);
    };

    const resize = new ResizeObserver(fit);
    resize.observe(main);
    document.addEventListener("visibilitychange", run);
    reduce.addEventListener("change", run);
    fit();
    run();
    return () => {
      cancelAnimationFrame(frame);
      resize.disconnect();
      document.removeEventListener("visibilitychange", run);
      reduce.removeEventListener("change", run);
      delete root.dataset.season;
    };
  }, []);
  return isChristmas(new Date()) ? <canvas ref={ref} aria-hidden className="season-snow" /> : null;
}

/** Whatever is in `christmas/carols/`, in file-name order. See the CREDITS file beside them. */
const CAROLS = Object.entries(
  import.meta.glob<string>("../../christmas/carols/*.{ogg,opus,mp3}", { eager: true, query: "?url", import: "default" }),
)
  .sort(([a], [b]) => a.localeCompare(b))
  .map(([path, url]) => ({
    url,
    title: path.replace(/^.*\/(\d+-)?|\.\w+$/g, "").replace(/-/g, " ").replace(/\b\w/g, (c) => c.toUpperCase()),
  }));

/** The carol playing or next up. Per session only: a fresh launch starts silent at the first. */
const CAROL_KEY = "frost-carol";
const carolIndex = () => Number(sessionStorage.getItem(CAROL_KEY)) % CAROLS.length || 0;

// One player for the window, outside React: MXB App swaps its title bar between two layouts,
// and a player per mounted button would cut out or play twice.
let audio: HTMLAudioElement | null = null;
const listeners = new Set<() => void>();
const subscribe = (listener: () => void) => {
  listeners.add(listener);
  return () => void listeners.delete(listener);
};
const playing = () => (audio && !audio.paused ? carolIndex() : -1);

function play(index: number) {
  sessionStorage.setItem(CAROL_KEY, String(index % CAROLS.length));
  if (!audio) {
    audio = new Audio();
    // No app has a music or master volume to follow, so half.
    audio.volume = 0.5;
    const notify = () => listeners.forEach((listener) => listener());
    audio.addEventListener("play", notify);
    audio.addEventListener("pause", notify);
    audio.addEventListener("ended", () => play(carolIndex() + 1));
  }
  audio.src = CAROLS[carolIndex()].url;
  void audio.play();
}

/** Stopping moves on, so the next press plays the next carol. */
function stop() {
  audio?.pause();
  sessionStorage.setItem(CAROL_KEY, String((carolIndex() + 1) % CAROLS.length));
}

/** The title bar's carol button during the season: play, stop, and skip while playing. Never autoplays. */
export function CarolButton() {
  const now = useSyncExternalStore(subscribe, playing);
  // MXB Servers has no shared i18n provider; it is English throughout.
  const t = useContext(I18nContext)?.t ?? ((key: string) => en[key as keyof typeof en]);
  if (!CAROLS.length || !isChristmas(new Date())) return null;
  const on = now >= 0;
  const button = "grid size-[30px] shrink-0 cursor-default place-items-center transition-colors hover:text-foreground";
  return (
    <>
      {on && (
        <button type="button" onClick={() => play(now + 1)} title={t("carols.next")} aria-label={t("carols.next")} className={`${button} text-muted-foreground`}>
          <SkipForward className="size-4" />
        </button>
      )}
      <button
        type="button"
        onClick={() => (on ? stop() : play(carolIndex()))}
        title={on ? `${t("carols.stop")} · ${CAROLS[now].title}` : t("carols.play")}
        aria-label={on ? t("carols.stop") : t("carols.play")}
        aria-pressed={on}
        className={`${button} ${on ? "text-[var(--xmas-red)]" : "text-muted-foreground"}`}
      >
        <Music className="size-4" />
      </button>
    </>
  );
}

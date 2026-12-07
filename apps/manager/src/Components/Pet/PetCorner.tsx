import { useEffect, useRef, useState, useSyncExternalStore, type PointerEvent as ReactPointerEvent } from "react";
import { invoke } from "@tauri-apps/api/core";
import { X } from "lucide-react";
import { toast } from "sonner";
import Pip, { PIP_COLORS, PIP_HATS, type PipColor, type PipFace, type PipHat } from "@frost/shared/Components/Pet/Pip";
import { useT } from "@/i18n";

/**
 * Pip idling in the bottom-right corner: breathing, blinking, looking about, asleep after a
 * couple of minutes with nobody at the app, happy when clicked. The free pet; the same one runs
 * Coach's line in game.
 *
 * Under the toasts and the support prompt (z-40 against their z-50), and only Pip itself takes
 * the mouse, so it never blocks what is behind its corner. It steps out of the way while any
 * dialog is open (a dialog's buttons sit in the same corner), can be dragged to another
 * corner, and its × or Settings → Appearance hides it. The switch also reaches FrostMod, so
 * Pip rides along in game (`pet=` in frostmod_radar.cfg).
 */

const KEY = "mxb.pet";
const CORNER_KEY = "mxb.pet.corner";
const EVENT = "mxb-pet-change";
const LOOK_KEY = "mxb.pet.look";
const SLEEP_AFTER_MS = 120_000;
const DRAG_PX = 6;

type Corner = "br" | "bl" | "tr" | "tl";
const CORNER_CLASS: Record<Corner, string> = {
  br: "bottom-3 right-4",
  bl: "bottom-3 left-4",
  tr: "top-14 right-4",
  tl: "top-14 left-4",
};

function readCorner(): Corner {
  try {
    const v = localStorage.getItem(CORNER_KEY);
    return v === "bl" || v === "tr" || v === "tl" ? v : "br";
  } catch {
    return "br";
  }
}

/** The app's pet switch, passed to FrostMod so Pip rides along in game. Best effort. The look
 *  follows it: petbike= is only written while pet= is on. */
function syncGamePet(on: boolean, first: boolean) {
  void invoke("set_game_pet", { on, first })
    .catch(() => {})
    .then(() => syncGameLook(readLook()));
}

export type PipSize = "s" | "m" | "l";
/** Where Pip rides in game: a corner of the screen (2D), or on the bike in 3D. */
export type PipRide = "screen" | "bars" | "front" | "rear";
export const PIP_RIDES: PipRide[] = ["screen", "bars", "front", "rear"];
export const PIP_SIZES: PipSize[] = ["s", "m", "l"];
export const PIP_NAME_MAX = 16;

/** How Pip looks: picked in Settings → Appearance → Pip, kept per machine, and passed on to
 *  FrostMod so the in-game Pip matches (petcolor= pethat= petsize= petname= petnameshow=). */
export interface PetLook {
  color: PipColor;
  hat: PipHat;
  size: PipSize;
  name: string;
  /** Show the name under Pip in game too (in the app it shows on hover). */
  nameInGame: boolean;
  /** Where it rides in game (FrostMod `petbike=`: 0 screen, 1 bars, 2 front fender, 3 rear). */
  ride: PipRide;
}

export const DEFAULT_LOOK: PetLook = { color: "yellow", hat: "none", size: "m", name: "", nameInGame: false, ride: "screen" };

/** Size of Pip in the app's corner, in px. */
export const PIP_PX: Record<PipSize, number> = { s: 48, m: 64, l: 84 };

function readLook(): PetLook {
  try {
    const v = JSON.parse(localStorage.getItem(LOOK_KEY) ?? "null") as Partial<PetLook> | null;
    if (!v || typeof v !== "object") return DEFAULT_LOOK;
    return {
      color: PIP_COLORS.includes(v.color as PipColor) ? (v.color as PipColor) : "yellow",
      hat: PIP_HATS.includes(v.hat as PipHat) ? (v.hat as PipHat) : "none",
      size: PIP_SIZES.includes(v.size as PipSize) ? (v.size as PipSize) : "m",
      name: typeof v.name === "string" ? v.name.slice(0, PIP_NAME_MAX) : "",
      nameInGame: v.nameInGame === true,
      ride: PIP_RIDES.includes(v.ride as PipRide) ? (v.ride as PipRide) : "screen",
    };
  } catch {
    return DEFAULT_LOOK;
  }
}

/** The look as FrostMod numbers it. Best effort, like the switch. */
function syncGameLook(l: PetLook) {
  void invoke("set_game_pet_look", {
    color: PIP_COLORS.indexOf(l.color),
    hat: PIP_HATS.indexOf(l.hat),
    size: PIP_SIZES.indexOf(l.size),
    name: l.name.trim(),
    showName: l.nameInGame,
    bike: PIP_RIDES.indexOf(l.ride),
  }).catch(() => {});
}

let lookCache: { raw: string | null; look: PetLook } | null = null;
function lookSnapshot(): PetLook {
  let raw: string | null = null;
  try {
    raw = localStorage.getItem(LOOK_KEY);
  } catch {
    // No storage.
  }
  if (!lookCache || lookCache.raw !== raw) lookCache = { raw, look: readLook() };
  return lookCache.look;
}

/** Pip's look, live across the window (the Settings preview and the corner). */
export function usePetLook(): [PetLook, (patch: Partial<PetLook>) => void] {
  const look = useSyncExternalStore((cb) => {
    window.addEventListener(EVENT, cb);
    window.addEventListener("storage", cb);
    return () => {
      window.removeEventListener(EVENT, cb);
      window.removeEventListener("storage", cb);
    };
  }, lookSnapshot);
  const set = (patch: Partial<PetLook>) => {
    const next = { ...lookSnapshot(), ...patch };
    next.name = next.name.slice(0, PIP_NAME_MAX);
    try {
      localStorage.setItem(LOOK_KEY, JSON.stringify(next));
    } catch {
      lookCache = { raw: null, look: next };
    }
    window.dispatchEvent(new Event(EVENT));
    syncGameLook(next);
  };
  return [look, set];
}

/** True while a dialog is open anywhere in the window. */
function useDialogOpen(): boolean {
  const [open, setOpen] = useState(false);
  useEffect(() => {
    const check = () =>
      setOpen(!!document.querySelector('[role="dialog"], [role="alertdialog"], [aria-modal="true"]'));
    check();
    const mo = new MutationObserver(check);
    mo.observe(document.body, { childList: true, subtree: true, attributes: true, attributeFilter: ["role", "aria-modal"] });
    return () => mo.disconnect();
  }, []);
  return open;
}

function read(): boolean {
  try {
    return localStorage.getItem(KEY) !== "off";
  } catch {
    return true;
  }
}

/** Whether Pip shows. On until turned off; kept per machine. */
export function usePetOn(): [boolean, (on: boolean) => void] {
  const on = useSyncExternalStore(
    (cb) => {
      window.addEventListener(EVENT, cb);
      window.addEventListener("storage", cb);
      return () => {
        window.removeEventListener(EVENT, cb);
        window.removeEventListener("storage", cb);
      };
    },
    read,
  );
  const set = (v: boolean) => {
    try {
      localStorage.setItem(KEY, v ? "on" : "off");
    } catch {
      // No storage: it still changes for this run.
    }
    window.dispatchEvent(new Event(EVENT));
    syncGamePet(v, false);
  };
  return [on, set];
}

export default function PetCorner() {
  const t = useT();
  const [on, setOn] = usePetOn();
  const [petLook] = usePetLook();
  const px = PIP_PX[petLook.size];
  const dialogOpen = useDialogOpen();
  const [corner, setCorner] = useState<Corner>(readCorner);
  const [drag, setDrag] = useState<{ x: number; y: number } | null>(null);
  const dragFrom = useRef<{ x: number; y: number; moved: boolean } | null>(null);
  const [face, setFace] = useState<PipFace>("idle");
  const [look, setLook] = useState(0);
  const [hearts, setHearts] = useState<number[]>([]);
  const lastActive = useRef(Date.now());
  const happyUntil = useRef(0);

  useEffect(() => {
    if (!on) return;
    const wake = () => {
      lastActive.current = Date.now();
    };
    window.addEventListener("pointermove", wake);
    window.addEventListener("keydown", wake);
    let blinkUntil = 0;
    const id = window.setInterval(() => {
      const now = Date.now();
      if (now < happyUntil.current) return setFace("happy");
      if (now - lastActive.current > SLEEP_AFTER_MS) return setFace("sleep");
      if (now >= blinkUntil && Math.random() < 0.06) blinkUntil = now + 150;
      setFace(now < blinkUntil ? "blink" : "idle");
      // Now and then a glance one way or the other.
      if (Math.random() < 0.01) setLook((Math.random() < 0.5 ? -1 : 1) * 6);
      else if (Math.random() < 0.03) setLook(0);
    }, 100);
    return () => {
      window.clearInterval(id);
      window.removeEventListener("pointermove", wake);
      window.removeEventListener("keydown", wake);
    };
  }, [on]);

  // Once per app start: tell FrostMod about the switch if it has never heard of it.
  useEffect(() => {
    syncGamePet(read(), true);
  }, []);

  if (!on || dialogOpen) return null;

  const onPointerDown = (e: ReactPointerEvent) => {
    if (e.button !== 0) return;
    dragFrom.current = { x: e.clientX, y: e.clientY, moved: false };
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
  };
  const onPointerMove = (e: ReactPointerEvent) => {
    const d = dragFrom.current;
    if (!d) return;
    if (!d.moved && Math.hypot(e.clientX - d.x, e.clientY - d.y) < DRAG_PX) return;
    d.moved = true;
    setDrag({ x: e.clientX, y: e.clientY });
  };
  const onPointerUp = (e: ReactPointerEvent) => {
    const d = dragFrom.current;
    dragFrom.current = null;
    setDrag(null);
    if (!d) return;
    if (!d.moved) return pet();
    // Dropped: the nearest corner.
    const right = e.clientX > window.innerWidth / 2;
    const bottom = e.clientY > window.innerHeight / 2;
    const c: Corner = bottom ? (right ? "br" : "bl") : right ? "tr" : "tl";
    setCorner(c);
    try {
      localStorage.setItem(CORNER_KEY, c);
    } catch {
      // No storage: it still moves for this run.
    }
  };

  const hide = () => {
    setOn(false);
    toast(t("pet.hidden"));
  };

  const pet = () => {
    happyUntil.current = Date.now() + 1500;
    lastActive.current = Date.now();
    setFace("happy");
    const id = Date.now();
    setHearts((h) => [...h, id]);
    window.setTimeout(() => setHearts((h) => h.filter((x) => x !== id)), 1100);
  };

  return (
    <div
      className={`group pointer-events-none fixed z-40 select-none ${drag ? "" : CORNER_CLASS[corner]}`}
      style={{ width: px, height: px, ...(drag ? { left: drag.x - px / 2, top: drag.y - px / 2 } : {}) }}
    >
      <style>{`
        @keyframes pip-breathe { 0%,100% { transform: scale(1,1) } 50% { transform: scale(1.03,0.97) } }
        @keyframes pip-heart { from { transform: translateY(0); opacity: 1 } to { transform: translateY(-40px); opacity: 0 } }
      `}</style>
      {face === "sleep" && (
        <span className="absolute -top-3 right-0 text-[12px] font-extrabold text-muted-foreground">z z</span>
      )}
      {hearts.map((id) => (
        <span key={id} className="absolute -top-1 left-1/2 text-[15px] text-[#ff4d6d]" style={{ animation: "pip-heart 1s ease-out forwards" }}>
          ♥
        </span>
      ))}
      <button
        type="button"
        aria-label={t("pet.hide")}
        title={t("pet.hide")}
        onClick={hide}
        className="pointer-events-auto absolute -right-1 -top-1 z-10 hidden size-5 items-center justify-center rounded-full bg-muted text-muted-foreground shadow hover:text-foreground group-hover:flex"
      >
        <X className="size-3" />
      </button>
      <button
        type="button"
        aria-label={petLook.name.trim() || "Pip"}
        onPointerDown={onPointerDown}
        onPointerMove={onPointerMove}
        onPointerUp={onPointerUp}
        // Keyboard: Enter / Space pets it too (a mouse click is handled on pointer up).
        onClick={(e) => {
          if (e.detail === 0) pet();
        }}
        onPointerCancel={() => {
          dragFrom.current = null;
          setDrag(null);
        }}
        className={`pointer-events-auto block size-full transition-transform duration-300 ${drag ? "cursor-grabbing" : "cursor-grab"}`}
        style={{ transform: `translateX(${look}px)` }}
      >
        <span className="block size-full origin-bottom" style={{ animation: "pip-breathe 2.4s ease-in-out infinite" }}>
          <Pip face={face} color={petLook.color} hat={petLook.hat} className="size-full" />
        </span>
      </button>
      {petLook.name.trim() && !drag && (
        <span className="absolute left-1/2 top-full -mt-1.5 hidden -translate-x-1/2 whitespace-nowrap rounded-full bg-popover px-2 py-0.5 text-[11px] font-semibold leading-none text-popover-foreground shadow group-hover:block">
          {petLook.name.trim()}
        </span>
      )}
    </div>
  );
}

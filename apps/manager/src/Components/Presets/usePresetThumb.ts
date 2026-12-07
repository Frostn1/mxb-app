import { useEffect, useMemo, useRef, useState } from "react";
import type { Preset } from "@frost/shared/types";
import type { Scans } from "@frost/shared/lib/presets";
import { getPresetThumb, presetThumbKey } from "./presetThumbs";
import { thumbQueue } from "./presetThumbQueue";
import { usePresetScene } from "./usePresetScene";

export function usePresetThumb(preset: Preset, bike: string, scans: Scans | null, active: boolean) {
  const scene = usePresetScene(preset.loadout, bike, scans);
  const { showBike, variant, tyres } = scene;
  const key = useMemo(() => presetThumbKey(preset.loadout, showBike ? bike : "", variant, tyres), [preset.loadout, bike, showBike, variant, tyres]);
  const ref = useRef<HTMLButtonElement>(null);
  const [visible, setVisible] = useState(false);
  const [src, setSrc] = useState<string | null>(null);
  const [state, setState] = useState<"idle" | "pending" | "ready" | "failed">("idle");
  useEffect(() => {
    const node = ref.current;
    if (!node || !active) return;
    const observer = new IntersectionObserver(([entry]) => entry.isIntersecting && setVisible(true), { rootMargin: "100px" });
    observer.observe(node);
    return () => observer.disconnect();
  }, [active]);
  useEffect(() => {
    setSrc(null);
    setState("idle");
    if (!active || !visible) return;
    let alive = true;
    setState("pending");
    void getPresetThumb(key).then((cached) => {
      if (!alive) return;
      if (cached) { setSrc(cached); setState("ready"); return; }
      thumbQueue.enqueue({ key, loadout: preset.loadout, bike, showBike, variant, tyres, done: (result) => { if (!alive) return; setSrc(result); setState(result ? "ready" : "failed"); } });
    });
    return () => { alive = false; };
  }, [active, visible, key, preset.loadout, bike, showBike, variant, tyres]);
  return { src, state, ref, hasIssues: scene.issues.length > 0 || scene.lockedBike || !bike };
}

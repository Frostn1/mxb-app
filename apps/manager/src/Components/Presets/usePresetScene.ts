import { useMemo } from "react";
import { useConfig } from "@frost/shared/Context/Config";
import { bikeLocked, pickedModel, previewIssues, type Scans } from "@frost/shared/lib/presets";
import { useGearPaints } from "@frost/shared/lib/useGearPaints";
import type { Loadout } from "@frost/shared/types";

function lookup<T>(map: Record<string, T> | undefined, bike: string): T | undefined {
  if (!map) return undefined;
  const hit = Object.keys(map).find((k) => k.toLowerCase() === bike.toLowerCase());
  return hit === undefined ? undefined : map[hit];
}

/**
 * The model to draw the bike as. A preset's swap that isn't installed for this bike can't be
 * applied, so the game keeps whatever model is on the bike now; draw that rather than nothing.
 */
function sceneVariant(bike: string, loadout: Loadout, scans: Scans | null): string {
  const picked = pickedModel(bike, loadout, scans);
  if (!scans || !loadout.modelSwap) return picked || "Stock";
  const installed = lookup(scans.modelSwaps, bike) ?? [];
  if (installed.some((v) => v.toLowerCase() === loadout.modelSwap.toLowerCase())) return picked;
  return lookup(scans.activeModel, bike) || "Stock";
}

export function usePresetScene(loadout: Loadout, bike: string, scans: Scans | null) {
  const { bikePreview } = useConfig();
  const { missingFor } = useGearPaints(loadout);
  const issues = useMemo(
    () => previewIssues(loadout, scans, (slot) => missingFor(slot, bike, scans)),
    [loadout, scans, missingFor, bike],
  );
  const lockedBike = bikeLocked(bike, scans);
  return {
    issues,
    lockedBike,
    showBike: bikePreview && !!bike && !lockedBike,
    variant: sceneVariant(bike, loadout, scans),
    tyres: scans?.tyres.find((name) => name.toLowerCase() === loadout.tyres.toLowerCase()) ?? "",
  };
}

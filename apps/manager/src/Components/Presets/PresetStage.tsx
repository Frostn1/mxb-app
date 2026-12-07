import { useEffect, useState } from "react";
import { ViewerPanel } from "@frost/shared/Components/Viewer/ViewerPanel";
import type { Loadout } from "@frost/shared/types";
import type { Scans } from "@frost/shared/lib/presets";
import { cn } from "@frost/shared/lib/utils";
import PresetIssues from "./PresetIssues";
import { usePresetScene } from "./usePresetScene";

export interface PresetStageProps {
  /** The look to draw, resolved exactly as the game would load it. */
  loadout: Loadout;
  /** The bike to stand beside the rider. Empty or absent draws the rider alone. */
  bike?: string;
  /** Install scans; null skips locked-bike and missing-content checks. */
  scans?: Scans | null;
  /** Show the missing-content chips under the viewer. */
  showIssues?: boolean;
  /** Viewer height and the like; defaults to the Presets page's 340px. */
  viewerClassName?: string;
  className?: string;
}

/** Read-only rider + bike stage. Used by Presets and anywhere else a loadout needs showing. */
export default function PresetStage({ loadout, bike = "", scans = null, showIssues = true, viewerClassName, className }: PresetStageProps) {
  const [shown, setShown] = useState(loadout);
  useEffect(() => {
    const timer = setTimeout(() => setShown(loadout), 250);
    return () => clearTimeout(timer);
  }, [loadout]);
  const scene = usePresetScene(shown, bike, scans);
  return <div className={cn("flex-none overflow-hidden rounded-xl border border-white/[0.07] bg-card/40", className)}>
    <ViewerPanel key={scene.showBike ? "pair" : "rider"} readOnly loadout={shown} riderOnly={!scene.showBike} bikeId={scene.showBike ? bike : undefined} bikeVariant={scene.variant} tyres={scene.tyres} className={cn("h-[340px] rounded-none border-0", viewerClassName)} />
    {showIssues && <PresetIssues loadout={shown} bike={bike} lockedBike={scene.lockedBike} issues={scene.issues} />}
  </div>;
}

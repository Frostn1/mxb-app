import { useEffect, useState } from "react";
import { Box, ExternalLink, X } from "lucide-react";
import { toast } from "sonner";
import { Button } from "@frost/shared/Components/ui/button";
import { Dialog, DialogClose, DialogContent, DialogTitle } from "@frost/shared/Components/ui/dialog";
import { ViewerPanel } from "@frost/shared/Components/Viewer/ViewerPanel";
import { launchStudio, studioInstall } from "@frost/shared/api/mods";
import type { Scans } from "@frost/shared/lib/presets";
import type { Preset } from "@frost/shared/types";
import { useT } from "@/i18n";
import PresetIssues from "./PresetIssues";
import { usePresetScene } from "./usePresetScene";

interface PresetPreviewProps {
  preset: Preset;
  /** The bike the Presets page is on. A loadout names no bike, so its livery is read here. */
  bike: string;
  scans: Scans | null;
  onClose: () => void;
}

/**
 * A saved preset in 3D: the bike with its model, livery and tyres, and the rider in the
 * preset's gear, as the game would dress them. Look only — orbit and zoom, nothing to edit.
 *
 * Its own chunk, loaded when somebody opens it: the viewer pulls in three.js and the list of
 * presets has no business waiting on that.
 */
export default function PresetPreview({ preset, bike, scans, onClose }: PresetPreviewProps) {
  const t = useT();
  const { loadout } = preset;
  const scene = usePresetScene(loadout, bike, scans);

  // Only offered where the Studio is actually installed — a link that can only fail isn't one.
  const [hasStudio, setHasStudio] = useState(false);
  useEffect(() => {
    let alive = true;
    studioInstall()
      .then((s) => alive && setHasStudio(!!s))
      .catch(() => alive && setHasStudio(false));
    return () => {
      alive = false;
    };
  }, []);

  const openStudio = () => {
    launchStudio("rider").catch((e) =>
      toast.error(t("presets.editInStudioFailed"), {
        description: String(e).replace(/^Error:\s*/, ""),
      }),
    );
  };

  return (
    <Dialog open onOpenChange={(o) => !o && onClose()}>
      <DialogContent
        showClose={false}
        className="flex h-[85vh] w-[92vw] max-w-none flex-col gap-0 overflow-hidden p-0 sm:max-w-none"
      >
        <div className="flex flex-none items-center justify-between gap-3 border-b border-border px-4 py-2.5">
          <div className="flex min-w-0 items-center gap-2">
            <Box className="size-4 flex-none text-muted-foreground" />
            <DialogTitle className="truncate text-sm font-medium">
              {bike ? `${preset.name} · ${bike}` : preset.name}
            </DialogTitle>
          </div>
          <div className="flex flex-none items-center gap-2">
            <span className="hidden text-[11px] text-faint sm:inline">
              {t("presets.previewReadOnly")}
            </span>
            {hasStudio && (
              <Button variant="ghost" size="sm" className="h-7" onClick={openStudio}>
                <ExternalLink className="size-3.5" />
                {t("presets.editInStudio")}
              </Button>
            )}
            <DialogClose className="rounded-md p-1 text-muted-foreground opacity-70 transition-opacity hover:opacity-100 focus:outline-none">
              <X className="size-4" />
              <span className="sr-only">{t("common.close")}</span>
            </DialogClose>
          </div>
        </div>

        <div className="flex min-h-0 flex-1 flex-col">
          <ViewerPanel
            readOnly
            loadout={loadout}
            riderOnly={!scene.showBike}
            bikeId={scene.showBike ? bike : undefined}
            bikeVariant={scene.variant}
            tyres={scene.tyres}
            className="min-h-0 flex-1 rounded-none border-0"
          />
        </div>

        <PresetIssues loadout={loadout} bike={bike} lockedBike={scene.lockedBike} issues={scene.issues} />
      </DialogContent>
    </Dialog>
  );
}

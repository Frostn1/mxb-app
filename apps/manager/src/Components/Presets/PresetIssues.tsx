import { AlertTriangle, Lock } from "lucide-react";
import type { Loadout } from "@frost/shared/types";
import type { PreviewIssue } from "@frost/shared/lib/presets";
import { useT } from "@/i18n";

export default function PresetIssues({ loadout, bike, lockedBike, issues }: {
  loadout: Loadout;
  bike: string;
  lockedBike: boolean;
  issues: PreviewIssue[];
}) {
  const t = useT();
  if (!issues.length && !lockedBike && bike) return null;
  return <ul className="flex flex-none flex-wrap gap-1.5 border-t border-border px-4 py-2.5 text-[11.5px]">
    {!bike && <li className="flex items-center gap-1.5 rounded-md bg-foreground/[0.05] px-2 py-1 text-muted-foreground"><AlertTriangle className="size-3.5" />{t("presets.previewNoBike")}</li>}
    {lockedBike && <li className="flex items-center gap-1.5 rounded-md bg-foreground/[0.05] px-2 py-1 text-muted-foreground"><Lock className="size-3.5" />{t("presets.previewBikeLocked", { bike })}</li>}
    {issues.map(({ slot, kind }) => <li key={slot.key} title={loadout[slot.key]} className={kind === "locked" ? "flex items-center gap-1.5 rounded-md bg-foreground/[0.05] px-2 py-1 text-muted-foreground" : "flex items-center gap-1.5 rounded-md bg-warning/10 px-2 py-1 text-warning"}>
      {kind === "locked" ? <Lock className="size-3.5" /> : <AlertTriangle className="size-3.5" />}
      {t(kind === "locked" ? "presets.previewLocked" : "presets.previewMissing", { part: t(slot.label) })}
    </li>)}
  </ul>;
}

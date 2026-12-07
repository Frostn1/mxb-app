import { useCallback, useEffect, useMemo, useState } from "react";
import { AlertTriangle, Check, ExternalLink, Search } from "lucide-react";
import { open } from "@tauri-apps/plugin-shell";
import { toast } from "sonner";
import {
  resolveQuickInstall,
  scanBikeTargets,
  scanLibrary,
  scanModelSwaps,
  scanRiderTargets,
  searchMods,
} from "@frost/shared/api/mods";
import type { ModDetail, ModSummary } from "@frost/shared/types";
import { Button } from "@frost/shared/Components/ui/button";
import { Badge } from "@frost/shared/Components/ui/badge";
import { useConfig } from "@frost/shared/Context/Config";
import { cn } from "@frost/shared/lib/utils";
import { useT } from "@/i18n";
import { useInstall } from "../../Context/Install";
import {
  detectRequiredModels,
  installedModelSwapNames,
  matchInstalled,
  modTypeFor,
  pickSearchResult,
  paidRequirementUrl,
  quickInstallFailureKeys,
  searchCategoryFor,
  searchQueriesFor,
  type InstalledModels,
  type RequiredModel,
} from "../../lib/requiredModels";
import { Panel } from "../ModPage/Panels";

export interface RequiredModelRow {
  requirement: RequiredModel;
  installedAs: string | null;
  installed: InstalledModels;
}

const EMPTY: InstalledModels = {
  bikes: [], helmets: [], boots: [], protection: [], riders: [], tyres: [],
};

/**
 * Take one snapshot of every place a prerequisite model can live. A failed area is treated as
 * unknown/empty independently, so an unreadable tyres folder cannot erase a helmet match. The
 * `refreshKey` is intentionally explicit: opening a page scans once, and callers can request a
 * fresh answer after the install queue or library changes instead of polling the filesystem.
 */
export function useRequiredModels(detail: ModDetail | null, refreshKey = 0): RequiredModelRow[] {
  const { active } = useInstall();
  const activeInstallCount = active.length;
  const requirements = useMemo(
    () => detail ? detectRequiredModels({ html: detail.descriptionHtml, title: detail.title, categories: detail.categories }) : [],
    [detail],
  );
  const [installed, setInstalled] = useState<InstalledModels>(EMPTY);

  useEffect(() => {
    if (!detail || requirements.length === 0) return;
    let cancelled = false;
    Promise.all([
      scanBikeTargets().catch(() => []),
      scanModelSwaps().catch(() => []),
      scanRiderTargets().catch(() => ({ helmets: [], boots: [], protection: [], animations: [], profiles: [] })),
      scanLibrary("mods/tyres").catch(() => []),
    ]).then(([bikes, swaps, rider, tyres]) => {
      if (cancelled) return;
      setInstalled({
        bikes: [...bikes, ...installedModelSwapNames(swaps)],
        helmets: rider.helmets,
        boots: rider.boots,
        protection: rider.protection,
        riders: rider.profiles,
        tyres: tyres.map((entry) => entry.name),
      });
    });
    return () => { cancelled = true; };
  }, [detail, detail?.slug, refreshKey, requirements.length, activeInstallCount]);

  return useMemo(
    () => requirements.map((requirement) => ({ requirement, installedAs: matchInstalled(requirement, installed), installed })),
    [requirements, installed],
  );
}

/** The same plain rows serve the full page and the compact install warning. Actions resolve
 * late through the normal quick-install path, so model destinations and mirrors behave exactly
 * like a card in Browse rather than growing a second installer here. */
export function RequiredModelRows({ rows, compact = false }: { rows: RequiredModelRow[]; compact?: boolean }) {
  const t = useT();
  const { game } = useConfig();
  const { startPendingInstall } = useInstall();
  const [finding, setFinding] = useState<string | null>(null);
  const [pickedTitles, setPickedTitles] = useState<Record<string, string>>({});

  const findAndInstall = useCallback(async (requirement: RequiredModel) => {
    setFinding(requirement.label);
    const categoryId = searchCategoryFor(requirement.kind);
    const modType = modTypeFor(requirement.kind);
    try {
      let results: ModSummary[] = [];
      let searchCount = 0;
      let hit: ModSummary | null = requirement.slug ? {
        id: 0,
        slug: requirement.slug,
        title: requirement.label,
        link: requirement.url ?? "",
        date: "",
        image: null,
        categoryId,
        author: null,
      } : null;
      if (!hit) {
        for (const query of searchQueriesFor(requirement).slice(0, 4)) {
          results = await searchMods(query, categoryId);
          searchCount++;
          hit = pickSearchResult(requirement, results);
          if (hit) break;
        }
      }
      if (!hit && requirement.kind === "tyres" && searchCount < 4) {
        results = await searchMods(requirement.slug ?? requirement.label, 0);
        hit = pickSearchResult(requirement, results);
      }
      if (!hit) {
        toast.error(t("requiredModels.notFound", { name: requirement.label }), {
          duration: 8000,
          action: {
            label: t("requiredModels.searchSite"),
            onClick: () => void open(`https://mxb-mods.com/?s=${encodeURIComponent(requirement.label)}`),
          },
        });
        return;
      }
      const result = hit;
      setPickedTitles((current) => ({ ...current, [`${requirement.kind}:${requirement.label}`]: result.title }));
      startPendingInstall({
        slug: result.slug,
        title: result.title,
        subpath: modType.installSubpath,
        resolve: async () => {
          const resolved = await resolveQuickInstall(result.slug, modType, game, categoryId);
          if (resolved.ok) return { ...resolved.params, categoryId };
          const failure = quickInstallFailureKeys(resolved.reason);
          toast.error(t(failure.title, { title: resolved.title }), failure.description ? {
            description: t(failure.description, { host: resolved.host ?? "" }),
          } : undefined);
          return null;
        },
      });
      toast.success(t("requiredModels.installing", { name: requirement.label }));
    } catch (error) {
      toast.error(t("requiredModels.notFound", { name: requirement.label }), {
        description: String(error),
        duration: 8000,
      });
    } finally {
      setFinding(null);
    }
  }, [game, startPendingInstall, t]);

  return (
    <div className={cn("flex flex-col", compact ? "gap-2" : "divide-y divide-border")}>
      {rows.map(({ requirement, installedAs, installed }) => {
        const key = `${requirement.kind}:${requirement.label}`;
        const pickedTitle = pickedTitles[key];
        const displayedAs = installedAs ?? (pickedTitle
          ? matchInstalled({ ...requirement, label: pickedTitle }, installed)
          : null);
        return (
        <div key={`${requirement.kind}:${requirement.label}`} className={cn("flex items-center gap-2.5", !compact && "py-2.5 first:pt-0 last:pb-0")}>
          {displayedAs
            ? <Check className="size-3.5 flex-none text-success" />
            : <AlertTriangle className="size-3.5 flex-none text-warning" />}
          <div className="min-w-0 flex-1">
            <div className="text-[12px] font-medium leading-snug">
              {t("requiredModels.needs", { name: requirement.label })}
            </div>
            <div className="mt-1 flex flex-wrap items-center gap-x-2 gap-y-0.5">
              <Badge variant={displayedAs ? "success" : "warning"}>{t(`requiredModels.kind.${requirement.kind}`)}</Badge>
              <span className={cn("text-[10.5px]", displayedAs ? "text-success" : "text-warning")}>
                {displayedAs ? t("requiredModels.installedAs", { name: displayedAs }) : t("requiredModels.notInstalled")}
              </span>
            </div>
          </div>
          {!displayedAs && (requirement.paid ? (
            <Button size="sm" variant="outline" onClick={() => void open(paidRequirementUrl(requirement))}>
              <ExternalLink className="size-3.5" /> {t(requirement.url ? "requiredModels.openStore" : "requiredModels.searchStore")}
            </Button>
          ) : (
            <Button size="sm" variant="outline" disabled={finding === requirement.label} onClick={() => void findAndInstall(requirement)}>
              <Search className="size-3.5" /> {t("requiredModels.findInstall")}
            </Button>
          ))}
        </div>
        );
      })}
    </div>
  );
}

export default function RequiredModels({ rows }: { rows: RequiredModelRow[] }) {
  const t = useT();
  if (rows.length === 0) return null;
  return <Panel label={t("requiredModels.title")}><RequiredModelRows rows={rows} /></Panel>;
}

/**
 * Everything the app has downloaded, newest first.
 *
 * The library answers "what do I have" by scanning the mods folder, which can't say *when*
 * anything arrived — and says nothing at all about a download that failed, since a failure
 * leaves no files behind and its toast is gone the moment it's dismissed. So this reads the
 * recorded history instead (see `Context/Downloads`), which is the only place both facts live.
 *
 * A failed row keeps its error and retries in place through the same install queue as any
 * other install; nothing here downloads anything itself.
 */
import { useEffect, useMemo, useState } from "react";
import {
  AlertTriangle,
  CheckCircle2,
  CircleAlert,
  CircleCheck,
  Info,
  Download,
  ExternalLink,
  FileArchive,
  Library as LibraryIcon,
  MoreHorizontal,
  RotateCw,
  Store,
  Trash2,
  X,
} from "lucide-react";
import type { DownloadRecord, DownloadStatus } from "@frost/shared/types";
import { useDownloads } from "../../Context/Downloads";
import { useInstall, type ModTarget } from "../../Context/Install";
import { useT, type TFunc, type TKey } from "@/i18n";
import { dayStart, displayName, formatBytes, formatDay, formatTime } from "@frost/shared/lib/mods";
import { Button } from "@frost/shared/Components/ui/button";
import { Input } from "@frost/shared/Components/ui/input";
import { ContextBarLeft, ContextBarRight, ContextTab } from "../Shell/ContextBar";
import HelpHint from "@frost/shared/Components/ui/help-hint";
import {
  DropdownMenu,
  DropdownMenuTrigger,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
} from "@frost/shared/Components/ui/dropdown-menu";
import {
  AlertDialog,
  AlertDialogContent,
  AlertDialogHeader,
  AlertDialogTitle,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogCancel,
  AlertDialogAction,
} from "@frost/shared/Components/ui/alert-dialog";
import { SearchBox } from "@frost/shared/Components/ui/search-box";
import { cn } from "@frost/shared/lib/utils";
import LiveQueue, { useLiveQueueCount } from "./LiveQueue";
import {
  clearActivityRecords,
  readActivityRecords,
  subscribeToActivity,
  type ActivityRecord,
} from "../../lib/activity";

type Filter = "all" | DownloadStatus;

interface DownloadsProps {
  /** Open a mod's page on the site — where a site download came from. */
  onOpenMod: (target: ModTarget) => void;
  /** Show an installed mod in the library, on the right tab and searched for by name. */
  onShowInLibrary: (record: DownloadRecord) => void;
  /** Send a failed shop purchase back to the Shop, which is the only place it can be
   *  re-downloaded from — a purchase link is signed in, so there's nothing to retry here. */
  onOpenShop: () => void;
  onOpenHub: () => void;
}

/** Records for one calendar day, newest day first. */
interface DayGroup {
  key: number;
  label: string;
  items: DownloadRecord[];
}

function groupByDay(records: DownloadRecord[]): DayGroup[] {
  const groups: DayGroup[] = [];
  for (const r of records) {
    const key = dayStart(r.at);
    const last = groups[groups.length - 1];
    if (last && last.key === key) last.items.push(r);
    else groups.push({ key, label: formatDay(r.at), items: [r] });
  }
  return groups;
}

function sourceLabel(record: DownloadRecord, t: TFunc<TKey>): string {
  if (record.source === "site") return record.host || t("downloads.sourceSite");
  if (record.source === "shop") return t("downloads.sourceShop");
  return record.source === "hub" ? t("downloads.sourceHub") : t("downloads.sourceFile");
}

/** Where it landed, as `tracks/MX2` — the answer to "so where did that one go". */
function destLabel(record: DownloadRecord): string {
  return [record.subpath, record.destFolder]
    .filter((p) => p && p !== ".")
    .join("/");
}

export default function Downloads({
  onOpenMod,
  onShowInLibrary,
  onOpenShop,
  onOpenHub,
}: DownloadsProps) {
  const t = useT();
  const { records, loading, forget, clear, markSeen } = useDownloads();
  const { startInstall } = useInstall();
  const [search, setSearch] = useState("");
  const [filter, setFilter] = useState<Filter>("all");
  const [clearOpen, setClearOpen] = useState(false);
  const [activityRecords, setActivityRecords] = useState(readActivityRecords);
  // Something in flight means the screen is not empty, whatever the history says.
  const liveCount = useLiveQueueCount();

  // Being here is what "seen" means — it retires the sidebar's failure badge.
  useEffect(markSeen, [markSeen, records.length]);
  useEffect(() => subscribeToActivity(() => setActivityRecords(readActivityRecords())), []);

  const counts = useMemo(
    () => ({
      all: records.length,
      installed: records.filter((r) => r.status === "installed").length,
      failed: records.filter((r) => r.status === "failed").length,
    }),
    [records],
  );

  const shown = useMemo(() => {
    const q = search.trim().toLowerCase();
    return records.filter((r) => {
      if (filter !== "all" && r.status !== filter) return false;
      if (!q) return true;
      return (
        r.title.toLowerCase().includes(q) ||
        destLabel(r).toLowerCase().includes(q) ||
        (r.host ?? "").toLowerCase().includes(q)
      );
    });
  }, [records, search, filter]);

  const groups = useMemo(() => groupByDay(shown), [shown]);
  // The backend keeps one locked archive per mod, so only its newest attempt asks for a password.
  const newestIds = useMemo(() => {
    const seen = new Set<string>();
    return new Set(records.filter((r) => !seen.has(r.slug) && seen.add(r.slug)).map((r) => r.id));
  }, [records]);
  const shownActivity = useMemo(() => {
    const query = search.trim().toLowerCase();
    if (!query) return activityRecords;
    return activityRecords.filter(
      (record) =>
        record.title.toLowerCase().includes(query) ||
        (record.detail ?? "").toLowerCase().includes(query),
    );
  }, [activityRecords, search]);

  /** Straight back through the install queue, with the same destination as last time. */
  const retry = (r: DownloadRecord, password?: string) => {
    // Neither store's download URL survives a restart — the shop's is read out of a WebView and
    // the Hub's is signed per session — so retrying one means going back to where it can be
    // asked for again, not replaying a link.
    if (r.source === "shop") return onOpenShop();
    if (r.source === "hub") return onOpenHub();
    if (!r.url) return;
    startInstall({
      slug: r.slug,
      title: r.title,
      subpath: r.subpath,
      destFolder: r.destFolder,
      categoryId: r.categoryId ?? undefined,
      url: r.url,
      host: r.host ?? "",
      password,
    });
  };

  const canRetry = (r: DownloadRecord) =>
    r.status === "failed" && (r.source === "shop" || r.source === "hub" || !!r.url);

  return (
    <div className="flex h-full flex-col">
      {/* Filters left, search and clear right, both in the shell's context bar — the
          rail already names the page, so there is no heading to repeat here. */}
      <ContextBarLeft>
        {(["all", "installed", "failed"] as const).map((v) => (
          <ContextTab key={v} active={filter === v} onSelect={() => setFilter(v)}>
            <span className="flex items-center gap-1.5">
              {t(
                v === "all"
                  ? "downloads.filterAll"
                  : v === "installed"
                    ? "common.installed"
                    : "downloads.filterFailed",
              )}
              <span
                className={cn(
                  "tabular-figures text-faint",
                  v === "failed" && counts.failed > 0 && "text-destructive",
                )}
              >
                {counts[v]}
              </span>
            </span>
          </ContextTab>
        ))}
      </ContextBarLeft>

      <ContextBarRight>
        <SearchBox
          value={search}
          onChange={setSearch}
          placeholder={t("downloads.searchPlaceholder")}
          className="w-[220px]"
        />
        <Button
          variant="outline"
          size="sm"
          onClick={() => setClearOpen(true)}
          disabled={records.length === 0}
        >
          <Trash2 className="size-3.5" /> {t("downloads.clearAction")}
        </Button>
        <HelpHint title={t("nav.downloads")} description={t("downloads.help")} />
      </ContextBarRight>

      <div className="min-h-0 flex-1 overflow-y-auto px-7 pb-6">
        {/* What is happening right now, above what already happened. The history below is a
            record of finished attempts and can never show a transfer in flight, which is why
            a download in progress used to be invisible on the one screen named after it. */}
        <LiveQueue />

        <SystemActivity
          records={shownActivity}
          totalCount={activityRecords.length}
          onClear={clearActivityRecords}
        />

        {loading ? (
          <p className="py-16 text-center text-[13px] text-muted-foreground">
            {t("common.loading")}
          </p>
        ) : groups.length === 0 ? (
          liveCount === 0 &&
          records.length > 0 && (
            <p className="py-16 text-center text-[13px] text-muted-foreground">
              {t("downloads.noMatches")}
            </p>
          )
        ) : (
          <div className="flex flex-col gap-6">
            {groups.map((group) => (
              <section key={group.key} className="flex flex-col gap-2.5">
                <div className="flex items-baseline gap-2">
                  <span className="text-[12px] font-bold uppercase tracking-[1.2px] text-faint">
                    ▸ {group.label}
                  </span>
                  <span className="text-[11px] text-faint">{group.items.length}</span>
                </div>
                <div className="flex flex-col gap-2">
                  {group.items.map((r) => (
                    <DownloadRow
                      key={r.id}
                      record={r}
                      newest={newestIds.has(r.id)}
                      onRetry={canRetry(r) ? (password) => retry(r, password) : undefined}
                      onOpenMod={
                        r.slug && r.source === "site"
                          ? () =>
                              onOpenMod({
                                slug: r.slug,
                                subpath: r.subpath,
                                categoryId: r.categoryId ?? undefined,
                              })
                          : undefined
                      }
                      onShowInLibrary={
                        r.status === "installed" ? () => onShowInLibrary(r) : undefined
                      }
                      onForget={() => forget(r.id)}
                    />
                  ))}
                </div>
              </section>
            ))}
          </div>
        )}
      </div>

      <AlertDialog open={clearOpen} onOpenChange={setClearOpen}>
        <AlertDialogContent>
          <AlertDialogHeader>
            <AlertDialogTitle>{t("downloads.clearTitle")}</AlertDialogTitle>
            <AlertDialogDescription>{t("downloads.clearBody")}</AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <AlertDialogCancel>{t("common.cancel")}</AlertDialogCancel>
            <AlertDialogAction
              onClick={() => {
                clear();
                setClearOpen(false);
              }}
            >
              {t("common.clear")}
            </AlertDialogAction>
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>
    </div>
  );
}

function SystemActivity({
  records,
  totalCount,
  onClear,
}: {
  records: ActivityRecord[];
  totalCount: number;
  onClear: () => void;
}) {
  const t = useT();

  return (
    <section className="mb-6 flex flex-col gap-2.5" aria-labelledby="automatic-activity-title">
      <div className="flex items-center justify-between gap-3">
        <div>
          <h2
            id="automatic-activity-title"
            className="text-[12px] font-bold uppercase tracking-[1.2px] text-faint"
          >
            ▸ {t("activity.automaticTitle")}
          </h2>
          <p className="mt-0.5 text-[11px] text-muted-foreground">
            {t("activity.automaticDesc")}
          </p>
        </div>
        <Button
          variant="ghost"
          size="sm"
          onClick={onClear}
          disabled={totalCount === 0}
          aria-label={t("activity.clearAria")}
        >
          <Trash2 className="size-3.5" /> {t("activity.clear")}
        </Button>
      </div>
      {records.length === 0 ? (
        <div className="rounded-xl border border-dashed border-white/[0.08] px-4 py-5 text-center text-[12px] text-muted-foreground">
          {t(totalCount === 0 ? "activity.empty" : "activity.noMatches")}
        </div>
      ) : (
        <div className="flex flex-col gap-2">
          {records.map((record) => (
            <ActivityRow key={record.id} record={record} />
          ))}
        </div>
      )}
    </section>
  );
}

function ActivityRow({ record }: { record: ActivityRecord }) {
  const t = useT();
  const StatusIcon =
    record.status === "success" ? CircleCheck : record.status === "error" ? CircleAlert : Info;
  const statusLabel =
    record.status === "success"
      ? t("activity.completed")
      : record.status === "error"
        ? t("activity.failed")
        : t("activity.notice");

  return (
    <div
      className={cn(
        "flex items-start gap-3 rounded-xl border bg-card p-3",
        record.status === "error" ? "border-destructive/30" : "border-white/[0.07]",
      )}
    >
      <StatusIcon
        className={cn(
          "mt-0.5 size-4 flex-none",
          record.status === "error"
            ? "text-destructive"
            : record.status === "success"
              ? "text-primary"
              : "text-muted-foreground",
        )}
        aria-hidden="true"
      />
      <div className="min-w-0 flex-1">
        <div className="flex flex-wrap items-baseline gap-x-2 gap-y-0.5">
          <span className="text-[13px] font-semibold">{record.title}</span>
          <span className="text-[11px] text-faint">
            {formatDay(record.at)} · {formatTime(record.at)}
          </span>
        </div>
        {record.detail && (
          <p className="mt-1 select-text text-[11.5px] text-muted-foreground">{record.detail}</p>
        )}
      </div>
      <span
        className={cn(
          "flex-none rounded-full border px-2 py-0.5 text-[10px] font-semibold uppercase tracking-wide",
          record.status === "error"
            ? "border-destructive/30 text-destructive"
            : record.status === "success"
              ? "border-primary/25 text-primary"
              : "border-white/[0.08] text-muted-foreground",
        )}
      >
        {statusLabel}
      </span>
    </div>
  );
}

function DownloadRow({
  record,
  newest,
  onRetry,
  onOpenMod,
  onShowInLibrary,
  onForget,
}: {
  record: DownloadRecord;
  newest: boolean;
  onRetry?: (password?: string) => void;
  onOpenMod?: () => void;
  onShowInLibrary?: () => void;
  onForget: () => void;
}) {
  const t = useT();
  const [password, setPassword] = useState("");
  const failed = record.status === "failed";
  // The prefixes of the backend's `archive_guard::ZipLocked` messages: an encrypted zip.
  const locked = newest && failed && /^(Password needed|Wrong password):/.test(record.error ?? "");
  const SourceIcon =
    record.source === "shop" || record.source === "hub"
      ? Store
      : record.source === "file"
        ? FileArchive
        : Download;
  const dest = destLabel(record);

  return (
    <div
      className={cn(
        "flex items-start gap-3 rounded-xl border bg-card p-3",
        failed ? "border-destructive/30" : "border-white/[0.07]",
      )}
    >
      {failed ? (
        <AlertTriangle className="mt-0.5 size-4 flex-none text-destructive" />
      ) : (
        <CheckCircle2 className="mt-0.5 size-4 flex-none text-primary" />
      )}
      <div className="flex min-w-0 flex-1 flex-col gap-1">
        <div className="flex items-baseline gap-2">
          <span className="truncate text-[13px] font-semibold">
            {displayName(record.title)}
          </span>
          <span className="flex-none text-[11px] text-faint">{formatTime(record.at)}</span>
        </div>
        <div className="flex flex-wrap items-center gap-x-2 gap-y-0.5 text-[11.5px] text-muted-foreground">
          <span className="flex items-center gap-1">
            <SourceIcon className="size-3" />
            {sourceLabel(record, t)}
          </span>
          {dest && <span className="text-faint">·</span>}
          {dest && <span className="truncate">{dest}</span>}
          {!!record.bytes && <span className="text-faint">·</span>}
          {!!record.bytes && <span>{formatBytes(record.bytes)}</span>}
        </div>
        {failed && record.error && (
          <p className="select-text text-[11.5px] text-destructive/90">{record.error}</p>
        )}
        {locked && onRetry && (
          <form
            className="mt-1 flex items-center gap-2"
            onSubmit={(e) => {
              e.preventDefault();
              if (password) onRetry(password);
            }}
          >
            <Input
              type="password"
              autoComplete="off"
              value={password}
              onChange={(e) => setPassword(e.target.value)}
              placeholder={t("downloads.password")}
              className="h-8 max-w-[260px] text-[12px]"
            />
            <Button type="submit" size="sm" disabled={!password}>
              {t("downloads.install")}
            </Button>
          </form>
        )}
      </div>
      {onRetry && !locked && (
        <Button variant="outline" size="sm" className="flex-none" onClick={() => onRetry()}>
          <RotateCw className="size-3.5" /> {t("common.retry")}
        </Button>
      )}
      <DropdownMenu>
        <DropdownMenuTrigger asChild>
          <button
            aria-label={t("downloads.rowActions")}
            className="mt-0.5 flex-none cursor-default rounded-md px-1 text-faint transition-colors hover:text-foreground"
          >
            <MoreHorizontal className="size-4" />
          </button>
        </DropdownMenuTrigger>
        <DropdownMenuContent align="end">
          {onShowInLibrary && (
            <DropdownMenuItem onSelect={onShowInLibrary}>
              <LibraryIcon className="size-4" /> {t("downloads.showInLibrary")}
            </DropdownMenuItem>
          )}
          {onOpenMod && (
            <DropdownMenuItem onSelect={onOpenMod}>
              <ExternalLink className="size-4" /> {t("downloads.openModPage")}
            </DropdownMenuItem>
          )}
          {(onShowInLibrary || onOpenMod) && <DropdownMenuSeparator />}
          <DropdownMenuItem variant="destructive" onSelect={onForget}>
            <X className="size-4" /> {t("downloads.forget")}
          </DropdownMenuItem>
        </DropdownMenuContent>
      </DropdownMenu>
    </div>
  );
}

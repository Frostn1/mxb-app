import { lazy, Suspense, useEffect, useMemo, useState } from "react";
import { ArrowLeft, Download, Loader2 } from "lucide-react";
import { toast } from "sonner";
import { Button } from "@frost/shared/Components/ui/button";
import { Dialog, DialogContent } from "@frost/shared/Components/ui/dialog";
import { EMPTY_LOADOUT } from "@frost/shared/lib/presets";
import { cn } from "@frost/shared/lib/utils";
import type { Loadout } from "@frost/shared/types";
import { useT, type TFunc, type TKey } from "@/i18n";
import {
  friendsLocalModels,
  friendsMyProfile,
  friendsPaintThumb,
  friendsProfile,
  friendsSyncPaints,
  type Friend,
  type FriendLocalModels,
  type FriendProfile as Profile,
  type RiderPaint,
} from "../../api/friends";
import { serverForFriend, type ServerRef } from "../../lib/friends";
import type { JoinAction } from "../Servers/joinAction";

/** The Presets rider + bike stage, lazy so three.js stays out of the first load. */
const PresetStage = lazy(() => import("../Presets/PresetStage"));

type ActionKind = JoinAction["kind"];

function ago(t: TFunc<TKey>, at: number): string {
  const secs = Math.max(0, Math.round((Date.now() - at) / 1000));
  if (secs < 60) return t("sync.agoJustNow");
  const mins = Math.round(secs / 60);
  if (mins < 60) return t("sync.agoMinutes", { count: mins });
  const hours = Math.round(mins / 60);
  if (hours < 24) return t("sync.agoHours", { count: hours });
  return t("sync.agoDays", { count: Math.round(hours / 24) });
}

export function FriendStatus({ friend }: { friend: Pick<Friend, "presence" | "lastSeenAt"> }) {
  const t = useT();
  const p = friend.presence;
  return (
    <>
      {p
        ? t("friends.on", { server: p.serverName })
        : friend.lastSeenAt
          ? t("friends.lastSeen", { ago: ago(t, friend.lastSeenAt) })
          : t("friends.offline")}
      {p?.track && <span> · {p.track}</span>}
      {p?.riders != null && p.riders > 0 && <span className="text-faint"> · {p.riders}</span>}
    </>
  );
}

export function friendActionLabel(t: TFunc<TKey>, kind: ActionKind | null): string {
  if (kind === "install") return t("friends.installJoin");
  if (kind === "wait") return t("friends.wait");
  if (kind === "join" || kind === "activate" || kind === "failed") return t("friends.join");
  return t("friends.view");
}

function paintName(name: string): string {
  return name.replace(/\.pnt$/i, "");
}

function PaintThumb({ paint }: { paint?: RiderPaint }) {
  const [src, setSrc] = useState<string | null>(null);
  const [failed, setFailed] = useState(false);

  useEffect(() => {
    let live = true;
    setSrc(null);
    setFailed(false);
    if (!paint) return () => undefined;
    friendsPaintThumb(paint.sha256)
      .then((data) => live && setSrc(data))
      .catch(() => live && setFailed(true));
    return () => {
      live = false;
    };
  }, [paint]);

  if (!paint || failed) {
    return <span className="size-10 shrink-0 rounded bg-foreground/[0.06]" aria-hidden />;
  }
  if (!src) {
    return <span className="size-10 shrink-0 animate-pulse rounded bg-foreground/10" aria-hidden />;
  }
  return (
    <img
      src={src}
      alt={paintName(paint.fileName)}
      className="size-10 shrink-0 rounded object-cover"
      onError={() => setFailed(true)}
    />
  );
}

interface LoadoutRow {
  key: string;
  label: string;
  name: string;
  missing?: boolean;
  paint?: RiderPaint;
}

/** The gear or bike folder a paint lives in: `rider/helmets/<name>/paints/x.pnt` -> `<name>`. */
function gearFromRel(rel: string | undefined): string | null {
  const parts = (rel ?? "").split("/");
  if (parts[0] === "rider" && parts.length > 3) return parts[2] || null;
  if (parts[0] === "bikes" && parts.length > 2) return parts[1] || null;
  return null;
}

const FriendProfile = ({
  accountId,
  servers,
  actionFor,
  onJoin,
  onBack,
  onFindBike,
}: {
  accountId: string | null;
  servers: readonly ServerRef[];
  actionFor: (server: ServerRef) => ActionKind;
  onJoin: (server: ServerRef) => void;
  onBack: () => void;
  onFindBike?: (bikeId: string) => void;
}) => {
  const t = useT();
  const [profile, setProfile] = useState<Profile | null>(null);
  const [local, setLocal] = useState<FriendLocalModels | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [syncing, setSyncing] = useState(false);
  const [avatarFailed, setAvatarFailed] = useState(false);
  const self = accountId === null;

  useEffect(() => {
    let live = true;
    setProfile(null);
    setLocal(null);
    setError(null);
    setAvatarFailed(false);
    Promise.all([
      self ? friendsMyProfile() : friendsProfile(accountId),
      friendsLocalModels(self ? "me" : accountId),
    ])
      .then(([nextProfile, nextLocal]) => {
        if (!live) return;
        setProfile(nextProfile);
        setLocal(nextLocal);
      })
      .catch((e: unknown) => live && setError(typeof e === "string" ? e : String(e)));
    return () => {
      live = false;
    };
  }, [accountId, self]);

  const listed = profile ? serverForFriend(profile, servers) : null;
  const server = listed ?? (profile?.presence?.address ? { name: profile.presence.serverName, address: profile.presence.address } : null);
  const kind = server ? actionFor(server) : null;

  const sync = async () => {
    if (!accountId || syncing) return;
    setSyncing(true);
    try {
      const out = await friendsSyncPaints(accountId);
      setLocal(await friendsLocalModels(accountId));
      toast.success(t("friends.syncDone", { installed: out.installed, skipped: out.skipped }));
    } catch (e) {
      toast.error(typeof e === "string" ? e : String(e));
    } finally {
      setSyncing(false);
    }
  };

  const bike = profile?.loadout.bikes[0];
  const localBike = bike
    ? local?.bikes.find((row) => row.bikeId.toLowerCase() === bike.bikeId.toLowerCase())
    : undefined;
  const paints = profile?.loadout.bikes.flatMap((row) => row.paints) ?? [];
  const paintFor = (slot: string) => paints.find((paint) => paint.slot === slot);
  const showViewer = Boolean(localBike?.modelSource || local?.riderName);
  const viewerLoadout = useMemo<Loadout>(
    () => ({
      ...EMPTY_LOADOUT,
      paint: localBike?.paintName ?? "",
      rider: local?.riderName ?? "",
      helmet: local?.helmetName ?? "",
      helmetPaint: local?.helmetPaint ?? "",
      gogglesPaint: local?.gogglesPaint ?? "",
      suitPaint: local?.suitPaint ?? "",
      boots: local?.bootsName ?? "",
      bootsPaint: local?.bootsPaint ?? "",
      glovesPaint: local?.glovesPaint ?? "",
    }),
    [localBike, local],
  );

  const rows: LoadoutRow[] = [];
  if (bike) {
    const paint = bike.paints.find((entry) => entry.slot === "paint");
    rows.push({ key: `bike:${bike.bikeId}`, label: t("friends.bike"), name: bike.bikeId, paint, missing: !localBike?.modelSource });
  }
  const models = profile?.loadout.models;
  const helmetPaint = paintFor("helmet_paint");
  if (models?.helmet || helmetPaint) {
    rows.push({ key: "helmet", label: t("friends.helmet"), name: local?.helmetName ?? gearFromRel(helmetPaint?.relDest) ?? t("friends.notInstalledHere"), missing: !local?.helmetName, paint: helmetPaint });
  }
  const suitPaint = paintFor("suit_paint");
  if (models?.rider || suitPaint) {
    rows.push({ key: "rider", label: t("friends.riderSuit"), name: local?.riderName ?? gearFromRel(suitPaint?.relDest) ?? t("friends.notInstalledHere"), missing: !local?.riderName, paint: suitPaint });
  }
  const bootsPaint = paintFor("boots_paint");
  if (models?.boots || bootsPaint) {
    rows.push({ key: "boots", label: t("friends.boots"), name: local?.bootsName ?? gearFromRel(bootsPaint?.relDest) ?? t("friends.notInstalledHere"), missing: !local?.bootsName, paint: bootsPaint });
  }
  const glovesPaint = paintFor("gloves_paint");
  if (glovesPaint) rows.push({ key: "gloves", label: t("friends.gloves"), name: t("friends.gloves"), paint: glovesPaint });
  const gogglesPaint = paintFor("goggles_paint");
  if (gogglesPaint) rows.push({ key: "goggles", label: t("friends.goggles"), name: t("friends.goggles"), paint: gogglesPaint });

  return (
    <Dialog open onOpenChange={(open) => !open && onBack()}>
      <DialogContent showClose={false} className="h-[92vh] w-[92vw] max-w-5xl overflow-y-auto p-0 sm:max-w-5xl">
        <section className="px-7 py-5">
          <Button size="sm" variant="ghost" onClick={onBack} className="mb-3">
            <ArrowLeft className="size-3.5" />
            {t("common.back")}
          </Button>

          {error ? (
            <p className="text-[12.5px] text-destructive">{error}</p>
          ) : !profile || !local ? (
            <div className="flex h-[340px] items-center justify-center gap-2 text-[12.5px] text-faint">
              <Loader2 className="size-4 animate-spin" />
              {t("friends.profileLoading")}
            </div>
          ) : (
            <div>
              <header className="flex items-center gap-4 border-b border-input pb-5">
                <span className="relative grid size-14 shrink-0 place-items-center rounded-full bg-foreground/10 text-[18px] font-bold uppercase">
                  {profile.avatar && !avatarFailed ? (
                    <img src={profile.avatar} alt="" className="size-14 rounded-full object-cover" onError={() => setAvatarFailed(true)} />
                  ) : (
                    profile.riderName.slice(0, 1)
                  )}
                  <span className={cn("absolute bottom-0 right-0 size-3.5 rounded-full border-2 border-background", profile.presence ? "bg-success" : "bg-foreground/30")} />
                </span>
                <div className="min-w-0 flex-1">
                  <h2 className="truncate text-[19px] font-semibold">{profile.riderName}</h2>
                  <p className="truncate text-[12.5px] text-muted-foreground">
                    {self ? t("friends.myProfileSubtitle") : <FriendStatus friend={profile} />}
                  </p>
                </div>
                {!self && profile.presence && server && (
                  <Button size="sm" onClick={() => onJoin(server)}>{friendActionLabel(t, kind)}</Button>
                )}
              </header>

              <div className="border-b border-input py-5">
                {showViewer ? (
                  <Suspense fallback={<div className="h-[340px]" />}>
                    <PresetStage loadout={viewerLoadout} bike={localBike?.modelSource ? bike?.bikeId : ""} showIssues={false} />
                  </Suspense>
                ) : (
                  <div className={cn("flex flex-col items-center justify-center border border-input text-center", bike ? "h-[340px]" : "h-[140px]")}>
                    <p className="text-[14px] font-semibold">{bike ? t("friends.bikeMissingHere") : t("friends.noLoadout")}</p>
                    {bike && <p className="mt-1 text-[12px] text-muted-foreground">{bike.bikeId}</p>}
                    {!self && bike && (
                      <Button size="sm" className="mt-4" disabled={syncing} onClick={() => (onFindBike ? onFindBike(bike.bikeId) : void sync())}>
                        {syncing && <Loader2 className="size-3.5 animate-spin" />}
                        {t("friends.install")}
                      </Button>
                    )}
                  </div>
                )}
              </div>

              {rows.length > 0 && (
              <div className="py-5">
                <h3 className="mb-2 font-cond text-[11px] font-bold uppercase tracking-[0.14em] text-faint">{t("friends.loadout")}</h3>
                  <div className="grid border-t border-input md:grid-cols-2">
                    {rows.map((row) => (
                      <div key={row.key} className="flex min-w-0 items-center gap-3 border-b border-input py-3 md:odd:pr-5 md:even:border-l md:even:pl-5">
                        <PaintThumb paint={row.paint} />
                        <div className="min-w-0">
                          <div className="text-[10.5px] font-semibold uppercase tracking-[0.1em] text-faint">{row.label}</div>
                          <div className={cn("truncate text-[13px] font-medium", row.missing && "text-faint")}>{row.name}</div>
                          <div className="truncate text-[11.5px] text-muted-foreground">
                            {[row.paint ? paintName(row.paint.fileName) : null, row.missing ? t("friends.notInstalledHere") : null].filter(Boolean).join(" · ")}
                          </div>
                        </div>
                      </div>
                    ))}
                  </div>
              </div>
              )}

              <footer className="flex items-center justify-between gap-4 border-t border-input pt-4">
                <p className="min-w-0 truncate text-[12px] text-muted-foreground">
                  {profile.presence
                    ? t("friends.onlineNow", { server: profile.presence.serverName })
                    : profile.lastSeenAt
                      ? t("friends.lastSeen", { ago: ago(t, profile.lastSeenAt) })
                      : t("friends.offline")}
                </p>
                {!self && (
                  <Button size="sm" variant="outline" disabled={syncing} onClick={() => void sync()}>
                    {syncing ? <Loader2 className="size-3.5 animate-spin" /> : <Download className="size-3.5" />}
                    {t("friends.syncPaints")}
                  </Button>
                )}
              </footer>
            </div>
          )}
        </section>
      </DialogContent>
    </Dialog>
  );
};

export default FriendProfile;

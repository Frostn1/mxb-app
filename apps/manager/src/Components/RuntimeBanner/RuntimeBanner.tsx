import {
  AlertTriangle,
  CloudOff,
  Download,
  FolderInput,
  Loader2,
  OctagonAlert,
  Send,
  X,
} from "lucide-react";
import { useEffect, useState, type ReactNode } from "react";
import { toast } from "sonner";
import { Button } from "@frost/shared/Components/ui/button";
import {
  RUNTIME_NAME_KEY,
  crashDumpsOffered,
  crashDumpsWaiting,
  getProfileProblem,
  onModsDehydrated,
  onProfileProblem,
  onTrainersRepaired,
  onTrainerRepairNeeded,
  pendingCrashReports,
  shareLogs,
  sendCrashReportsNow,
  trainerRepairNow,
  trainerRepairStatus,
} from "@frost/shared/api/mods";
import type { ProfileProblem } from "@frost/shared/api/mods";
import type { ModsDehydrated, TrainerRepairStatus } from "@frost/shared/types";
import { useFrostmod } from "@/Context/FrostmodContext";
import { useGameRunning } from "@/lib/useGameRunning";
import { Trans } from "@/i18n";
import { useT } from "@/i18n";

/**
 * Slim bar for the two things that stop FrostMod reaching the game and can't be fixed
 * behind the player's back.
 *
 * **A stray `msvcr90.dll`** beside the game exe, which aborts MX Bikes with R6034 the
 * moment anything plain-imports the CRT. The app deletes the copies it planted itself, but
 * a file it can't prove it planted is somebody else's, and moving it aside has to be a
 * press. This one is red and outranks the other: it is an active crash, not a gap.
 *
 * **A missing Visual C++ runtime**, which needs admin rights to install, so it likewise has
 * to be a button. It earns a bar rather than living only in Settings because the symptom —
 * FrostMod silently failing to attach, or a bare "…dll was not found" box over the game —
 * gives no hint that Settings is where to look.
 *
 * **A mods folder inside a cloud sync tool**, which has no button at all — the fix is to
 * move the folder, which only the player can do. It earns a place here because its symptom
 * is the least legible of the three: the game sits on a black screen reading a tree it can't
 * read quickly, and nothing anywhere says that's what is happening.
 *
 * Renders nothing when none applies, which is the overwhelmingly common case.
 */
export default function RuntimeBanner() {
  const t = useT();
  const { running: gameRunning } = useGameRunning();
  const {
    runtimeWarning,
    installingRuntime,
    installRuntime,
    dismissRuntimeWarning,
    strayWarning,
    clearingStray,
    clearStrayMsvcr90,
  } = useFrostmod();
  const [cloud, setCloud] = useState<ModsDehydrated | null>(null);
  const [cloudDismissed, setCloudDismissed] = useState(false);
  // Crash dumps waiting to be asked about. Read once, on mount: the game cannot have
  // crashed while this bar was on screen, because the bar is in the app and the crash is
  // in the game — by the time anyone reads this, the crash already happened.
  const [crashes, setCrashes] = useState(0);
  const [sendingCrash, setSendingCrash] = useState(false);
  const [trainers, setTrainers] = useState<TrainerRepairStatus | null>(null);
  const [repairingTrainers, setRepairingTrainers] = useState(false);

  // Announced once per game session by the backend, so a player who moves the folder stops
  // hearing about it from the next session on without anything having to invalidate here.
  useEffect(() => {
    const stop = onModsDehydrated((info) => {
      setCloud(info);
      setCloudDismissed(false);
    });
    return () => void stop.then((off) => off());
  }, []);

  // Repaired, not asked about: the file was going to crash the game and it is already in
  // the recycle bin if they want it back. A toast says what happened and gets out of the way.
  useEffect(() => {
    const stop = onTrainersRepaired((info) => {
      setTrainers(null);
      toast.success(t("trainers.repaired", { count: String(info.count) }), {
        description: info.examples.length
          ? t("trainers.repairedDesc", { what: info.examples.join(", ") })
          : t("trainers.repairedPlain"),
      });
    });
    return () => void stop.then((off) => off());
  }, [t]);

  useEffect(() => {
    void trainerRepairStatus().then(setTrainers).catch(() => setTrainers(null));
    const stop = onTrainerRepairNeeded(setTrainers);
    return () => void stop.then((off) => off());
  }, []);

  // Two things can wait for the player's OK: crash reports FrostMod wrote (sent only when
  // "Send diagnostics" is on, or from here on a click) and game dumps (shared as logs on a
  // click, as before). One bar offers both.
  const [reports, setReports] = useState(0);
  const [dumps, setDumps] = useState(0);
  const recount = async () => {
    const r = await pendingCrashReports().catch(() => 0);
    const d = await crashDumpsWaiting().catch(() => 0);
    setReports(r);
    setDumps(d);
    setCrashes(r + d);
  };
  useEffect(() => {
    void recount();
  }, []);

  // Asked, one way or the other. The bar goes whichever button they pressed: a player who
  // said no has answered the question, and the answer is not "ask me again tomorrow".
  const answerCrash = async (send: boolean) => {
    if (send) {
      setSendingCrash(true);
      try {
        let url = "";
        if (reports > 0) {
          const sent = await sendCrashReportsNow();
          if (sent === 0) throw new Error("no report was sent");
        }
        if (dumps > 0) url = (await shareLogs()).url;
        toast.success(t("crash.sent"), { description: url ? `${t("crash.sentDesc")} ${url}` : t("crash.sentDesc") });
      } catch {
        toast.error(t("crash.failed"), { description: t("crash.failedDesc") });
      } finally {
        setSendingCrash(false);
      }
    }
    // Dumps are offered once either way; reports stay pending until sent.
    await crashDumpsOffered().catch(() => {});
    if (send) {
      await recount();
      return;
    }
    setCrashes(0);
  };

  const repairTrainers = async () => {
    setRepairingTrainers(true);
    try {
      await trainerRepairNow();
      setTrainers(null);
    } catch (e) {
      toast.error(String(e));
    } finally {
      setRepairingTrainers(false);
    }
  };

  if (strayWarning) {
    // `locked` is ours and the game is holding it open, so the fix is theirs to make in
    // the right order — pressing again before closing the game just fails again.
    const isLocked = strayWarning === "locked";
    return (
      <Bar
        tone="danger"
        body={
          <Trans
            k={isLocked ? "runtime.strayLocked" : "runtime.strayForeign"}
            values={{
              what: <span className="font-semibold">msvcr90.dll</span>,
            }}
          />
        }
        pitch={t(isLocked ? "runtime.strayLockedPitch" : "runtime.strayPitch")}
        action={t("runtime.strayFix")}
        actionIcon={FolderInput}
        busyLabel={t("runtime.strayClearing")}
        busy={clearingStray}
        onAction={() => void clearStrayMsvcr90()}
        onDismiss={dismissRuntimeWarning}
        dismissLabel={t("runtime.dismiss")}
      />
    );
  }

  if (!runtimeWarning && trainers && trainers.count > 0) {
    return (
      <Bar
        tone="danger"
        body={<Trans k="trainers.needRepair" values={{ count: String(trainers.count) }} />}
        pitch={gameRunning ? t("trainers.closeGame") : ""}
        action={t("trainers.repair")}
        actionIcon={Download}
        busyLabel={t("trainers.repairing")}
        busy={repairingTrainers}
        actionDisabled={gameRunning}
        onAction={() => void repairTrainers()}
        onDismiss={() => setTrainers(null)}
        dismissLabel={t("runtime.dismiss")}
      />
    );
  }

  // The game died last session and left a report. Below the runtime bars, which are things
  // that stop FrostMod reaching the game at all, and above the cloud one, which is a folder
  // that makes the game slow — this is the only bar about something that already happened,
  // and the only one whose button sends a file off the machine.
  if (!runtimeWarning && crashes > 0) {
    return (
      <Bar
        tone="warning"
        icon={OctagonAlert}
        body={
          crashes > 1 ? (
            <Trans k="crash.bodyMany" values={{ count: String(crashes) }} />
          ) : (
            t("crash.body")
          )
        }
        pitch={t("crash.pitch")}
        action={t("crash.send")}
        actionIcon={Send}
        busyLabel={t("crash.sending")}
        busy={sendingCrash}
        onAction={() => void answerCrash(true)}
        onDismiss={() => void answerCrash(false)}
        dismissLabel={t("crash.dismiss")}
      />
    );
  }

  // Below the two runtime bars: those are things that stop FrostMod dead, this is a folder
  // that makes the game slow and fragile. Shown only when nothing louder is up. OneDrive is left
  // out: it is often just Windows' own Documents, and players tripped over the bar.
  if (!runtimeWarning && cloud && !cloudDismissed && cloud.provider !== "OneDrive") {
    const evicted = cloud.count > 0;
    const provider = cloud.provider ?? t("cloud.genericProvider");
    return (
      <Bar
        tone={evicted ? "danger" : "warning"}
        icon={CloudOff}
        body={
          <Trans
            k={evicted ? "cloud.evictedBody" : "cloud.slowBody"}
            values={{ what: <span className="font-semibold">{provider}</span> }}
          />
        }
        pitch={t(evicted ? "cloud.evictedPitch" : "cloud.slowPitch", {
          what: provider,
        })}
        onDismiss={() => setCloudDismissed(true)}
        dismissLabel={t("runtime.dismiss")}
      />
    );
  }

  if (!runtimeWarning) return null;

  // vc90 is the *game's* runtime and vc140 is FrostMod's own, so they need different
  // sentences — "MX Bikes needs this" and "FrostMod needs this" aren't interchangeable
  // when one of the two is visibly working.
  const isGameRuntime = runtimeWarning === "vc90";
  const bodyKey = isGameRuntime ? "runtime.bannerGame" : "runtime.bannerFrostmod";
  // `vc140_x86` never reaches here — the backend keeps it out of `missingRuntimes` because
  // nothing we ship is 32-bit — but the lookup covers it rather than leaving a hole that
  // would render an empty name if that ever changed.
  const nameKey = RUNTIME_NAME_KEY[runtimeWarning];

  return (
    <Bar
      tone="warning"
      body={
        <Trans
          k={bodyKey}
          values={{ what: <span className="font-semibold">{t(nameKey)}</span> }}
        />
      }
      pitch={t("runtime.pitch")}
      action={t("runtime.fixIt")}
      actionIcon={Download}
      busyLabel={t("runtime.installing")}
      busy={installingRuntime}
      onAction={() => void installRuntime(runtimeWarning)}
      onDismiss={dismissRuntimeWarning}
      dismissLabel={t("runtime.dismiss")}
    />
  );
}

/**
 * The bar itself, so the two cases differ in their words and colour rather than in their
 * markup. `danger` is a file crashing the game right now; `warning` is something that
 * won't work when it's reached.
 */
export function Bar({
  tone,
  body,
  pitch,
  icon,
  action,
  actionIcon: ActionIcon,
  busyLabel,
  busy,
  actionDisabled,
  onAction,
  secondary,
  onSecondary,
  onDismiss,
  dismissLabel,
  wrap,
}: {
  tone: "danger" | "warning";
  body: ReactNode;
  pitch: string;
  /** Overrides the tone's default glyph. */
  icon?: typeof Download;
  /** Omitted for a bar with nothing to press — a fix only the player can carry out. */
  action?: string;
  actionIcon?: typeof Download;
  busyLabel?: string;
  busy?: boolean;
  /** The action can't run right now (the game is open); `action` should say why. */
  actionDisabled?: boolean;
  onAction?: () => void;
  /** A quieter second button — advice rather than a fix. */
  secondary?: string;
  onSecondary?: () => void;
  onDismiss: () => void;
  dismissLabel: string;
  /** Let a long message run onto more lines instead of cutting it off. */
  wrap?: boolean;
}) {
  const danger = tone === "danger";
  const Icon = icon ?? (danger ? OctagonAlert : AlertTriangle);
  return (
    <div
      className={`flex items-center gap-2 border-b px-3 py-1 text-xs text-foreground ${
        danger
          ? "border-red-500/25 bg-red-500/10"
          : "border-amber-500/25 bg-amber-500/10"
      }`}
    >
      <Icon className={`size-3.5 shrink-0 ${danger ? "text-red-500" : "text-amber-500"}`} />
      <span className={wrap ? "min-w-0" : "min-w-0 truncate"}>
        {body}
        <span className="ml-1 text-muted-foreground">{pitch}</span>
      </span>

      <div className="ml-auto flex shrink-0 items-center gap-1">
        {secondary && onSecondary && (
          <Button
            size="sm"
            variant="ghost"
            className="h-6 px-2 text-xs"
            onClick={onSecondary}
            disabled={busy}
          >
            {secondary}
          </Button>
        )}
        {action && ActionIcon && onAction && (
          <Button
            size="sm"
            className="h-6 px-2 text-xs"
            onClick={onAction}
            disabled={busy || actionDisabled}
          >
            {busy ? (
              <Loader2 className="size-3 animate-spin" />
            ) : (
              <ActionIcon className="size-3" />
            )}
            {busy ? busyLabel : action}
          </Button>
        )}
        <Button
          size="icon"
          variant="ghost"
          className="size-6"
          onClick={onDismiss}
          disabled={busy}
          aria-label={dismissLabel}
        >
          <X className="size-3.5" />
        </Button>
      </div>
    </div>
  );
}

/**
 * MX Bikes is set to load a profile it can't: the profile's name has a character Windows
 * won't allow in a folder name, or its folder isn't there. The game says nothing and starts a
 * blank profile (default bike, number, setup, kit), which looks like the whole setup was
 * wiped. Read-only: the fix is the rider's, in the game; `global.ini` is never edited here.
 * Renders nothing when the check finds no problem.
 */
export function ProfileBanner() {
  const t = useT();
  const [problem, setProblem] = useState<ProfileProblem | null>(null);
  // Dismissed per problem, so fixing one and hitting another speaks up again.
  const [dismissed, setDismissed] = useState<string | null>(null);

  useEffect(() => {
    let alive = true;
    void getProfileProblem()
      .then((p) => alive && setProblem(p))
      .catch(() => {});
    const stop = onProfileProblem((p) => {
      setProblem(p);
      setDismissed(null);
    });
    return () => {
      alive = false;
      void stop.then((off) => off());
    };
  }, []);

  if (!problem) return null;
  const key = `${problem.kind}:${problem.profile}`;
  if (dismissed === key) return null;

  const illegal = problem.kind === "illegalName";
  const list = problem.existing.map((n) => `"${n}"`).join(", ");
  const base = illegal ? "profile.illegal" : "profile.missing";
  return (
    <Bar
      tone="danger"
      wrap
      body={t(`${base}Body` as "profile.illegalBody", {
        name: problem.profile,
        chars: problem.badChars.join(" "),
      })}
      pitch={t(
        (list ? `${base}PitchPick` : `${base}Pitch`) as "profile.illegalPitch",
        { list },
      )}
      onDismiss={() => setDismissed(key)}
      dismissLabel={t("runtime.dismiss")}
    />
  );
}

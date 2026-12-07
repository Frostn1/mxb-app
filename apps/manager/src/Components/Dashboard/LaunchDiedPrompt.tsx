import { useEffect, useState } from "react";
import { Loader2 } from "lucide-react";
import { Button } from "@frost/shared/Components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogTitle,
} from "@frost/shared/Components/ui/dialog";
import { onLaunchDied, startWithout, type LaunchDied } from "@frost/shared/api/mods";
import { useT } from "@/i18n";

const SHOWN = 6;

/** MX Bikes closed right after starting: offer a start without the mods added since it last worked. */
export default function LaunchDiedPrompt() {
  const t = useT();
  const [died, setDied] = useState<LaunchDied | null>(null);
  const [starting, setStarting] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let alive = true;
    let off: (() => void) | undefined;
    void onLaunchDied((d) => {
      setError(null);
      setDied(d);
    }).then((u) => (alive ? (off = u) : u()));
    return () => {
      alive = false;
      off?.();
    };
  }, []);

  const start = async () => {
    if (!died) return;
    setStarting(true);
    try {
      await startWithout(died.mods.map((m) => m.rel));
      setDied(null);
    } catch (e) {
      setError(String(e));
    } finally {
      setStarting(false);
    }
  };

  const extra = (died?.mods.length ?? 0) - SHOWN;
  return (
    <Dialog open={died !== null} onOpenChange={(open) => !open && !starting && setDied(null)}>
      <DialogContent className="max-w-[460px] gap-4">
        <DialogTitle>{t("launchDied.title")}</DialogTitle>
        <DialogDescription>{t("launchDied.body", { secs: died?.livedSecs ?? 0 })}</DialogDescription>
        <ul className="list-disc pl-5 text-[13px]">
          {died?.mods.slice(0, SHOWN).map((m) => <li key={m.rel}>{m.name}</li>)}
          {extra > 0 && <li className="text-muted-foreground">{t("launchDied.more", { count: extra })}</li>}
        </ul>
        {error && <p className="text-[12px] text-destructive">{error}</p>}
        <DialogFooter>
          <Button variant="outline" onClick={() => setDied(null)} disabled={starting}>
            {t("common.cancel")}
          </Button>
          <Button onClick={() => void start()} disabled={starting}>
            {starting && <Loader2 className="size-4 animate-spin" />}
            {t("launchDied.start")}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}

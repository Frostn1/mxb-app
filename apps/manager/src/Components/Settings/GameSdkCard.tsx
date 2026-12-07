import { useCallback, useEffect, useState } from "react";
import { toast } from "sonner";
import { open as openUrl } from "@tauri-apps/plugin-shell";
import { Button } from "@frost/shared/Components/ui/button";
import { Switch } from "@frost/shared/Components/ui/switch";
import { useI18n } from "@/i18n";
import {
  gameSdkRotateToken,
  gameSdkSetEnabled,
  gameSdkStatus,
  type GameSdkStatus,
} from "../../api/gamesdk";

const DOCS_URL = "https://github.com/Frostn1/mxb-app/blob/main/docs/sdk/game.md";

/**
 * Settings → Game SDK: the local endpoint's switch, its address and token, and the one line
 * that adds the MCP tools to Claude Code. Off until turned on here.
 */
export default function GameSdkCard() {
  const { t } = useI18n();
  const [s, setS] = useState<GameSdkStatus | null>(null);

  const refresh = useCallback(() => void gameSdkStatus().then(setS).catch(() => {}), []);
  useEffect(() => {
    refresh();
    const id = window.setInterval(refresh, 2000);
    return () => window.clearInterval(id);
  }, [refresh]);

  const copy = (text: string) =>
    void navigator.clipboard
      .writeText(text)
      .then(() => toast.success(t("gamesdk.copied")))
      .catch(() => {});

  if (!s) return null;
  const mcpLine = `claude mcp add --transport http mxb-game ${s.url}/mcp --header "Authorization: Bearer ${s.token}"`;
  const feed =
    s.source === "live" ? t("gamesdk.feedLive") : s.source === "replay" ? t("gamesdk.feedReplay") : t("gamesdk.feedNone");

  return (
    <div className="space-y-5">
      <p className="text-sm text-muted-foreground">{feed}</p>

      <div className="flex items-start justify-between gap-4 border-t border-border pt-4">
        <div className="min-w-0">
          <div className="text-sm font-medium">{t("gamesdk.endpoint")}</div>
          <p className="mt-1 text-sm text-muted-foreground">{t("gamesdk.endpointDesc")}</p>
        </div>
        <Switch
          checked={s.enabled}
          onCheckedChange={(on) => void gameSdkSetEnabled(on).then(setS)}
          aria-label={t("gamesdk.endpoint")}
        />
      </div>

      {s.enabled && (
        <div className="space-y-3">
          {s.error && <p className="text-sm text-destructive">{s.error}</p>}
          <Row label={t("gamesdk.address")} value={s.url} onCopy={() => copy(s.url)} copyLabel={t("gamesdk.copy")} />
          <Row
            label={t("gamesdk.token")}
            value={s.token}
            mono
            onCopy={() => copy(s.token)}
            copyLabel={t("gamesdk.copy")}
          />
          <div className="flex items-center justify-between text-sm text-muted-foreground">
            <span>{t("gamesdk.clients", { count: s.clients })}</span>
            <Button
              size="sm"
              variant="outline"
              onClick={() =>
                void gameSdkRotateToken().then((n) => {
                  setS(n);
                  toast.success(t("gamesdk.rotated"));
                })
              }
            >
              {t("gamesdk.rotate")}
            </Button>
          </div>

          <div className="border-t border-border pt-4">
            <div className="text-sm font-medium">{t("gamesdk.mcp")}</div>
            <p className="mt-1 text-sm text-muted-foreground">{t("gamesdk.mcpDesc")}</p>
            <pre className="mt-2 overflow-x-auto whitespace-pre-wrap break-all rounded-md border border-border bg-muted/40 p-2 font-mono text-xs">
              {mcpLine}
            </pre>
            <div className="mt-2 flex justify-end">
              <Button size="sm" variant="outline" onClick={() => copy(mcpLine)}>
                {t("gamesdk.copy")}
              </Button>
            </div>
          </div>
        </div>
      )}

      <div className="flex items-center justify-between gap-4 border-t border-border pt-4">
        <p className="text-sm text-muted-foreground">{t("gamesdk.fair")}</p>
        <Button size="sm" variant="ghost" onClick={() => void openUrl(DOCS_URL)}>
          {t("gamesdk.docs")}
        </Button>
      </div>
    </div>
  );
}

function Row(props: { label: string; value: string; mono?: boolean; onCopy: () => void; copyLabel: string }) {
  return (
    <div className="flex items-center gap-3">
      <span className="w-20 shrink-0 text-sm text-muted-foreground">{props.label}</span>
      <code className={`min-w-0 flex-1 truncate text-sm ${props.mono ? "font-mono" : ""}`}>{props.value}</code>
      <Button size="sm" variant="outline" onClick={props.onCopy}>
        {props.copyLabel}
      </Button>
    </div>
  );
}

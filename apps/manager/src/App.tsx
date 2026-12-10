import { onOverlayFullscreenBlocked } from "@frost/shared/api/overlay";
import { useCallback, useEffect, useLayoutEffect, useState } from "react";
import MiniRail from "./Components/Shell/MiniRail";
import Dashboard from "./Components/Dashboard/Dashboard";
import Setup from "./Components/Setup/Setup";
import LooseSwapPrompt from "./Components/Locker/LooseSwapPrompt";
import { ThemeProvider } from "@frost/shared/Context/Theme";
import { ExtensionAppearance } from "@frost/shared/extensions/ExtensionHost";
import { FrostmodProvider } from "./Context/Frostmod";
import { ConfigContext, MXB_FALLBACK } from "@frost/shared/Context/Config";
import { toast } from "sonner";
import { Toaster } from "@frost/shared/Components/ui/sonner";
import { TooltipProvider } from "@frost/shared/Components/ui/tooltip";
import {
  bikePreviewAvailable,
  getConfig,
  isConfigured,
  listGames,
  onGameFoldersChanged,
  onModsVerify,
  onShopVerify,
  setActiveGame,
  setIntroSeen,
} from "@frost/shared/api/mods";
import { TOUR_DONE_KEY } from "./Components/Tour/Tour";
import { useI18n } from "@/i18n";
import { APP_NAME, setAmbientVars } from "@/i18n";
import { UpdateProvider } from "./Context/Update";
import RuntimeBanner from "./Components/RuntimeBanner/RuntimeBanner";
import SigninGate from "@frost/shared/Components/SigninGate/SigninGate";
import SurveyPrompt from "@frost/shared/Components/Survey/SurveyPrompt";
import SupportPrompt from "@frost/shared/Components/Support/SupportPrompt";
import PetCorner from "./Components/Pet/PetCorner";
import UpdateBanner from "./Components/UpdateBanner/UpdateBanner";
import type { Config, GameId, GameInfo } from "@frost/shared/types";
import { invoke } from "@tauri-apps/api/core";
import Season from "@frost/shared/Components/Season/Season";

const App = () => {
  const { t } = useI18n();
  const [ready, setReady] = useState(false);
  const [config, setConfig] = useState<Config | null>(null);
  // Whether this build can decode real bike geometry (optional local module). Fixed
  // at build time, so fetch it once at startup.
  const [bikePreview, setBikePreview] = useState(false);
  // Static per build, so fetched once at startup alongside `bikePreview`.
  const [games, setGames] = useState<GameInfo[]>([MXB_FALLBACK]);
  const reloadConfig = useCallback(async () => {
    setConfig(await getConfig());
  }, []);

  // This component itself is a lazy chunk so the overlay window never downloads the main app.
  // Announce the first real App paint here, after that chunk has loaded, rather than from the
  // entrypoint while its Suspense fallback is still an intentionally blank frame.
  useEffect(() => {
    let cancelled = false;
    requestAnimationFrame(() =>
      requestAnimationFrame(() => {
        if (!cancelled) void invoke("window_painted").catch(() => {});
      }),
    );
    return () => {
      cancelled = true;
    };
  }, []);

  const switchGame = useCallback(async (id: GameId) => {
    // The backend returns the resulting config, so a game whose folders it couldn't
    // detect comes back with a blank `modsPath` — which renders the setup screen,
    // exactly as it would on a first run.
    setConfig(await setActiveGame(id));
  }, []);

  const activeGame =
    games.find((g) => g.id === (config?.activeGame ?? "mxb")) ?? MXB_FALLBACK;

  // Every translated string can say `{{app}}` / `{{game}}` / `{{site}}` instead of naming
  // the product or a title — see `setAmbientVars`. Set as a layout effect so the first paint after a
  // switch already reads right.
  useLayoutEffect(() => {
    setAmbientVars({
      app: APP_NAME || "MXB App",
      game: activeGame.display,
      site: activeGame.catalogDomain,
    });
  }, [activeGame]);

  // Carry the old webview-only flags into the config once, so an existing install
  // doesn't get shown the intro again the first time that storage is lost.
  useEffect(() => {
    if (!config) return;
    const tour = !config.tourDone && localStorage.getItem(TOUR_DONE_KEY) === "1";
    if (tour) void setIntroSeen({ tour: true }).catch(() => {});
  }, [config]);

  useEffect(() => {
    (async () => {
      try {
        bikePreviewAvailable().then(setBikePreview).catch(() => {});
        listGames()
          .then((g) => {
            if (g.length) setGames(g);
          })
          .catch(() => {});
        if (await isConfigured()) await reloadConfig();
      } catch (err) {
        console.error("Startup failed", err);
      } finally {
        setReady(true);
      }
    })();
  }, [reloadConfig]);

  // The backend corrected a saved folder — an install folder without the game in it, or a
  // user folder that moved. Pick up the new paths so Settings and the library show them.
  useEffect(() => {
    const unlisten = onGameFoldersChanged(() => {
      void reloadConfig().catch(() => {});
    });
    return () => {
      void unlisten.then((off) => off()).catch(() => {});
    };
  }, [reloadConfig]);

  // The overlay can't draw over a game in exclusive fullscreen, and it can't say so
  // itself — it's behind the game. The message waits here, where the player lands the
  // moment they alt-tab to find out why nothing happened.
  useEffect(() => {
    const unlisten = onOverlayFullscreenBlocked(() =>
      toast.warning(t("overlay.fullscreenBlocked"), {
        description: t("overlay.fullscreenBlockedDesc"),
      }),
    );
    return () => {
      void unlisten.then((off) => off()).catch(() => {});
    };
  }, [t]);

  // mxb-mods.com's and mxbikes-shop.com's checks, when they need the user. Each window shows
  // Cloudflare's page and nothing of ours, so the instruction lives here — one toast per site,
  // kept up while its window is and replaced by how it ended.
  useEffect(() => {
    const watch = (
      id: string,
      prefix: "modsVerify" | "shopVerify",
      subscribe: typeof onModsVerify,
    ) =>
      subscribe(({ state, site }) => {
        const text = t(`${prefix}.${state}` as const, { site });
        if (state === "shown") {
          toast.info(text, { id, duration: Infinity });
        } else if (state === "cleared") {
          toast.success(text, { id, duration: 3000 });
        } else {
          toast.warning(text, { id });
        }
      });
    const unlisten = [
      watch("mods-verify", "modsVerify", onModsVerify),
      watch("shop-verify", "shopVerify", onShopVerify),
    ];
    return () => {
      for (const off of unlisten) void off.then((fn) => fn()).catch(() => {});
    };
  }, [t]);

  // Block the webview's browser refresh/find shortcuts.
  useEffect(() => {
    const handler = (e: KeyboardEvent) => {
      if (
        (e.ctrlKey && (e.code === "KeyF" || e.code === "KeyR")) ||
        e.code === "F5"
      ) {
        e.preventDefault();
      }
    };
    window.addEventListener("keydown", handler);
    return () => window.removeEventListener("keydown", handler);
  }, []);

  return (
    <ThemeProvider>
      {/* Extension looks draw over the colorway, so they live inside the theme. */}
      <ExtensionAppearance />
      <FrostmodProvider>
        <TooltipProvider delayDuration={300}>
          <UpdateProvider>
            {/* Flexbox column (not grid rows) so WKWebView on macOS gives `main`
                its full height — WebKit won't resolve a child's `height:100%`
                against a `1fr` grid track, which collapsed the app to content
                height when a view's content was short. */}
            <div className="flex h-screen flex-col overflow-hidden">
              {/* Before there is a config there is nothing to navigate, but the window
                  still has to be draggable and closable — a startup that stalls behind a
                  slow folder scan must not need the task manager. The Dashboard renders
                  the full rail in place of this as soon as it mounts. */}
              {!ready && <MiniRail />}
              <main className="flex min-h-0 flex-1 flex-col overflow-hidden bg-background text-foreground">
                <Season />
                {ready && (
                  // The provider wraps *both* branches, not just the dashboard: the setup
                  // screen carries the game switcher, and someone who switched to a game
                  // they haven't installed needs a way back without restarting the app.
                  <ConfigContext.Provider
                    value={{
                      config: config ?? { modsPath: "" },
                      reloadConfig,
                      bikePreview,
                      games,
                      game: activeGame,
                      switchGame,
                    }}
                  >
                    {/* Setup stays here until it has both a mods folder and the explicit
                        final choice. A blank folder can also mean a switch to a game we
                        couldn't locate.

                        The dashboard is keyed by game: switching titles changes every
                        folder it reads, and its views fetch on mount. Remounting is what
                        makes "switch game" mean "start over here" rather than leaving the
                        previous game's library and Manage list on screen. */}
                    {config?.modsPath && config.setupComplete ? (
                      <Dashboard key={activeGame.id} />
                    ) : (
                      <>
                      <MiniRail />
                      {/* Above the update banner on purpose: one is a broken state the
                          player can fix right now, the other is an offer. Updating the app
                          wouldn't put the missing runtime on their PC anyway. */}
                      <RuntimeBanner />
                      <UpdateBanner />
                      <Setup
                        onComplete={reloadConfig}
                        game={activeGame}
                        games={games}
                        // No saved config at all = a genuine first run, so ask which
                        // game before anything else. A blank `modsPath` on an existing
                        // config means we got here by switching, and that's already answered.
                        firstRun={!config?.setupComplete}
                      />
                      </>
                    )}
                  </ConfigContext.Provider>
                )}
              </main>
            </div>
            <Toaster />
            {/* The Steam sign-in wall, mounted unconditionally so it can cover setup, the
                dashboard and the pre-config state alike. It shows itself only when the gate
                says a sign-in is required. */}
            <SigninGate />
            {/* Offer to register loose model-swap folders once the app is set up and the
                intro tour is out of the way. */}
            {ready && config && <LooseSwapPrompt />}
            {/* Pip, the free pet, in the corner once the app is set up (Settings → Appearance). */}
            {ready && config?.modsPath && config.setupComplete && <PetCorner />}
            {/* The survey prompt. Shows itself rarely and on its own schedule — the decision
                is in `crates/core/src/survey.rs`, not here. Mounted last so it sits over the
                shell and under the sign-in wall. */}
            <SurveyPrompt />
            <SupportPrompt />
          </UpdateProvider>
        </TooltipProvider>
      </FrostmodProvider>
    </ThemeProvider>
  );
};

export default App;

import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { ExtGameLive } from "@frost/shared/extensions/data";

/** The Game SDK's status and local endpoint settings (`src-tauri/src/gamesdk.rs`). */
export interface GameSdkStatus {
  enabled: boolean;
  port: number;
  token: string;
  url: string;
  /** `live`, `replay` or `none`. */
  source: string;
  clients: number;
  error: string | null;
}

export const gameSdkStatus = () => invoke<GameSdkStatus>("gamesdk_status");
export const gameSdkSetEnabled = (on: boolean) => invoke<GameSdkStatus>("gamesdk_set_enabled", { on });
export const gameSdkRotateToken = () => invoke<GameSdkStatus>("gamesdk_rotate_token");

/**
 * The live feed for extensions. One window subscription, shared by every frame that asked:
 * the backend only sends frames to the window while at least one is listening.
 */
const frameFns = new Set<(s: unknown) => void>();
const eventFns = new Set<(e: unknown) => void>();
let stopListening: (() => void) | null = null;

function startListening() {
  void invoke("gamesdk_watch", { on: true });
  const offs: Promise<() => void>[] = [
    listen("gamesdk://frame", (e) => frameFns.forEach((fn) => fn(e.payload))),
    listen("gamesdk://event", (e) => eventFns.forEach((fn) => fn(e.payload))),
  ];
  stopListening = () => {
    void invoke("gamesdk_watch", { on: false });
    offs.forEach((p) => void p.then((off) => off()));
  };
}

export const gameLive: ExtGameLive = {
  snapshot: () => invoke("gamesdk_snapshot"),
  track: () => invoke("gamesdk_track"),
  subscribe(onFrame, onEvent) {
    frameFns.add(onFrame);
    eventFns.add(onEvent);
    if (!stopListening) startListening();
    return () => {
      frameFns.delete(onFrame);
      eventFns.delete(onEvent);
      if (frameFns.size === 0 && stopListening) {
        stopListening();
        stopListening = null;
      }
    };
  },
};

import { invoke } from "@tauri-apps/api/core";

/** Where an accepted friend is riding, as their own app last reported it. */
export interface FriendPresence {
  serverName: string;
  /** `host:port` when their app launched the game; null when only the name is known. */
  address: string | null;
  track: string | null;
  riders: number | null;
  updatedAt: number;
}

export interface Friend {
  accountId: string;
  riderName: string;
  /** Null when they are offline, hiding their presence, or not on a server. */
  presence: FriendPresence | null;
  /** When they were last around, in ms. Null when unknown or hidden; absent from an older control plane. */
  lastSeenAt: number | null;
}

export interface RiderPaint {
  slot: string;
  fileName: string;
  sha256: string;
  size: number;
  relDest: string;
}

export interface RiderModels {
  rider?: string;
  helmet?: string;
  boots?: string;
  bikes?: { bikeId: string; swap: string }[];
}

export interface FriendProfile extends Friend {
  avatar: string;
  loadout: {
    bikes: { bikeId: string; paints: RiderPaint[] }[];
    models: RiderModels | null;
  };
}

export interface FriendLocalModels {
  bikes: {
    bikeId: string;
    modelSource: string | null;
    paintPaths: string[];
    paintName: string | null;
  }[];
  rider: string | null;
  helmet: string | null;
  boots: string | null;
  riderName: string | null;
  helmetName: string | null;
  bootsName: string | null;
  helmetPaint: string | null;
  suitPaint: string | null;
  bootsPaint: string | null;
  glovesPaint: string | null;
  gogglesPaint: string | null;
}

export interface Person {
  accountId: string;
  riderName: string;
}

export interface FriendsState {
  /** `ABCD-EFGH`. */
  friendCode: string;
  /** The control plane's own "hide my presence". */
  hidePresence: boolean;
  friends: Friend[];
  incoming: Person[];
  outgoing: Person[];
}

export type Relation = "none" | "friends" | "pending_out" | "pending_in";

export interface SearchResult extends Person {
  relation: Relation;
}

export const friendsList = () => invoke<FriendsState>("friends_list");

/** The click that turns friends on: claims the account the list needs (none exists before). */
export const friendsEnable = () => invoke<FriendsState>("friends_enable");

export const friendsProfile = (accountId: string) =>
  invoke<FriendProfile>("friends_profile", { accountId });

export const friendsMyProfile = () => invoke<FriendProfile>("friends_my_profile");

export const friendsSyncPaints = (accountId: string) =>
  invoke<{ installed: number; skipped: number }>("friends_sync_paints", { accountId });

export const friendsLocalModels = (accountId: string | "me") =>
  invoke<FriendLocalModels>("friends_local_models", { accountId });

export const friendsPaintThumb = (sha256: string) =>
  invoke<string>("friends_paint_thumb", { sha256 });

export const friendsSearch = (query: string) =>
  invoke<{ results: SearchResult[] }>("friends_search", { query }).then((r) => r.results);

/** Ask a rider from a search result. */
export const friendsRequestAccount = (accountId: string) =>
  invoke<{ status: "pending" | "friends"; riderName: string }>("friends_request", { accountId });

/** Ask whoever owns a friend code. */
export const friendsRequestCode = (friendCode: string) =>
  invoke<{ status: "pending" | "friends"; riderName: string }>("friends_request", { friendCode });

export const friendsRespond = (accountId: string, accept: boolean) =>
  invoke<{ status: string }>("friends_respond", { accountId, accept });

/** Unfriend, or cancel a request you sent. */
export const friendsRemove = (accountId: string) => invoke<unknown>("friends_remove", { accountId });

export const friendsHidePresence = (hide: boolean) =>
  invoke<{ hidePresence: boolean }>("friends_hide_presence", { hide });

/** The local switch for this app reporting where the rider is. */
export const setFriendsPresence = (enabled: boolean) =>
  invoke<void>("set_friends_presence", { enabled });

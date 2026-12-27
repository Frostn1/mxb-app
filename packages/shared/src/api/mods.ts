import { invoke } from "@tauri-apps/api/core";
import { preferMirror } from "./catalog";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  SharePreview,
  Attachment,
  ModsDehydrated,
  HealthReport,
  ReshadeHealth,
  GraphicsPreset,
  GraphicsPresetOutcome,
  GraphicsPresetStatus,
  HiresConverted,
  TrainersRepaired,
  TrainerRepairStatus,
  BikeModels,
  BikeSounds,
  DropCommitItem,
  DropOutcome,
  DropPlan,
  DropPreview,
  LooseSwapBike,
  OrphanedSetup,
  DisableSwapsReport,
  RegisterReport,
  Config,
  DownloadOption,
  DownloadRecord,
  LedgerRow,
  NewDownload,
  FrostmodInstallReport,
  FrostmodReload,
  FrostmodStatus,
  RuntimeInstallOutcome,
  RuntimeRepairReport,
  VcRuntime,
  InstalledMod,
  InstallProgress,
  LaunchOutcome,
  LibraryEntry,
  Loadout,
  ModDetail,
  ModEntry,
  ModRating,
  ModsStateOutcome,
  ModSummary,
  StatePlan,
  PkzMeta,
  PaintTexture,
  StudioImage,
  BuildTexture,
  PaintDest,
  SavedPaint,
  PaintTemplate,
  BikeModel,
  EdfNode,
  RiderModel,
  RiderPart,
  GearPaints,
  Preset,
  PresetApplyOutcome,
  ReshadeApplyOutcome,
  ReshadeStatus,
  SwapApplyOutcome,
  ReloadOutcome,
  BundlePlan,
  BundleProgress,
  SharePlan,
  FileShare,
  LiveShareInfo,
  GameId,
  GameInfo,
  LockedFile,
} from "../types";
import type { BaseTKey } from "../i18n/core";
import { isHost, readDownloadPrefs, type DownloadPrefs } from "../lib/downloadPrefs";
import { RecentPromiseCache } from "../lib/recentPromiseCache";

/** Results per page (mirrors `PER_PAGE` in the Rust backend). */
export const SEARCH_PAGE_SIZE = 24;

export interface ModCategory {
  id: number;
  label: BaseTKey;
}

/** A top-level kind of mod, with its filter categories and install folder. */
export interface ModType {
  id: string;
  label: BaseTKey;
  /**
   * The same noun as it reads *inside* a sentence ("Search tracks…").
   * A separate key rather than `label.toLowerCase()` — German capitalizes its
   * nouns everywhere, so lowercasing a translated label produces broken German.
   */
  labelInline: BaseTKey;
  /** Parent WordPress category id (also the "All" filter). */
  categoryId: number;
  categories: ModCategory[];
  /** Relative folder under the game root, e.g. `mods/tracks`. */
  installSubpath: string;
}

/** Routes an install to the ReShade preset folder instead of the mods tree. Must match
 *  `reshade::SUBPATH` in the backend. Declared here rather than beside the mod type that
 *  uses it because that one is a `const` array evaluated at module load. */
export const RESHADE_SUBPATH = "reshade";
/** Native game plugins live beside the game, not in the Documents mods tree. */
export const GAME_PLUGINS_SUBPATH = "plugins";

/** Routes an install by what the download holds, each item to its own folder, through the
 *  review sheet. For a category that mixes kinds of mod, like Bikelife's liveries and
 *  streetwear. Must match `install::AUTO_SUBPATH` in the backend. */
export const AUTO_SUBPATH = "auto";

/** Where an auto-routed type's mods can end up, for "is it installed" checks. */
export const AUTO_SCAN_SUBPATHS = ["mods/bikes", "mods/rider"];

/**
 * Browse categories per game.
 *
 * mxb-mods.com and gpb-mods.com run the same WordPress build, but their category *ids*
 * are unrelated — each site numbered its own taxonomy. The GP ids below come from
 * `gpb-mods.com/wp-json/wp/v2/categories`.
 */
const MOD_TYPES_BY_GAME: Record<GameId, ModType[]> = {
  mxb: [],
  gpb: [
    {
      id: "tracks",
      label: "modType.tracks",
      labelInline: "modType.tracksInline",
      categoryId: 29,
      installSubpath: "mods/tracks",
      categories: [
        { id: 29, label: "browseCat.all" },
        { id: 68, label: "browseCat.raceTracks" },
        { id: 69, label: "browseCat.kartTracks" },
      ],
    },
    {
      id: "bikes",
      label: "modType.bikes",
      labelInline: "modType.bikesInline",
      categoryId: 18,
      installSubpath: "mods/bikes",
      categories: [
        { id: 18, label: "browseCat.all" },
        { id: 72, label: "browseCat.newBikes" },
        { id: 71, label: "browseCat.liveries" },
        { id: 77, label: "browseCat.sounds" },
        { id: 76, label: "browseCat.others" },
      ],
    },
    {
      id: "rider",
      label: "modType.rider",
      labelInline: "modType.riderInline",
      categoryId: 9,
      installSubpath: "mods/rider",
      categories: [
        { id: 9, label: "browseCat.all" },
        { id: 54, label: "browseCat.riderModels" },
        { id: 55, label: "browseCat.suitPaints" },
        { id: 51, label: "browseCat.helmets" },
        { id: 70, label: "browseCat.helmetModels" },
      ],
    },
    {
      id: "misc",
      label: "modType.misc",
      labelInline: "modType.miscInline",
      categoryId: 30,
      installSubpath: "mods/misc",
      categories: [
        { id: 30, label: "browseCat.all" },
        { id: 31, label: "browseCat.plugins" },
        { id: 32, label: "browseCat.tools" },
        { id: 33, label: "browseCat.menuBackgrounds" },
      ],
    },
  ],
};

/** The MX Bikes catalog — the app's original browse tree. */
export const MOD_TYPES: ModType[] = [
  {
    id: "tracks",
    label: "modType.tracks",
    labelInline: "modType.tracksInline",
    categoryId: 22,
    installSubpath: "mods/tracks",
    categories: [
      { id: 22, label: "browseCat.all" },
      // Beginner / Intermediate / Pro (300-302) were deleted from mxb-mods and answer 400; the
      // tracks they held now sit directly under Tracks. Check ids against /categories.
      { id: 119, label: "browseCat.assets" },
    ],
  },
  {
    id: "bikes",
    label: "modType.bikes",
    labelInline: "modType.bikesInline",
    categoryId: 29,
    installSubpath: "mods/bikes",
    categories: [
      { id: 29, label: "browseCat.all" },
      { id: 45, label: "browseCat.newBikes" },
      { id: 37, label: "browseCat.liveries" },
      { id: 46, label: "browseCat.sounds" },
    ],
  },
  {
    id: "rider",
    label: "modType.rider",
    labelInline: "modType.riderInline",
    categoryId: 30,
    installSubpath: "mods/rider",
    categories: [
      { id: 30, label: "browseCat.all" },
      { id: 35, label: "browseCat.riderKit" },
      { id: 313, label: "browseCat.helmets" },
      { id: 127, label: "browseCat.helmetPaints" },
      { id: 32, label: "browseCat.gloves" },
      { id: 343, label: "browseCat.boots" },
      { id: 126, label: "browseCat.bootPaints" },
      { id: 36, label: "browseCat.protection" },
      { id: 135, label: "browseCat.protectionPaints" },
    ],
  },
  {
    id: "reshade",
    label: "modType.reshade",
    labelInline: "modType.reshadeInline",
    // mxb-mods' "ReShade Presets" category. Scoped to it alone rather than to its Misc
    // parent (40): the installer knows how to route a preset, and would have nowhere to
    // put the plugins and tools filed alongside it.
    categoryId: 174,
    // Not a `mods/` folder at all — the game's install dir. `reshade::SUBPATH` is what the
    // backend routes on; see `install::extract_and_place`.
    installSubpath: RESHADE_SUBPATH,
    categories: [{ id: 174, label: "browseCat.all" }],
  },
  {
    id: "bikelife",
    label: "modType.bikelife",
    labelInline: "modType.bikelifeInline",
    // mxb-mods' "Bikelife" category, the street and wheelie scene. It sits under Misc (40)
    // and mixes supermoto liveries and builds with streetwear, so a download is sorted by
    // what it holds (each item into bikes or rider) instead of into one folder.
    categoryId: 175,
    installSubpath: AUTO_SUBPATH,
    categories: [{ id: 175, label: "browseCat.all" }],
  },
];

/** Does this mod type install outside the mods tree? Only ReShade presets do. */
export function installsOutsideMods(modType: ModType): boolean {
  return modType.installSubpath === RESHADE_SUBPATH;
}

/** Does this type sort each download by content, rather than own one folder? It then has no
 *  Library tab of its own, and "installed" is looked up across [`AUTO_SCAN_SUBPATHS`]. */
export function routesByContent(modType: ModType): boolean {
  return modType.installSubpath === AUTO_SUBPATH;
}

/** The choices an auto-routed type's "Install to" offers: sort by content (the default), or
 *  straight into one of the folders it sorts into. */
export const AUTO_ROUTES = [AUTO_SUBPATH, ...AUTO_SCAN_SUBPATHS];

/** The label key for an [`AUTO_ROUTES`] choice. */
export function autoRouteLabel(route: string): BaseTKey {
  if (route === "mods/bikes") return "modType.bikes";
  if (route === "mods/rider") return "modType.rider";
  return "modType.autoDest";
}

/**
 * What an install is actually sent to the installer as: the subpath and the folder under it.
 *
 * A type with a folder of its own installs there, into the picked folder. An auto-routed one
 * (Bikelife) installs by the route picked or remembered for it, read by [`AUTO_ROUTES`]: sorted
 * by content, or the root of bikes/rider. Anything else remembered for it (an empty folder
 * from an older build, a track folder) means "sorted by content" — never another type's root.
 */
export function installTarget(
  modType: ModType,
  picked: string,
): { subpath: string; destFolder: string } {
  if (!routesByContent(modType)) return { subpath: modType.installSubpath, destFolder: picked };
  const subpath = AUTO_ROUTES.includes(picked) ? picked : AUTO_SUBPATH;
  return { subpath, destFolder: "" };
}

/** Bike makes and model words a listing title names a bike by. */
const BIKE_TITLE =
  /\b(ktm|husqvarna|husky|gas ?gas|honda|yamaha|kawasaki|suzuki|beta|sherco|tm racing|fantic|triumph|stark|sx-?f|exc-?f?|yz-?f?|crf|kx-?f?|rm-?z|fc|tc|mc-?f?|smr?|supermoto|motard)\b/i;

/** Does a listing's title name a bike? How a Bikelife post (liveries, builds and streetwear
 *  under one category) is told apart from its streetwear for the dialog's subtitle. */
export function titleNamesBike(title: string | undefined | null): boolean {
  return !!title && BIKE_TITLE.test(title);
}

/** The folders a type's installed mods are found in. */
export function scanSubpaths(modType: ModType): string[] {
  return routesByContent(modType) ? AUTO_SCAN_SUBPATHS : [modType.installSubpath];
}

/** The folder an installed mod of `modType` is in, from its path: the type's own, or for an
 *  auto-routed type whichever of [`AUTO_SCAN_SUBPATHS`] holds it. What Uninstall is given. */
export function entrySubpath(path: string, modType: ModType): string {
  if (!routesByContent(modType)) return modType.installSubpath;
  const norm = path.replace(/\\/g, "/").toLowerCase();
  return AUTO_SCAN_SUBPATHS.find((s) => norm.includes(`/${s}/`)) ?? AUTO_SCAN_SUBPATHS[0];
}

/** The types a store purchase can be filed under. Never an auto-routed one: the shop places a
 *  purchase whole and frees its download straight after, so there's nothing left for a review
 *  to sort. The store's "Freeride / FMX / BikeLife" category would otherwise match Bikelife
 *  by name. */
export function purchaseModTypes(game: GameId | undefined): ModType[] {
  return modTypesFor(game).filter((mt) => !routesByContent(mt));
}

/** Every folder the Library and the purchase checks scan for `game`: each type's own, with
 *  an auto-routed type standing for the folders it sorts into. */
export function librarySubpaths(game: GameId | undefined): string[] {
  return [...new Set(modTypesFor(game).flatMap(scanSubpaths))];
}

MOD_TYPES_BY_GAME.mxb = MOD_TYPES;

/** Browse tree for `game`, falling back to MX Bikes' for an id we don't know. */
export function modTypesFor(game: GameId | undefined): ModType[] {
  return MOD_TYPES_BY_GAME[game ?? "mxb"] ?? MOD_TYPES;
}

export const DEFAULT_MOD_TYPE = MOD_TYPES[0];

/** The titles this build can drive, with their capabilities. */
export function listGames(): Promise<GameInfo[]> {
  return invoke<GameInfo[]>("list_games");
}

/**
 * Switch which game the app drives. Returns the resulting config — a game being opened
 * for the first time has its folders auto-detected, and comes back with `modsPath` blank
 * when detection found nothing, which is the caller's cue to send the user to setup.
 */
export function setActiveGame(game: GameId): Promise<Config> {
  return invoke<Config>("set_active_game", { game });
}

/** Cosmetic slots this profile actually has, in `profile.ini` order. The two games
 *  don't offer the same ones, so the preset editor asks rather than assuming. */
export function presetsSlots(profile: string): Promise<string[]> {
  return invoke<string[]>("presets_slots", { profile });
}

/** Normalize a mod title or filename into a comparison key. `.pnt` is in the list
 *  because paints and liveries are installed files too — see `lib/installedMatch`. */
export function normalizeModName(s: string): string {
  return s
    .toLowerCase()
    .replace(/\.(pkz|zip|rar|7z|pnt)$/i, "")
    .replace(/[^a-z0-9]+/g, "");
}

export function isConfigured(): Promise<boolean> {
  return invoke<boolean>("is_configured");
}

export function getConfig(): Promise<Config> {
  return invoke<Config>("get_config");
}

export function createConfig(config: Config): Promise<boolean> {
  return invoke<boolean>("create_config", { config });
}

/** Mark the first-run flow complete after the optional integration choice is settled. */
export function completeSetup(): Promise<void> {
  return invoke<void>("complete_setup");
}

export type GameFolderCorrection = "mods-subfolder" | "profiles-subfolder";

/** Preview the game-folder path setup will save, including a one-level correction. */
export function normalizeGameFolder(path: string): Promise<{
  path: string;
  correction: GameFolderCorrection | null;
}> {
  return invoke("normalize_game_folder", { path });
}

/** A picked folder checked against where the game keeps its user folder on this PC. */
export interface GameFolderCheck {
  /** What will be stored — the pick, or the folder above a picked `mods`/`profiles`. */
  path: string;
  correction: GameFolderCorrection | null;
  /** The game's user folder under the Documents known folder (may be on OneDrive or
   *  another drive), or null when it can't be worked out. */
  expected: string | null;
  matchesExpected: boolean;
  exists: boolean;
  hasMods: boolean;
  hasProfiles: boolean;
  isModsTree: boolean;
  /** Holds what the app reads, wherever it is. */
  usable: boolean;
}

/** Check a picked folder (or, with `""`, just report the expected one). */
export function inspectGameFolder(path: string, game?: GameId): Promise<GameFolderCheck> {
  return invoke<GameFolderCheck>("inspect_game_folder", { path, game });
}

/** Change only the MX Bikes folder — an empty string re-runs auto-detection. Unlike
 *  `createConfig`, the rest of the settings are preserved. Resolves to the folder actually
 *  adopted: picking the `mods` folder settles on the game folder above it. */
export function setModsPath(path: string): Promise<string> {
  return invoke<string>("set_mods_path", { path });
}

/** Persist that the intro slideshow and/or the guided tour is done. */
export function setIntroSeen(opts: {
  welcome?: boolean;
  tour?: boolean;
  getStarted?: boolean;
}): Promise<void> {
  return invoke<void>("set_intro_seen", {
    welcome: opts.welcome ?? false,
    tour: opts.tour ?? false,
    getStarted: opts.getStarted ?? false,
  });
}

/** Persist that this version's release showcase has been seen. */
export function setSeenVersion(version: string): Promise<void> {
  return invoke<void>("set_seen_version", { version });
}

/** Whether this build can decode real bike geometry for the 3D preview. Public
 *  builds without the optional local module return false, so the UI hides it. */
export function bikePreviewAvailable(): Promise<boolean> {
  return invoke<boolean>("bike_preview_available");
}

/* ── Locked GUID reader ────────────────────────────────────────────────────────────── */

/** Whether this build can read which GUID a file is locked to. Needs the optional local
 *  module, like the bike preview. */
export function guidReaderAvailable(): Promise<boolean> {
  return invoke<boolean>("guid_reader_available");
}

/** Every file under `paths`, with the GUID each is locked to. Folders are walked. */
export function readLockedGuids(paths: string[]): Promise<LockedFile[]> {
  return invoke<LockedFile[]>("read_locked_guids", { paths });
}

/** Whether this build can lock content with mxbsecure (the packer is a local-only module). */
export function contentSecureAvailable(): Promise<boolean> {
  return invoke<boolean>("content_secure_available");
}

/** Turn the experimental mxbsecure tab on or off. */
export function setMxbsecureEnabled(enabled: boolean): Promise<void> {
  return invoke<void>("set_mxbsecure_enabled", { enabled });
}

/** What locking a file produced: where the blob is, and the key to keep once. */
export interface SecureLockOutcome {
  blobPath: string;
  assetId: string;
  keyId: string;
  key: string;
  plainBytes: number;
  blobBytes: number;
}

/** Lock a file into a `.mxbsecure` blob. The source is only read. */
export function mxbsecureLock(src: string, outDir?: string): Promise<SecureLockOutcome> {
  return invoke<SecureLockOutcome>("mxbsecure_lock", { src, outDir: outDir ?? null });
}

/** Decrypt the blob with the key and check it matches the original, byte for byte. */
export function mxbsecureVerify(blobPath: string, key: string, original: string): Promise<boolean> {
  return invoke<boolean>("mxbsecure_verify", { blobPath, key, original });
}

/** The Steam account signed in on this machine, or null if it can't be read. */
export function secureSteamId(): Promise<string | null> {
  return invoke<string | null>("secure_steam_id");
}

/** What provisioning a key produced: where the .mxbkey landed, and the Steam ID it's bound to. */
export interface SecureProvisionOutcome {
  mxbkeyPath: string;
  steamId: string;
}

/**
 * Bind a content key to the live Steam account (and the machine) and store it as a .mxbkey for
 * offline play. `secretB64` is the per-provision secret from `/v1/keys/grant`, folded into the
 * seal so a leaked .mxbkey can't be re-derived from the public Steam ID; omit it only on the
 * local Lock-tab test path, which then binds to Steam ID + machine alone.
 */
export function mxbsecureProvision(
  blobPath: string,
  key: string,
  secretB64?: string,
): Promise<SecureProvisionOutcome> {
  return invoke<SecureProvisionOutcome>("mxbsecure_provision", { blobPath, key, secretB64 });
}

/** Open the blob offline from its .mxbkey (no server), and check it matches the original. */
export function mxbsecureOpenOffline(blobPath: string, original: string): Promise<boolean> {
  return invoke<boolean>("mxbsecure_open_offline", { blobPath, original });
}

/** Where a provisioned `.mxbkey` was written, and the Steam account it opens for. */
export interface SecureProvisionOutcome {
  mxbkeyPath: string;
  steamId: string;
  /** Where the file is now: moved into the mods tree when it was picked from outside it. */
  installedPath?: string;
}

/** Where a secured file picked from outside the mods tree goes. For a paint, `area` is
 *  `bike`, `helmet`, `goggles`, `boots`, `suit` or `gloves` and `name` the bike or gear model;
 *  for a package, `area` is `tracks`, `bikes`, `helmets`, `boots` or `riders`. */
export interface SecureInstallTarget {
  area: string;
  name?: string;
}

/** What a picked secured file is (from its header) and whether it is already in the mods tree. */
export interface SecureInstallInfo {
  gameName: string;
  kind: "paint" | "package";
  inModsTree: boolean;
}

export function mxbsecureInstallInfo(blobPath: string): Promise<SecureInstallInfo> {
  return invoke<SecureInstallInfo>("mxbsecure_install_info", { blobPath });
}

/** Unlock purchased secured content for offline play — the only way a content key reaches a
 *  machine. Reads the asset id from the blob's own header,
 *  proves entitlement at `/v1/keys/grant`, and seals the released key to THIS machine (DPAPI),
 *  so the stored `.mxbkey` is useless if copied. From then on it opens offline for up to 30
 *  days between check-ins; the app renews the key lease silently whenever it is online.
 *
 *  A file outside the mods tree needs `target`: it is moved there with its key after the
 *  unlock, and the call only succeeds once both are in place. */
export function mxbsecureUnlock(
  blobPath: string,
  target?: SecureInstallTarget,
): Promise<SecureProvisionOutcome> {
  return invoke<SecureProvisionOutcome>("mxbsecure_unlock", { blobPath, target: target ?? null });
}

/** One secured file on disk and what can be shown about it without the key. */
export interface SecureStatusItem {
  blobPath: string;
  gameName: string;
  assetId: string;
  /** The store title, or null when the file isn't a known/registered asset. */
  title: string | null;
  registered: boolean;
  owned: boolean;
  available: boolean;
  /** Access was taken back — the creator removed you as a buyer, or withdrew the asset. The
   *  key has already been deleted from this PC when this is true, so `unlocked` is false
   *  beside it; this is the reason why. */
  revoked: boolean;
  unlocked: boolean;
  /** The blob's header parsed — false for a truncated or non-mxbsecure file, still listed. */
  readable: boolean;
  /** A key file sits beside the blob (whether or not it opens for this account). */
  hasKey: boolean;
}

/** The secured files present on disk, each with its status — so a locked `.mxbsecure` can be
 *  shown with its store name and why it isn't playing yet, without the content key. */
export function mxbsecureStatus(): Promise<SecureStatusItem[]> {
  return invoke<SecureStatusItem[]>("mxbsecure_status");
}

/** Try to unlock every secured `.mxbsecure` that doesn't have a key yet, so content you own just
 *  works. Called on the moments that change the answer (startup, install, opening the Library, a
 *  sign-in, the game launching); throttled, so calling it often is cheap. `force` skips the
 *  throttle for a fresh sign-in, whose new identity decides entitlement. Returns how many were
 *  newly unlocked. */
export function mxbsecureAutoUnlock(force = false): Promise<number> {
  return invoke<number>("mxbsecure_auto_unlock", { force });
}

/** What a key repair pass did. `restored` came back from the app's own key vault with no
 *  network at all; `reprovisioned` needed a fresh `/v1/keys/grant`; `unresolved` could not be
 *  fixed here (not enrolled, not entitled, no Steam, or offline with nothing vaulted). */
export interface SecureRepairOutcome {
  checked: number;
  restored: number;
  reprovisioned: number;
  unresolved: number;
  /** Keys handed back during the pass because this account is no longer entitled. Repair is
   *  where a player lands when content stopped appearing, so it has to be able to say that it
   *  stopped on purpose rather than look like a repair that did nothing. */
  revoked: number;
}

/** Put back every secured key that has gone missing — the fix for a `.mxbsecurekey` deleted by
 *  accident, and the first thing to try when secured content stops showing up in game. Restores
 *  the app's vaulted copy first (offline, instant); only a key that isn't vaulted is fetched
 *  again from the control plane, which is free but needs to be online. */
export function mxbsecureRepairKeys(): Promise<SecureRepairOutcome> {
  return invoke<SecureRepairOutcome>("mxbsecure_repair_keys");
}

/** Start linking this account to Steam: returns a Steam OpenID URL to open in the browser.
 *  Completing it there sets your account's Steam ID (via /v1/steam/return), which is what
 *  grant checks before releasing a content key. */
export function steamLinkStart(): Promise<string> {
  return invoke<string>("steam_link_start");
}

/** The Steam ID this account is currently linked to on the control plane, or null if not
 *  linked yet. Reflects sign-in state and lets the UI poll for completion. */
export function steamLinkStatus(): Promise<string | null> {
  return invoke<string | null>("steam_link_status");
}

/** Why secured files on disk stayed locked or out of the game, when the player can fix it
 *  here: `enroll` (no invite code yet), `steam` (no Steam account linked), `rental-ended`,
 *  `rental-offline` (a rented mod's key ran out with no internet to renew it) or `frostmod`
 *  (FrostMod isn't running in the game, so secured paints, gear and bikes can't be added to
 *  the game's lists after it starts). */
export interface MxbsecureBlocked {
  reason: "enroll" | "steam" | "frostmod" | "rental-ended" | "rental-offline";
  count: number;
}

/** Fires when an auto-unlock pass leaves secured files locked for one of those reasons. */
export function onMxbsecureBlocked(
  cb: (payload: MxbsecureBlocked) => void,
): Promise<UnlistenFn> {
  return listen<MxbsecureBlocked>("mxbsecure-blocked", (event) => cb(event.payload));
}

/** Secured content whose keys the app just deleted because this account may no longer open it
 *  — the creator removed you as a buyer, or withdrew the asset. Named for the message, since a
 *  file quietly vanishing from the game is the thing worth explaining. */
export interface MxbsecureRevoked {
  names: string[];
}

/** Fires when a pass takes back the keys for content this account is no longer entitled to.
 *
 *  A `.mxbsecure` key is sealed to the buyer's PC and opens offline (on a 30-day key lease that
 *  is about the account, not the asset), so removing a buyer on the site could never reach a
 *  machine that had already unlocked. The app now asks on every unlock
 *  pass whether it may still hold what it holds, and deletes both copies of the key (the one
 *  beside the blob and the one in its vault) when the answer is no. This is that moment. */
export function onMxbsecureRevoked(cb: (payload: MxbsecureRevoked) => void): Promise<UnlistenFn> {
  return listen<MxbsecureRevoked>("mxbsecure-revoked", (event) => cb(event.payload));
}

/** This player's own MX Bikes GUID, read out of the running game. `null` when the game
 *  isn't running or hasn't signed in to Steam yet — the ordinary case, not an error. */
export function localGuid(): Promise<string | null> {
  return invoke<string | null>("local_guid");
}

/** The order a browse listing comes back in. Mirrors `ModSort` on the Rust side. */
export type ModSort =
  | "newest"
  | "oldest"
  | "popularAll"
  | "popularMonth"
  | "popularWeek";

/** The sort choices Browse offers, in menu order. The popular ones are ranked by view
 *  count, which comes from a listing that takes no search term — `noSearch` marks those
 *  so the menu can drop them while the search box has text in it. */
export const MOD_SORTS: { value: ModSort; label: BaseTKey; noSearch?: boolean }[] = [
  { value: "newest", label: "browseSort.newest" },
  { value: "oldest", label: "browseSort.oldest" },
  { value: "popularAll", label: "browseSort.popularAll", noSearch: true },
  { value: "popularMonth", label: "browseSort.popularMonth", noSearch: true },
  { value: "popularWeek", label: "browseSort.popularWeek", noSearch: true },
];

export function searchMods(
  query: string,
  categoryId: number,
  page = 1,
  sort: ModSort = "newest",
): Promise<ModSummary[]> {
  return invoke<unknown>("search_mods", { query, categoryId, page, sort }).then(cleanSummaries);
}

const str = (v: unknown): string | null => (typeof v === "string" && v ? v : null);

/**
 * Listing rows the grid can render without checking each field: rows without a numeric id
 * and a slug are dropped (everything is keyed by them), text fields are always strings and
 * the optional ones are `null` rather than missing. A non-array answer is an empty page.
 */
export function cleanSummaries(rows: unknown): ModSummary[] {
  if (!Array.isArray(rows)) return [];
  const out: ModSummary[] = [];
  for (const r of rows) {
    if (!r || typeof r !== "object") continue;
    const m = r as Record<string, unknown>;
    const id = m.id;
    const slug = str(m.slug);
    if (typeof id !== "number" || !Number.isFinite(id) || !slug) continue;
    out.push({
      id,
      slug,
      title: str(m.title) ?? slug,
      link: str(m.link) ?? "",
      date: str(m.date) ?? "",
      image: str(m.image),
      categoryId: typeof m.categoryId === "number" ? m.categoryId : 0,
      author: str(m.author),
    });
  }
  return out;
}

/**
 * How big a download link's file is, in bytes, asked of its host. `null` when the host will
 * not say (a web page, an encrypted share, a folder) — show nothing in that case.
 */
export function probeDownloadSize(url: string, host: string): Promise<number | null> {
  return invoke<number | null>("probe_download_size", { url, host });
}

export function getModDetail(slug: string): Promise<ModDetail> {
  return invoke<ModDetail>("get_mod_detail", { slug });
}

/** Retry after a refused mod page: if the session stopped showing mxb-mods.com's check (the
 *  user closed it, or left it unanswered), show it again on the next request. */
export function resetModsVerification(): Promise<void> {
  return invoke<void>("mods_verify_reset");
}

/** What mxb-mods.com's check window is doing. `shown` means it is waiting on the user. */
export interface ModsVerify {
  state: "shown" | "cleared" | "dismissed" | "timedOut";
  site: string;
}

/** The backend can't put a line of our own text above Cloudflare's page, so it says here. */
export function onModsVerify(cb: (e: ModsVerify) => void): Promise<UnlistenFn> {
  return listen<ModsVerify>("mods-verify", (e) => cb(e.payload));
}

/** mxbikes-shop.com's check window, for the purchases view. Same states as {@link onModsVerify}. */
export function onShopVerify(cb: (e: ModsVerify) => void): Promise<UnlistenFn> {
  return listen<ModsVerify>("shop-verify", (e) => cb(e.payload));
}

/** A file the user clicked on the shop's own page, while the check window showed it. */
export interface ShopDownloadSaved {
  /** Where it landed: the user's Downloads folder. */
  path: string;
  name: string;
  success: boolean;
}

export function onShopDownloadSaved(cb: (e: ShopDownloadSaved) => void): Promise<UnlistenFn> {
  return listen<ShopDownloadSaved>("shop-download-saved", (e) => cb(e.payload));
}

/** Community scores for the given post ids, keyed by id. Ids the site didn't answer for
 *  are absent — ratings decorate a card, so a miss shows no stars rather than an error. */
export function getModRatings(ids: number[]): Promise<Record<string, ModRating>> {
  return invoke<Record<string, ModRating>>("get_mod_ratings", { ids });
}

const installedModsCache = new RecentPromiseCache<string, InstalledMod[]>(10_000);

export function getInstalledMods(subpath: string): Promise<InstalledMod[]> {
  return installedModsCache.get(subpath, () =>
    invoke<InstalledMod[]>("get_installed_mods", { subpath }),
  );
}

export function scanLibrary(subpath: string): Promise<LibraryEntry[]> {
  return invoke<LibraryEntry[]>("scan_library", { subpath });
}

export const LIVERY_CATEGORY_ID = 37;

export const SOUND_CATEGORY_ID = 46;

// The post's own categories decide, not only the Browse tab it was opened from: a livery
// opened from Home, search or Bikes > All has no livery tab id, and without it no bike was
// guessed and the paint landed loose in `mods/bikes`, where the game never lists it.
export function isLiveryContext(
  modType: ModType,
  categoryId: number | null | undefined,
  categories: string[] = [],
): boolean {
  return (
    modType.id === "bikes" &&
    (categoryId === LIVERY_CATEGORY_ID || categories.some((c) => /liveries/i.test(c)))
  );
}

export function isSoundContext(
  modType: ModType,
  categoryId: number | null | undefined,
  categories: string[] = [],
): boolean {
  return (
    modType.id === "bikes" &&
    (categoryId === SOUND_CATEGORY_ID || categories.some((c) => c.trim().toLowerCase() === "sounds"))
  );
}

export interface RiderTargets {
  helmets: string[];
  boots: string[];
  protection: string[];
  /** Riding-style animations. Both titles read `mods/rider/animations/<name>/`. */
  animations: string[];
  /** What `mods/rider/riders` holds: MX Bikes' rider profiles, GP Bikes' rider models. */
  profiles: string[];
}

export function scanRiderTargets(): Promise<RiderTargets> {
  return invoke<RiderTargets>("scan_rider_targets");
}

/** A gear model the game can't reach where it was installed.
 *  `gather` — its files sit loose in the area root instead of in a folder of their own.
 *  `unwrap` — its `.pkz` is buried in a folder, a level below where anything looks. */
export interface GearRepair {
  kind: "gather" | "unwrap";
  /** What `repairGear` is asked for: the area, or `<area>/<folder>` for a buried package. */
  id: string;
  /** The area folder under `mods/rider` — `helmets`, `boots`, … */
  area: string;
  /** The model: the folder loose files gather into, or the name a raised package will show as. */
  model: string;
  dest: string;
  /** What moves, by name. */
  items: string[];
}

export function scanGearRepairs(): Promise<GearRepair[]> {
  return invoke<GearRepair[]>("scan_gear_repairs");
}

/** Carry out one repair by its `id`; resolves with the entries moved. */
export function repairGear(id: string): Promise<number> {
  return invoke<number>("repair_gear", { id });
}

/** What a failed scan stands in for: nothing installed, which every picker handles. */
export const EMPTY_RIDER_TARGETS: RiderTargets = {
  helmets: [],
  boots: [],
  protection: [],
  animations: [],
  profiles: [],
};

/**
 * Every bike a paint can be installed for — folders and `.pkz` packages under `mods/bikes`,
 * plus the bike ids read out of the player's profiles. OEM bikes only exist inside the game's
 * locked archive, so the profile is the only place their id can be found until someone
 * installs a paint for one.
 */
export function scanBikeTargets(): Promise<string[]> {
  return invoke<string[]>("scan_bike_targets");
}

/** The bike folders a model set could be moved to. */
export function bikeFolders(): Promise<string[]> {
  return invoke<string[]>("bike_folders");
}

/** The liveries a model owns outright — what a move offers to take with it. */
export function modelSwapLiveries(bike: string, variant: string): Promise<string[]> {
  return invoke<string[]>("model_swap_liveries", { bike, variant });
}

/**
 * Move a model set to another bike, carrying the named liveries with it.
 *
 * Liveries are opt-in because a `.pnt` is cut for one bike's UV layout. Whatever isn't
 * carried stays on the old bike and simply loses its claim — nothing is deleted.
 */
export function moveModelSwap(
  bike: string,
  variant: string,
  toBike: string,
  carry: string[],
): Promise<void> {
  return invoke<void>("move_model_swap", { bike, variant, toBike, carry });
}

/** Send a model set to the Trash. Its liveries stay on the bike, unclaimed. */
export function deleteModelSwap(bike: string, variant: string): Promise<void> {
  return invoke<void>("delete_model_swap", { bike, variant });
}

export function scanModelSwaps(): Promise<BikeModels[]> {
  return invoke<BikeModels[]>("scan_model_swaps");
}

export function applyModelSwap(bike: string, target: string): Promise<SwapApplyOutcome> {
  return invoke<SwapApplyOutcome>("apply_model_swap", { bike, target });
}

/**
 * The bike as a model swap would leave it, without applying it — the swap's file set is
 * assembled in memory, so nothing moves on disk and the game can stay open. "Stock" shows
 * the packed model the loose files are hiding.
 */
export function previewModelSwap(
  bike: string,
  variant: string,
  tyres?: string,
): Promise<BikeModel> {
  return invoke<BikeModel>("preview_model_swap", {
    bike,
    variant,
    tyres: tyres || null,
  }).then(reviveMesh);
}

/**
 * The rider's body on its own, as the viewer's rider parts: one `body` part carrying the mesh,
 * its own baked textures and the rig a posed rider needs. No gear — Coach draws the rider, not
 * their kit. An empty list means that profile's files aren't installed, not that anything failed.
 *
 * Coach only.
 */
export function coachRiderBody(profile: string): Promise<RiderPart[]> {
  return invoke<RiderPart[]>("coach_rider_body", { profile }).then(reviveMesh);
}

/** The other bikes a model swap parked under `bike` lines up with — same `.geom` mounts. */
export function modelSwapLineup(bike: string): Promise<string[]> {
  return invoke<string[]>("model_swap_lineup", { bike });
}

/**
 * Every livery the bike has, wherever it currently sits — including the ones shelved
 * because the model that claims them isn't on the bike. The assignment picker needs all of
 * them, or shelving a livery would look like losing it.
 */
export function listBikeLiveries(bike: string): Promise<string[]> {
  return invoke<string[]>("list_bike_liveries", { bike });
}

/**
 * Set which liveries a model swap owns. Liveries belonging to a model that isn't active
 * are moved out of the bike's `paints/` folder, which is what filters MX Bikes' own paint
 * list too — the game reads that one folder and knows nothing about model swaps.
 */
export function setModelPaints(
  bike: string,
  model: string,
  paints: string[],
): Promise<SwapApplyOutcome> {
  return invoke<SwapApplyOutcome>("set_model_paints", { bike, model, paints });
}

export function scanSoundSwaps(): Promise<BikeSounds[]> {
  return invoke<BikeSounds[]>("scan_sound_swaps");
}

/** ReShade's install state and every preset the app can switch to. */
export function reshadeStatus(): Promise<ReshadeStatus> {
  return invoke<ReshadeStatus>("reshade_status");
}

/**
 * Point ReShade support at a folder of the player's choosing. Pass an empty string to clear
 * it, back to the game's install dir.
 *
 * Taken as given, ReShade there or not — {@link reshadeStatus} reports what's actually in the
 * folder on the very next read, which is a better answer than a rejected pick.
 */
export function setReshadePath(path: string): Promise<void> {
  return invoke<void>("set_reshade_path", { path });
}

/** Make `name` the active preset. `RESHADE_OFF` is the no-effects preset. */
export function applyReshadePreset(name: string): Promise<ReshadeApplyOutcome> {
  return invoke<ReshadeApplyOutcome>("apply_reshade_preset", { name });
}

/** Remove a preset the app installed. Presets loose in the game folder aren't ours to
 *  delete — `ReshadePreset.managed` says which is which. */
export function deleteReshadePreset(name: string): Promise<void> {
  return invoke<void>("delete_reshade_preset", { name });
}

/** The no-effects preset — matches `reshade::OFF`, which resolves it to a real file. */
export const RESHADE_OFF = "Off";

/** The Graphics preset setting's state — see `reshade_pack` in the backend. */
export function graphicsPresetStatus(): Promise<GraphicsPresetStatus> {
  return invoke<GraphicsPresetStatus>("graphics_preset_status");
}

/**
 * Switch the Graphics preset. From Off this downloads ReShade from reshade.me (checksum-
 * pinned) and installs it; Off restores whatever was there before. When the player's own
 * ReShade is in the way nothing changes and `needsConfirm` says what it is — ask, then call
 * again with `replaceExisting`.
 */
export function setGraphicsPreset(
  preset: GraphicsPreset,
  replaceExisting = false,
): Promise<GraphicsPresetOutcome> {
  return invoke<GraphicsPresetOutcome>("set_graphics_preset", { preset, replaceExisting });
}

/**
 * Open the folder photo mode saves screenshots into, or with `hires` MX Bikes' own F10 folder
 * (`hrsshots`). Either is made if no shot has been taken yet.
 */
export function openPhotoFolder(hires = false): Promise<void> {
  return invoke<void>("open_photo_folder", { hires });
}

/** Write a PNG beside every F10 TGA that has none. The TGAs stay. */
export function convertHiresShots(): Promise<HiresConverted> {
  return invoke<HiresConverted>("convert_hires_shots");
}

export function applySoundSwap(bike: string, target: string): Promise<SwapApplyOutcome> {
  return invoke<SwapApplyOutcome>("apply_sound_swap", { bike, target });
}

/** Tie a sound variant to a model swap so activating that model applies the sound. */
export function bindSound(bike: string, model: string, sound: string): Promise<void> {
  return invoke<void>("bind_sound", { bike, model, sound });
}

export function unbindSound(bike: string, model: string): Promise<void> {
  return invoke<void>("unbind_sound", { bike, model });
}

/** Find model-set folders sitting loose in a bike dir (not yet under `FrostMod Models/`). */
export function detectLooseSwaps(): Promise<LooseSwapBike[]> {
  return invoke<LooseSwapBike[]>("detect_loose_swaps");
}

/**
 * Register the loose swaps found by {@link detectLooseSwaps}. With `move`, each set is
 * moved into its bike's `FrostMod Models/`; without it, only the folder is created.
 */
export function registerLooseSwaps(move: boolean): Promise<RegisterReport> {
  return invoke<RegisterReport>("register_loose_swaps", { moveFiles: move });
}

/**
 * Bikes whose setup files were moved into a swap folder by a version that treated the
 * whole bike folder as the model set — such a bike doesn't load in-game at all.
 */
export function detectOrphanedSetup(): Promise<OrphanedSetup[]> {
  return invoke<OrphanedSetup[]>("detect_orphaned_setup");
}

/** Copy a gutted bike's setup files back to its root. Returns how many were restored. */
export function repairOrphanedSetup(bike: string): Promise<number> {
  return invoke<number>("repair_orphaned_setup", { bike });
}

/**
 * Troubleshooting: put every bike back on the model the game ships with. Reversible — each
 * swap stays in its bike's library. Refused while the game is running.
 */
export function disableAllModelSwaps(): Promise<DisableSwapsReport> {
  return invoke<DisableSwapsReport>("disable_all_model_swaps");
}

/**
 * One archive's metadata — or one track's, when `prefix` names its folder inside a shared
 * archive (`tracks/motocross/forest` inside the install's `tracks.pkz`). Cached per prefix,
 * so the fifteen stock tracks don't collide on one entry.
 */
export function getPkzMeta(path: string, prefix?: string | null): Promise<PkzMeta> {
  return invoke<PkzMeta>("get_pkz_meta", { path, prefix: prefix ?? null });
}

/**
 * Metadata for many mods in one call, but only where it's already cached — a `null`
 * marks an entry that still needs {@link getPkzMeta}. Lets a known library paint
 * without opening a single archive.
 */
export function getPkzMetaCached(paths: string[]): Promise<(PkzMeta | null)[]> {
  return invoke<(PkzMeta | null)[]>("get_pkz_meta_cached", { paths });
}

export function getPkzPreview(path: string, prefix?: string | null): Promise<string | null> {
  return invoke<string | null>("get_pkz_preview", { path, prefix: prefix ?? null });
}

/**
 * The tracks that came with the game, as library entries pointing into the install's shared
 * `tracks.pkz`. Empty when no install has been found — see `trackstock::list`.
 *
 * `name` is the folder id (`forest`), not the name the game shows: that costs an archive read
 * per track, so a card asks {@link getPkzMeta} with the entry's `prefix` for it, the same way
 * an installed mod does.
 */
export function listStockTracks(): Promise<LibraryEntry[]> {
  return invoke<LibraryEntry[]>("list_stock_tracks");
}

export function unpackPaint(path: string): Promise<PaintTexture[]> {
  return invoke<PaintTexture[]>("unpack_paint", { path });
}

/**
 * Serialises the calls below, because they overwrite each other.
 *
 * `watch_paint_files` replaces the whole watch set, so two of them racing decides what is
 * watched by whichever lands second — and a switch between paints issues exactly that pair
 * (the old effect's stop, then the new effect's start) with nothing ordering them. A viewer
 * that quietly stopped watching is the one failure this feature can't announce.
 */
let watchTurn: Promise<unknown> = Promise.resolve();

/**
 * Watch these paint files for edits, replacing whatever was being watched. `[]` stops.
 *
 * Changes arrive through {@link onPaintChanged}, carrying back the same path strings passed
 * in here — never the OS's own spelling of them.
 */
export function watchPaintFiles(paths: string[]): Promise<void> {
  // `.catch` first: one refused watch must not wedge every later call behind a rejection.
  watchTurn = watchTurn
    .catch(() => {})
    .then(() => invoke<void>("watch_paint_files", { paths }));
  return watchTurn as Promise<void>;
}

/** Fires when a watched paint is rewritten on disk — a repack, or a save from the studio. */
export function onPaintChanged(cb: (path: string) => void): Promise<UnlistenFn> {
  return listen<{ path: string }>("paint-changed", (e) => cb(e.payload.path));
}

/** Serialises {@link watchViewerSource}, for the same reason as `watchTurn`. */
let sourceTurn: Promise<unknown> = Promise.resolve();

/**
 * Watch the bike or track the viewer is drawing, replacing whatever was watched. `null`
 * stops. Changes arrive through {@link onViewerSourceChanged}.
 */
export function watchViewerSource(source: string | null): Promise<void> {
  sourceTurn = sourceTurn
    .catch(() => {})
    .then(() => invoke<void>("watch_viewer_source", { source }));
  return sourceTurn as Promise<void>;
}

export interface ViewerSourceChanged {
  /** The string passed to {@link watchViewerSource}. */
  source: string;
  /** What changed, in the OS's spelling — match on file names, never whole paths. */
  paths: string[];
}

/** Fires when something behind the watched bike or track changes on disk. */
export function onViewerSourceChanged(
  cb: (e: ViewerSourceChanged) => void,
): Promise<UnlistenFn> {
  return listen<ViewerSourceChanged>("viewer-source-changed", (e) => cb(e.payload));
}

/* ── Paint studio ──────────────────────────────────────────────────────────────────── */

/** Read image files as textures — non-power-of-two sizes come back resized, flagged. */
export function paintStudioLoad(paths: string[]): Promise<StudioImage[]> {
  return invoke<StudioImage[]>("paint_studio_load", { paths });
}

/**
 * One image at its own resolution, for the Designer to composite with.
 *
 * Not {@link paintStudioLoad}: that answers with a thumbnail token, and a sheet composited
 * from thumbnails would be saved as one. Read the pixels with {@link textureBytes}.
 */
export function paintStudioPixels(path: string): Promise<PaintTexture> {
  return invoke<PaintTexture>("paint_studio_pixels", { path });
}

/**
 * Stage a composited sheet as a file, returning the path to pack.
 *
 * The PNG goes up as the raw request body — a 4096² sheet is megabytes, and an argument
 * would be JSON-encoded as a list of numbers. Tauri sends an `ArrayBuffer` passed in the
 * argument position as `InvokeBody::Raw`, so the sheet's name has to travel as a header.
 */
export function paintStudioStage(name: string, png: ArrayBuffer): Promise<string> {
  return invoke<string>("paint_studio_stage", png, {
    headers: { "x-sheet-name": name },
  });
}

/**
 * Write a photo of the 3D preview to a path the user picked in a save dialog.
 *
 * Same shape as {@link paintStudioStage} and for the same reason: a 4K frame is megabytes, so
 * the PNG is the request body and the destination rides in a header — percent-encoded, since
 * a header is ASCII and a pictures folder is usually under somebody's name.
 */
export function photoSave(dest: string, png: ArrayBuffer): Promise<string> {
  return invoke<string>("photo_save", png, {
    headers: { "x-dest": encodeURIComponent(dest) },
  });
}

/**
 * The raw bytes of a `.psd`, for the Designer to take apart itself.
 *
 * The parsing lives in the webview because that is where the pixels have to end up — a PSD
 * layer becomes a canvas — so the backend's whole part is handing the file over. Rejects
 * anything that isn't a `.psd`/`.psb`.
 */
export function psdRead(path: string): Promise<ArrayBuffer> {
  return invoke<ArrayBuffer>("psd_read", { path });
}

/**
 * Write a sheet's `.psd` to a path the user picked. Body and header, as {@link photoSave}.
 * A painting proxy's templates and `.glb` are written the same way.
 */
export function psdSave(dest: string, psd: ArrayBuffer): Promise<string> {
  return invoke<string>("psd_save", psd, {
    headers: { "x-dest": encodeURIComponent(dest) },
  });
}

/** What a painting proxy export wrote, and how far it cut the mesh down. */
export type PaintProxyResult = {
  obj: string;
  triangles: number;
  sourceTriangles: number;
  /** One per texture the proxy uses: the `.png` its `.mtl` expects, for the caller to draw. */
  templates: { texture: string; file: string }[];
  /** The proxy itself, one submesh per texture — what the `.glb` is built from. */
  proxy: EdfNode[];
};

/** Meshes packed flat for the backend — the layout `paintproxy::decode_nodes` reads. */
function packNodes(nodes: EdfNode[]): ArrayBuffer {
  const enc = new TextEncoder();
  const chunks: Uint8Array[] = [];
  const u32 = (n: number) => chunks.push(new Uint8Array(new Uint32Array([n]).buffer));
  const str = (s: string | null | undefined) => {
    if (s == null) return u32(0xffffffff);
    const b = enc.encode(s);
    u32(b.length);
    chunks.push(b);
  };
  const raw = (a: Float32Array | Uint32Array) =>
    chunks.push(new Uint8Array(a.buffer, a.byteOffset, a.byteLength));
  u32(nodes.length);
  for (const n of nodes) {
    str(n.name);
    str(n.texture);
    u32(n.positions.length / 3);
    raw(n.positions);
    raw(n.uvs);
    u32(n.indices.length);
    raw(n.indices);
    u32(n.submeshes.length);
    for (const sm of n.submeshes) {
      str(sm.name);
      str(sm.texture);
      u32(sm.triStart);
      u32(sm.triCount);
    }
  }
  const out = new Uint8Array(chunks.reduce((s, c) => s + c.length, 0));
  let at = 0;
  for (const c of chunks) {
    out.set(c, at);
    at += c.length;
  }
  return out.buffer;
}

/**
 * Write a painting proxy of `nodes` — a cut-down `.obj` with the real UV layout, and its
 * `.mtl` — into `outDir` as `<name>_proxy.obj`. The templates the `.mtl` names are the
 * caller's to write, from the list that comes back.
 */
export function exportPaintProxy(
  nodes: EdfNode[],
  outDir: string,
  name: string,
): Promise<PaintProxyResult> {
  return invoke<PaintProxyResult>("export_paint_proxy", packNodes(nodes), {
    headers: { "x-dir": encodeURIComponent(outDir), "x-name": encodeURIComponent(name) },
  }).then(reviveMesh);
}

/** A model read straight from a file: its meshes and the textures it carries. */
export type LooseModel = { nodes: EdfNode[]; textures: PaintTexture[]; /** Texture names the meshes use that no file supplied. */ missing: string[]; /** Picture files found for a name but not readable. */ unreadable: string[] };

/** Read any model file — a loose `.edf`, or every mesh in a `.pkz` or a folder. */
export function loadModelFile(path: string, near?: string): Promise<LooseModel> {
  return invoke<LooseModel>("load_model_file", { path, near: near ?? null }).then(reviveMesh);
}

/** The file a save would write, resolved but not written — so we can ask before replacing. */
export function paintStudioTarget(
  fileName: string,
  dest: PaintDest,
): Promise<{ path: string; exists: boolean }> {
  return invoke<{ path: string; exists: boolean }>("paint_studio_target", { fileName, dest });
}

export function paintStudioSave(req: {
  name: string;
  fileName: string;
  textures: BuildTexture[];
  dest: PaintDest;
  overwrite: boolean;
}): Promise<SavedPaint> {
  return invoke<SavedPaint>("paint_studio_save", req);
}

/** Write an existing paint's sheets out as `.tga` files to edit. */
export function paintStudioExtract(path: string, dest?: string): Promise<PaintTemplate> {
  return invoke<PaintTemplate>("paint_studio_extract", { path, dest: dest ?? null });
}

/**
 * A paint the Designer has opened or saved.
 *
 * Kept by Frost's Studio alone, in its own file beside the config rather than inside it —
 * both apps write `config.json`, and a studio-only list is not worth the chance of one
 * process landing on the other's write.
 */
export interface RecentPaint {
  path: string;
  name: string;
  /** Already translated: the label the destination picker showed when it was made. */
  kind: string;
  model: string;
  /** Unix seconds. */
  savedAt: number;
}

/**
 * Watch exported `.psd` files and announce each save as a `psd-changed` event.
 *
 * One set at a time: calling this again replaces what is being watched, which is what you
 * want when a second export supersedes the first.
 */
export function psdWatch(paths: string[]): Promise<void> {
  return invoke<void>("psd_watch", { paths });
}

/** Stop watching. */
export function psdUnwatch(): Promise<void> {
  return invoke<void>("psd_unwatch");
}

/** What the Designer offers to reopen. Entries whose file is gone are dropped on read. */
export function designerRecents(): Promise<RecentPaint[]> {
  return invoke<RecentPaint[]>("designer_recents");
}

/** Record a paint as opened or saved. Saving over one moves it up rather than adding a second. */
export function designerRecentNote(entry: RecentPaint): Promise<void> {
  return invoke<void>("designer_recent_note", { entry });
}

/** Drop one from the list without touching the file it points at. */
export function designerRecentForget(path: string): Promise<void> {
  return invoke<void>("designer_recent_forget", { path });
}

/** The texture names the paints already installed at `rel` supply — what to call yours. */
export function paintStudioHints(rel: string): Promise<string[]> {
  return invoke<string[]>("paint_studio_hints", { rel });
}

/**
 * Raw RGBA for a {@link PaintTexture.token}, straight off the binary IPC channel.
 *
 * The backend answers with `application/octet-stream`, so this resolves to an
 * `ArrayBuffer` rather than JSON — no base64 on the wire and no megabyte strings on the
 * heap. A token whose pixels have been evicted comes back as a single grey pixel, which the
 * caller spots by checking the length against the texture's declared size.
 */
export function textureBytes(token: string): Promise<ArrayBuffer> {
  return invoke<ArrayBuffer>("texture_bytes", { token });
}

/**
 * A bike's geometry, its paints, and the wheels it wears.
 *
 * `tyres` substitutes the pack the bike's own `gfx.cfg` names — a bike names exactly one, so
 * that substitution is the only way to see it on another. Nothing on disk is renamed, and a
 * name that isn't installed falls back to the bike's own rather than losing the wheels.
 * Omit it (or pass `""`) for whatever the bike itself asks for.
 */
/**
 * Turn a mesh's base64 bulk arrays back into typed arrays, in place.
 *
 * The backend sends `positions`/`uvs`/`normals`/`indices` as base64 of their raw bytes
 * rather than as JSON numbers — see `EdfNode` in `edf.rs` for why. Everything downstream
 * reads them by index and by `.length`, which a typed array answers exactly as an array did,
 * so this is the only place that knows the difference.
 *
 * Walks the payload rather than naming a path into it, because five commands return meshes
 * under four different shapes, and a sixth would otherwise arrive silently broken.
 */
export function reviveMesh<T>(value: T): T {
  const seen = new Set<object>();
  const walk = (v: unknown): void => {
    if (v === null || typeof v !== "object") return;
    if (seen.has(v as object)) return;
    seen.add(v as object);
    if (Array.isArray(v)) {
      v.forEach(walk);
      return;
    }
    const o = v as Record<string, unknown>;
    if (typeof o.positions === "string") {
      o.positions = f32(o.positions);
      o.uvs = f32(o.uvs as string);
      o.normals = f32(o.normals as string);
      o.indices = u32(o.indices as string);
      // `submeshes` and the rest still need walking — a node can hold further meshes.
    }
    Object.values(o).forEach(walk);
  };
  walk(value);
  return value;
}

/** Base64 → bytes. `atob` is the fastest thing the webview offers for this. */
function bytesOf(b64: string): Uint8Array {
  const bin = atob(b64);
  const out = new Uint8Array(bin.length);
  for (let i = 0; i < bin.length; i += 1) out[i] = bin.charCodeAt(i);
  return out;
}

/** The buffer from `bytesOf` is freshly allocated, so it starts aligned and a view is free.
 *  A length that isn't a whole number of values means a truncated payload — hand back an
 *  empty array, which every consumer already handles, rather than throwing. */
function f32(b64: string): Float32Array {
  const b = bytesOf(b64);
  if (b.byteLength % 4) return new Float32Array(0);
  return new Float32Array(b.buffer, 0, b.byteLength / 4);
}

function u32(b64: string): Uint32Array {
  const b = bytesOf(b64);
  if (b.byteLength % 4) return new Uint32Array(0);
  return new Uint32Array(b.buffer, 0, b.byteLength / 4);
}

export function loadBikeModel(source: string, tyres?: string): Promise<BikeModel> {
  return invoke<BikeModel>("load_bike_model", { source, tyres: tyres || null }).then(
    reviveMesh,
  );
}

export function loadRiderModel(loadout: Loadout): Promise<RiderModel> {
  return invoke<RiderModel>("load_rider_model", { loadout }).then(reviveMesh);
}

export function loadRiderBodyModel(profile: string): Promise<EdfNode[]> {
  return invoke<EdfNode[]>("load_rider_body_model", { profile }).then(reviveMesh);
}

export function loadGearModel(
  path: string,
  part: RiderPart["part"],
  paint?: string,
  goggles?: string,
  /** Show the mesh's own texture instead of a `.pnt` — the stock look, per side. */
  stock = false,
  stockGoggles = false,
): Promise<RiderPart> {
  return invoke<RiderPart>("load_gear_model", {
    path,
    part,
    paint,
    goggles,
    stock,
    stockGoggles,
  }).then(reviveMesh);
}

export function listGearPaints(path: string): Promise<GearPaints> {
  return invoke<GearPaints>("list_gear_paints", { path });
}

export function listInstalledGearPaints(
  part: RiderPart["part"],
  model: string,
): Promise<GearPaints> {
  return invoke<GearPaints>("list_installed_gear_paints", { part, model });
}

export function loadStockGearModel(
  part: RiderPart["part"],
  paintPath?: string,
): Promise<RiderPart> {
  return invoke<RiderPart>("load_stock_gear_model", { part, paintPath }).then(reviveMesh);
}

/** Move an installed mod file into a different folder (relative to the type dir). */
export function moveMod(
  fromPath: string,
  toFolder: string,
  subpath: string,
): Promise<void> {
  return invoke<void>("move_mod", { fromPath, toFolder, subpath });
}

/** Move an installed mod file to the OS Recycle Bin / Trash. */
export function uninstallMod(fromPath: string, subpath: string): Promise<void> {
  return invoke<void>("uninstall_mod", { fromPath, subpath });
}

/** Reveal an installed mod file in the OS file manager. */
export function revealInExplorer(path: string): Promise<void> {
  return invoke<void>("reveal_in_explorer", { path });
}

/** One of the two folders the Library sits on top of: the mods tree, or the install dir. */
export type GameFolder = "mods" | "game";

/**
 * Open one of the active title's folders in the OS file manager.
 *
 * Takes the choice rather than a path: `modsPath` can be either the user folder or the
 * mods tree itself, and only the backend resolves that correctly.
 *
 * `subpath` narrows the mods case to one folder under the tree — pass a mod type's
 * `installSubpath`. The backend checks it against the title's own mods folders, and falls
 * back to the tree itself when the game hasn't created that one yet.
 */
export function openGameFolder(which: GameFolder, subpath?: string): Promise<void> {
  return invoke<void>("open_game_folder", { which, subpath });
}

/** Open Windows Security on Ransomware protection (Controlled folder access). */
export function openRansomwareProtection(): Promise<void> {
  return invoke<void>("open_ransomware_protection");
}

export interface LogFile {
  name: string;
  path: string;
  bytes: number;
  /** Last modified, Unix ms — null when the OS wouldn't say. */
  modified: number | null;
}

/** One place logs come from. `dir` is always set: when nothing was found it's the folder
 *  we looked in, which is still what someone needs to be told. */
export interface LogGroup {
  dir: string;
  /** Whether the folder itself is there — a different problem from it being empty. */
  exists: boolean;
  /** Newest first. */
  files: LogFile[];
}

/** Every log set: MXB App's own, FrostMod's managed folder, the game's `log.txt`, and the locked-content DLL's log. */
export interface LogsInfo {
  app: LogGroup;
  frostmod: LogGroup;
  game: LogGroup;
  /** The game's `plugins` folder: logs FrostMod and the locked-content DLL write beside the plugin. */
  plugins: LogGroup;
  secure: LogGroup;
}

export type LogsKind = "app" | "frostmod" | "game";

export function logsInfo(): Promise<LogsInfo> {
  return invoke<LogsInfo>("logs_info");
}

/**
 * Write a line into MXB App's own log file from here.
 *
 * The webview's console goes nowhere a player can send us — only what Rust logs reaches
 * the file behind Settings → Logs. Anything the frontend alone can see has to come back
 * through this to survive a bug report.
 */
export function logClient(level: "info" | "warn" | "error", message: string): Promise<void> {
  return invoke<void>("log_client", { level, message });
}

/** Open the folder a log set lives in, newest file selected where the OS can. */
export function openLogsFolder(which: LogsKind): Promise<void> {
  return invoke<void>("open_logs_folder", { which });
}

export interface LogsExport {
  path: string;
  files: number;
  bytes: number;
}

/** Zip every log set to `dest` — a path the user picked in a save dialog. */
export function exportLogs(dest: string): Promise<LogsExport> {
  return invoke<LogsExport>("export_logs", { dest });
}

/** A shared log bundle: what went up, and the link that came back. */
export interface LogsShare {
  /** Direct download link — what gets pasted into a bug report. */
  url: string;
  /** Every slice's link, in order, when the zip was too big to go up in one piece.
   *  Empty for the single-part upload a log bundle almost always is. */
  parts: string[];
  files: number;
  /** Bytes of log collected, before compression. */
  bytes: number;
  /** Bytes uploaded — the zip, a fraction of `bytes` for plain text. */
  size: number;
}

/** Zip every log set, upload it, and hand back the direct link. Same archive as
 *  {@link exportLogs}, and the same upload the Library's file share goes out on. */
export function shareLogs(): Promise<LogsShare> {
  return invoke<LogsShare>("share_logs");
}

/** How many crash dumps are sitting here that the player hasn't been asked about.
 *
 *  The short JSON report goes on its own — it is addresses and nothing else. The dump is
 *  megabytes of the game's memory and never leaves the machine without a press, so it is a
 *  question, asked once per crash. */
export function crashDumpsWaiting(): Promise<number> {
  return invoke<number>("crash_dumps_waiting");
}

/** Record that the player has been asked about the dumps waiting now. Called whether they
 *  sent them or dismissed: asking twice about the same crash is nagging. */
export function crashDumpsOffered(): Promise<void> {
  return invoke<void>("crash_dumps_offered");
}

/** Small pending crash reports which have not left the PC. */
export function pendingCrashReports(): Promise<number> {
  return invoke<number>("pending_crash_reports");
}

/** Send pending crash reports once because the player explicitly asked. */
export function sendCrashReportsNow(): Promise<number> {
  return invoke<number>("send_crash_reports_now");
}

/** Subscribe to log-share pack/upload phase updates. Same payload as the file share's,
 *  on its own event so Settings never hears the Library's upload. */
export function onLogsShareProgress(
  cb: (p: BundleProgress) => void,
): Promise<UnlistenFn> {
  return listen<BundleProgress>("logs-share-progress", (event) => cb(event.payload));
}

/** Share anonymous usage counts. Off stops the app buffering them, not merely sending. */
export function setAnalyticsEnabled(enabled: boolean): Promise<void> {
  return invoke<void>("set_analytics_enabled", { enabled });
}

/** Hide-to-tray + keep-running toggle. */
export function setRunInBackground(enabled: boolean): Promise<void> {
  return invoke<void>("set_run_in_background", { enabled });
}

/** Save the install folder. Rejects a folder without the game's exe (the Documents\PiBoSo
 *  side included) with a message naming the folder wanted; resolves to the folder saved,
 *  which may be the game's folder inside a picked Steam library. */
export function setGamePath(path: string): Promise<string> {
  return invoke<string>("set_game_path", { path });
}

/** Check a picked install folder without saving it (setup). Same rules as `setGamePath`. */
export function checkInstallFolder(path: string, game?: GameId): Promise<string> {
  return invoke<string>("check_install_folder", { path, game });
}

/** The backend corrected the saved install or user folder (a stale path, a moved folder). */
export function onGameFoldersChanged(cb: () => void): Promise<UnlistenFn> {
  return listen("game-folders-changed", () => cb());
}

/**
 * macOS only: what the app found to run the game with.
 *
 * MX Bikes is a Windows binary, so on a Mac it runs inside a CrossOver, Whisky or Wine
 * bottle. `runner` is the binary we'd launch through — empty means none was found and
 * Play can't work until one is installed or picked.
 */
export interface WineHostInfo {
  runner: string;
  /** Which wrapper the runner belongs to ("CrossOver", "Whisky", "Wine"). */
  via: string;
  /** Wine prefixes we can see, so a bottle we're missing shows up as missing. */
  bottles: string[];
}

export function wineHostInfo(): Promise<WineHostInfo> {
  return invoke<WineHostInfo>("wine_host_info");
}

/** Pick the Wine binary that starts the game. Pass an empty string to auto-detect again. */
export function setWineRunner(path: string): Promise<WineHostInfo> {
  return invoke<WineHostInfo>("set_wine_runner", { path });
}

/** Auto-detect the Steam MX Bikes install (holds `rider.pkz`); null if not found. */
/** Scan Steam for a game's install folder. Omit `game` for the active one; setup passes
 *  it explicitly, since on a first run the pick isn't saved yet. */
export function detectGamePath(game?: GameId): Promise<string | null> {
  return invoke<string | null>("detect_game_path", { game });
}

/**
 * Override the PiBoSo `profiles` folder. Pass an empty string to clear it (back to
 * the resolved default — see {@link presetsListProfiles}).
 */
export function setProfilesPath(path: string): Promise<void> {
  return invoke<void>("set_profiles_path", { path });
}

/** Count profiles (dirs with a `profile.ini`) under a folder — validate a pick. */
export function countProfilesIn(path: string): Promise<number> {
  return invoke<number>("count_profiles_in", { path });
}

/** Where the app actually reads mods from — see {@link getModsRoot}. */
export type ModsRootInfo = {
  path: string;
  exists: boolean;
  /** The folder picked *is* the mods tree, rather than the game folder above it. */
  relocated: boolean;
};

/**
 * The folder content is really read from. `modsPath` can be the game's user folder (the
 * root is its `mods` child) or a relocated tree that is the root itself, so this is the
 * only thing that answers "where is the app looking" — the first question when the
 * library comes up empty.
 */
export function getModsRoot(): Promise<ModsRootInfo> {
  return invoke<ModsRootInfo>("get_mods_root");
}

/** MX Bikes' generated track-texture cache. It is safe to remove while the game is closed. */
export type GameCacheInfo = {
  path: string;
  exists: boolean;
  bytes: number;
  files: number;
};

export function gameCacheInfo(): Promise<GameCacheInfo> {
  return invoke<GameCacheInfo>("game_cache_info");
}

/** Remove only the configured game's generated cache. Refuses while MX Bikes is running. */
export function clearGameCache(): Promise<GameCacheInfo> {
  return invoke<GameCacheInfo>("clear_game_cache");
}

/** Launch-at-login toggle (also flips the OS autostart entry). */
export function setLaunchAtStartup(enabled: boolean): Promise<void> {
  return invoke<void>("set_launch_at_startup", { enabled });
}

/**
 * Kick off download → extract → place. Progress arrives via `onInstallProgress`.
 *
 * Resolves to `null` when the mod is installed — the ordinary case. A download that turns
 * out to hold *several* mods (the OEM bike pack is 54 bikes and a tyre set in one archive)
 * resolves to a plan instead, with nothing yet written: put it up for review and finish it
 * through `commitDrop`, or free the staged bytes with `cancelDrop`.
 */
export function addToLibrary(
  slug: string,
  url: string,
  host: string,
  subpath: string,
  destFolder: string,
  password?: string,
): Promise<DropPlan | null> {
  return invoke<DropPlan | null>("add_to_library", {
    slug,
    url,
    host,
    subpath,
    destFolder,
    password: password ?? null,
  });
}

/** Stop the install in flight for `slug`. `false` when nothing is running under it — only the
 *  transfer is interruptible, so this does nothing once extraction has begun. */
export function cancelInstall(slug: string): Promise<boolean> {
  return invoke<boolean>("cancel_install", { slug });
}

/** Import a file the user downloaded manually (extract + place into `subpath`). */
export function importFile(
  path: string,
  subpath: string,
  destFolder: string,
): Promise<void> {
  return invoke<void>("import_file", { path, subpath, destFolder });
}

/** Stage + classify dropped paths. Reads only — nothing installs until `commitDrop`. */
export function planDrop(paths: string[]): Promise<DropPlan> {
  return invoke<DropPlan>("plan_drop", { paths });
}

/** Re-cost one row after the user picked a different destination. */
export function repreviewDrop(
  planId: string,
  itemId: string,
  subpath: string,
  destFolder: string,
): Promise<DropPreview> {
  return invoke<DropPreview>("repreview_drop", {
    planId,
    itemId,
    subpath,
    destFolder,
  });
}

/** Install the reviewed rows. Rows the user removed are simply not sent. */
export function commitDrop(
  planId: string,
  items: DropCommitItem[],
): Promise<DropOutcome> {
  return invoke<DropOutcome>("commit_drop", { planId, items });
}

/** Discard a plan and delete whatever was staged for it. */
export function cancelDrop(planId: string): Promise<void> {
  return invoke<void>("cancel_drop", { planId });
}

export interface DestOption {
  value: string;
  /** A real folder name — shown verbatim, never translated. */
  label: string;
  /**
   * Set when the label is UI prose rather than a folder name ("Bikes (root)",
   * "{{name}} — paints"). The folder name, when one is involved, rides in
   * `labelVars.name` so the translation can put it where its language wants it.
   */
  labelKey?: BaseTKey;
  labelVars?: Record<string, string>;
}

const stripExt = (s: string) => s.replace(/\.(pkz|zip|rar|7z)$/i, "");
const tokens = (s: string) =>
  new Set(
    s
      .toLowerCase()
      .split(/[^a-z0-9]+/)
      .filter((t) => t.length >= 2),
  );

/**
 * Below this many significant words a category is a grouping, not a machine — "KTM", "OEM",
 * "Beta 18". Matching on those would nominate every bike of the brand.
 */
const MIN_CATEGORY_TOKENS = 3;

/**
 * How much of a category's vocabulary the bike has to account for.
 *
 * The two spellings never line up exactly: the site writes `2023 KTM 450 SX-F OEM`, the game
 * calls the same bike `MX1OEM_2023_KTM_450_SX-F`, and the class prefix swallows the "OEM".
 * Four words of five is the real shape of a hit. Measured against the live catalog, 0.75 is
 * also where the near-misses stop: a 250 scores 0.6 against a 450's category, and noise like
 * "AMA SX 2024" scores 0.67 against any bike of that year.
 */
const MIN_CATEGORY_COVERAGE = 0.75;

/** Compare rank tuples element by element; higher is better. */
function cmpRank(a: number[], b: number[]): number {
  for (let i = 0; i < a.length; i++) if (a[i] !== b[i]) return a[i] - b[i];
  return 0;
}

/**
 * The bikes a post's categories point at, best first.
 *
 * mxb-mods files a livery under one category per bike it fits — "2023 KTM 250 SX-F OEM",
 * "2023 KTM 350 SX-F OEM" — which says outright what the title ("Suzuki made by
 * KindConcepts") only gestures at. Against the live catalog this puts the right bike first
 * for every one of the 107 OEM models.
 */
export function bikesFromCategories(bikes: string[], categories: string[]): string[] {
  const ranked = new Map<string, number[]>();
  for (const cat of categories) {
    const ct = tokens(cat);
    if (ct.size < MIN_CATEGORY_TOKENS) continue;
    // "OEM" is the site's word for stock; the bike spells it into its class prefix instead.
    const core = normalizeModName(cat.replace(/oem/gi, ""));
    for (const bike of bikes) {
      const bt = tokens(bike);
      let shared = 0;
      for (const t of ct) if (bt.has(t)) shared++;
      if (shared / ct.size < MIN_CATEGORY_COVERAGE) continue;

      // Tie-break between siblings that share every word the tokenizer keeps: `250 SX` and
      // `250 SX-F` differ only by an "F" too short to be a token, but the run-together form
      // still tells them apart — `…250sxf` contains `…250sx`, not the other way round.
      const norm = normalizeModName(bike);
      const rank = [shared, norm.includes(core) ? 1 : 0, -norm.length];
      const prev = ranked.get(bike);
      if (!prev || cmpRank(rank, prev) > 0) ranked.set(bike, rank);
    }
  }
  return [...ranked.entries()]
    .sort(([an, a], [bn, b]) => cmpRank(b, a) || an.localeCompare(bn))
    .map(([name]) => name);
}

/**
 * Every bike the picker can offer, merging what the backend found (folders, packages and
 * profile bike ids) with the packages this scan saw. Case-insensitive, so a bike reached both
 * ways is listed once.
 */
function bikeNames(installed: InstalledMod[], targets: string[]): string[] {
  const out: string[] = [];
  const seen = new Set<string>();
  const roots = installed.filter((i) => i.folder === "").map((i) => stripExt(i.name));
  for (const name of [...roots, ...targets]) {
    const key = name.toLowerCase();
    if (name && !seen.has(key)) {
      seen.add(key);
      out.push(name);
    }
  }
  return out.sort((a, b) => a.toLowerCase().localeCompare(b.toLowerCase()));
}

export function buildDestinations(
  modType: ModType,
  title: string,
  installed: InstalledMod[],
  livery = false,
  sound = false,
  categories: string[] = [],
  bikeTargets: string[] = [],
): { options: DestOption[]; guess: string; suggestions: string[]; derived: boolean } {
  const seen = new Set<string>([""]);
  const options: DestOption[] = [
    {
      value: "",
      label: "",
      labelKey: modType.id === "bikes" ? "dest.bikesRoot" : "dest.tracksRoot",
    },
  ];
  const add = (value: string, opt: Omit<DestOption, "value">) => {
    if (!seen.has(value)) {
      options.push({ value, ...opt });
      seen.add(value);
    }
  };

  let guess = "";
  const suggestions: string[] = [];
  // A whole bike is never installed *into* another bike. Liveries, sounds and swaps are, so
  // every bike on the machine is normally offered as a destination — which left the OEM pack
  // able to file 54 machines under `MX1OEM_2023_KTM_450_SX-F/paints`. The post says which it
  // is: mxb-mods files a new bike under "New Bikes" and a paint under "Liveries", whatever
  // tab it was opened from. Nothing else changes, so a purchase with no categories to read
  // keeps every option it had.
  const newBike = categories.some((c) => /\bnew bikes?\b/i.test(c));
  const bikes = modType.id === "bikes" ? bikeNames(installed, bikeTargets) : [];
  const ownedByABike = (folder: string) => {
    const root = folder.split("/")[0].toLowerCase();
    return bikes.some((b) => b.toLowerCase() === root);
  };

  if (modType.id === "bikes" && !newBike) {
    for (const b of bikes) {
      add(b, { label: "", labelKey: "dest.bikeFolder", labelVars: { name: b } });
      add(`${b}/paints`, { label: "", labelKey: "dest.bikePaints", labelVars: { name: b } });
    }

    if (livery || sound) {
      // A sound replaces the bike itself, so it goes to the bike's root; a paint only ever
      // loads out of `paints/`.
      const dest = (bike: string) => (sound ? bike : `${bike}/paints`);

      // The categories name the bike; the title is only ever a hint, so it ranks below them
      // and stays as the fallback for a post nobody categorised.
      const named = bikesFromCategories(bikes, categories);
      const tt = tokens(title);
      const scored = bikes
        .map((bike) => {
          let score = 0;
          for (const t of tokens(bike)) if (tt.has(t)) score++;
          return { bike, score };
        })
        .filter((s) => s.score >= 1)
        .sort((a, b) => b.score - a.score);

      const ranked = [...named, ...scored.slice(0, 5).map((s) => s.bike)];
      suggestions.push(...new Set(ranked.map(dest)));
      guess = named[0]
        ? dest(named[0])
        : scored[0] && scored[0].score >= 2
          ? dest(scored[0].bike)
          : "";
    }
  }

  for (const f of [...new Set(installed.map((i) => i.folder))].sort((a, b) => a.localeCompare(b))) {
    // The folders content is already sitting in, minus the ones belonging to a bike when the
    // mod is a bike: `KTM 450/paints` is a real folder, and it is not where a bike goes.
    if (f && !(newBike && ownedByABike(f))) add(f, { label: f });
  }

  // A track post names its discipline (mxb-mods files KMX-Mesquite MX under Motocross), and a
  // library sorted by discipline has a folder of that name. That is the post deciding, so it
  // outranks the folder used last time: without it a one-click install of an MX track went
  // wherever the previous track went, which was `supercross`.
  let derived = false;
  if (modType.id === "tracks") {
    const named = trackFolderFromCategories(options, categories);
    if (named) {
      guess = named;
      derived = true;
      suggestions.push(named);
    }
  }

  // Tracks live in folders — a series, a season, a pack — and the root is where they're
  // hardest to find again. Once the library has any folder at all, that's a likelier home
  // for the next track than the root the picker used to fall back to.
  if (modType.id === "tracks" && !guess) {
    guess = options.find((o) => o.value)?.value ?? "";
  }

  return { options, guess, suggestions, derived };
}

/** The existing track folder one of the post's categories names, whole path first, then by its
 *  last segment (`2024/motocross`). Empty when none does. */
function trackFolderFromCategories(options: DestOption[], categories: string[]): string {
  const want = new Set(categories.map((c) => c.trim().toLowerCase()).filter(Boolean));
  const folders = options.map((o) => o.value).filter(Boolean);
  const leaf = (f: string) => f.split("/").pop()!.toLowerCase();
  return (
    folders.find((f) => want.has(f.toLowerCase())) ?? folders.find((f) => want.has(leaf(f))) ?? ""
  );
}

export const STOCK_RIDER_PROFILES = ["default_mx", "default_sm"];

/**
 * The folder both titles keep their rider models in, under `mods/rider`.
 *
 * MX Bikes calls what lives here a rider *profile* and hangs the kit, gloves and goggles off
 * it. GP Bikes calls the same thing a rider *model*, bakes the boots and gloves into it, and
 * keeps the suits at `riders/<model>/paints` — verified against the loader, which opens
 * `rider\riders\<model>\paints\<paint>.pnt` and nothing else for a suit.
 */
const RIDERS_DIR = "riders";

/** Where a rider category's content belongs, once we know which title's catalog it is. */
export type RiderTarget =
  /** A livery for one model in a gear area — `<area>/<model>/paints`. */
  | { kind: "gearPaint"; area: string }
  /** Something worn by the rider model itself — `riders/<model>/<sub>`. */
  | { kind: "profile"; sub: string }
  /** A model of its own, which by definition isn't installed yet — the area's root. */
  | { kind: "newModel"; folder: string };

const gearPaint = (area: string): RiderTarget => ({ kind: "gearPaint", area });
const profileSub = (sub: string): RiderTarget => ({ kind: "profile", sub });
const newModel = (folder: string): RiderTarget => ({ kind: "newModel", folder });

/**
 * What each catalog's rider categories install, per title.
 *
 * The two sites run the same WordPress build but numbered their taxonomies independently, so
 * an id means nothing without the title it came from — GP's **52** is Helmets › Replicas
 * while MX's **52** is a rider kit. Keying by game is what keeps those apart.
 *
 * GP's Suit Paints tree (55) is deep: every child names the *rider model* the suit fits
 * ("Modern 1", "MGP 21"), and each of those has Replicas and Personal Suits under it. They
 * all install the same way, so the whole subtree maps to the suit slot and the model itself
 * is worked out by `rankRiderProfiles`.
 */
const RIDER_CATEGORIES_BY_GAME: Record<GameId, Record<number, RiderTarget>> = {
  mxb: {
    35: profileSub("paints"), // Rider Kit
    129: profileSub("paints"),
    52: profileSub("paints"),
    32: profileSub("gloves"), // Gloves
    313: newModel("helmets"), // Helmets (models)
    127: gearPaint("helmets"), // Helmet Paints
    343: newModel("boots"),
    126: gearPaint("boots"), // Boot Paints
    36: newModel("protections"),
    135: gearPaint("protection"), // Protection Paints
  },
  gpb: {
    54: newModel(RIDERS_DIR), // Rider Models
    70: newModel("helmets"), // Helmet Models
    51: gearPaint("helmets"), // Helmets, and its Replicas / Personal Paints
    52: gearPaint("helmets"),
    53: gearPaint("helmets"),
    // Suit Paints, and every branch of it.
    ...Object.fromEntries(
      [55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67].map((id) => [
        id,
        profileSub("paints"),
      ]),
    ),
  },
};

export interface RiderDestinations {
  options: DestOption[];
  /** The preselected folder. */
  guess: string;
  /** The post itself decided the guess (its categories or title named the model), rather
   *  than a default standing in. Only then does the guess outrank a remembered folder. */
  derived: boolean;
  /** Ranked "probably this one" values, shown above the full list. */
  suggestions: string[];
}

/** Where the mod being viewed belongs, or `null` when its category doesn't say. */
export function riderTarget(
  game: GameInfo,
  modType: ModType,
  categoryId: number | null | undefined,
): RiderTarget | null {
  if (modType.id !== "rider" || categoryId == null) return null;
  return RIDER_CATEGORIES_BY_GAME[game.id]?.[categoryId] ?? null;
}

/** `RiderTargets` keys its lists by slot, which is what every other consumer wants; only
 *  the pickers need them addressed by the folder they live in. */
function modelsInArea(targets: RiderTargets, folder: string): string[] {
  switch (folder) {
    case "helmets":
      return targets.helmets;
    case "boots":
      return targets.boots;
    case "protections":
      return targets.protection;
    case "animations":
      return targets.animations ?? [];
    default:
      return [];
  }
}

/** The gear paint slot an area's paints fill — `RiderTarget.area`, which for protection is
 *  the slot's name rather than its folder's. */
function areaSlot(folder: string): string {
  return folder === "protections" ? "protection" : folder;
}

const AREA_LABELS: Record<string, { newModel: BaseTKey; paints?: BaseTKey; goggles?: BaseTKey }> = {
  helmets: {
    newModel: "dest.helmetsNewModel",
    paints: "dest.helmetPaintsFor",
    goggles: "dest.gogglesFor",
  },
  boots: { newModel: "dest.bootsNewModel", paints: "dest.bootPaintsFor" },
  protections: { newModel: "dest.protectionNewModel", paints: "dest.protectionPaintsFor" },
  animations: { newModel: "dest.animationsNewStyle" },
};

/** Digit runs, which the tokenizer drops as too short: `"MGP 21"` → `["21"]`. */
const digitRuns = (s: string): string[] => s.match(/\d+/g) ?? [];

/**
 * Installed rider models ranked against a post, best first.
 *
 * The catalog files a GP suit under the model family it fits, so the post's own categories
 * name the target: "Modern 1" is Manu's `Modern Type 1`. Those families differ from one
 * another *only* by a number, which `tokens` drops as too short — hence the digit pass,
 * which only ever breaks a tie between models that already share a word.
 */
function rankRiderProfiles(
  profiles: string[],
  title: string,
  categories: string[],
): string[] {
  const wanted = tokens([...categories, title].join(" "));
  const wantedDigits = new Set(categories.flatMap(digitRuns));
  return profiles
    .map((name) => {
      let score = 0;
      for (const t of tokens(name)) if (wanted.has(t)) score++;
      if (score > 0 && digitRuns(name).some((d) => wantedDigits.has(d))) score += 2;
      return { name, score };
    })
    .filter((s) => s.score > 0)
    .sort((a, b) => b.score - a.score || a.name.localeCompare(b.name))
    .map((s) => s.name);
}

/**
 * Every folder under `mods/rider` this title installs into, with a default.
 *
 * Driven by the title's own layout (`GameInfo.riderAreas`) rather than a fixed list, because
 * the two games barely overlap here: offering GP Bikes a `boots` folder would file a mod
 * somewhere its loader never looks, which reads as "installed" in the app and as missing in
 * the game.
 */
export function buildRiderDestinations(
  game: GameInfo,
  targets: RiderTargets,
  title: string,
  categories: string[] = [],
  target: RiderTarget | null = null,
): RiderDestinations {
  const seen = new Set<string>();
  const options: DestOption[] = [];
  const add = (value: string, labelKey: BaseTKey | null, labelVars?: Record<string, string>) => {
    if (!seen.has(value)) {
      // A folder a future title adds has no phrasing of its own; its name is the honest label.
      options.push(
        labelKey
          ? { value, label: "", labelKey, labelVars }
          : { value, label: labelVars?.name ?? value },
      );
      seen.add(value);
    }
  };

  const tt = tokens(title);
  const score = (name: string) => {
    let s = 0;
    for (const t of tokens(name)) if (tt.has(t)) s++;
    return s;
  };

  // Somewhere to put a brand new model, which by definition isn't installed yet.
  add(RIDERS_DIR, "dest.riderModelsNew");
  for (const area of game.riderAreas) {
    add(area.folder, AREA_LABELS[area.folder]?.newModel ?? null, { name: area.folder });
  }

  const scoredPaints: { value: string; score: number; area: string }[] = [];
  for (const area of game.riderAreas) {
    const labels = AREA_LABELS[area.folder];
    for (const model of modelsInArea(targets, area.folder)) {
      if (area.paints) {
        const value = `${area.folder}/${model}/paints`;
        add(value, labels?.paints ?? null, { name: model });
        scoredPaints.push({ value, score: score(model), area: areaSlot(area.folder) });
      }
      if (area.goggles) {
        add(`${area.folder}/${model}/goggles`, labels?.goggles ?? null, { name: model });
      }
    }
  }

  // The models the game ships exist whether or not anything is installed, so a paint for one
  // always has somewhere to go. GP Bikes ships none that mods target — see `stock_profiles`.
  const profiles = [
    ...new Set([...targets.profiles, ...game.riderStockProfiles]),
  ].sort((a, b) => a.toLowerCase().localeCompare(b.toLowerCase()));
  const rankedProfiles = rankRiderProfiles(profiles, title, categories);
  // Both games keep these in the same folder; each has its own word for what's in it. MX
  // Bikes' kit is worn *with* the boots and gloves, GP Bikes' suit has them built in.
  const profilePaints: BaseTKey = game.id === "gpb" ? "dest.suitPaintsFor" : "dest.outfitFor";
  for (const prof of profiles) {
    add(`${RIDERS_DIR}/${prof}/paints`, profilePaints, { name: prof });
    for (const extra of game.riderProfileExtras) {
      add(
        `${RIDERS_DIR}/${prof}/${extra}`,
        extra === "gloves" ? "dest.glovesFor" : "dest.gogglesFor",
        { name: prof },
      );
    }
  }

  const areaPaints =
    target?.kind === "gearPaint"
      ? scoredPaints.filter((s) => s.area === target.area)
      : scoredPaints;
  const topPaints = areaPaints.filter((s) => s.score >= 1).sort((a, b) => b.score - a.score);

  // The rider model a suit belongs on: the one the game ships if it ships one, else the
  // installed model the post points at, else the best guess left — its first model.
  const sub = target?.kind === "profile" ? target.sub : "paints";
  const profileFor = (p: string) => `${RIDERS_DIR}/${p}/${sub}`;
  const bestProfile =
    game.riderStockProfiles[0] ?? rankedProfiles[0] ?? profiles[0] ?? null;

  const suggestions = [
    ...topPaints.slice(0, 4).map((s) => s.value),
    ...[...rankedProfiles, ...profiles].map(profileFor),
  ];

  let guess: string;
  // Whether the post itself settled this, rather than a default standing in. A derived
  // destination outranks the folder used last time — the same rule bike liveries follow,
  // and for the same reason: this content is per model, so last time's folder was another
  // model's.
  let derived = false;
  switch (target?.kind) {
    case "profile":
      // Never the `mods/rider` root: a suit dropped there is invisible to the game.
      guess = bestProfile ? profileFor(bestProfile) : RIDERS_DIR;
      derived = !game.riderStockProfiles.length && !!rankedProfiles[0];
      break;
    case "newModel":
      // Structural, not a preference: a model belongs at its area's root, never inside
      // another model's `paints`.
      guess = target.folder;
      derived = true;
      break;
    case "gearPaint":
      guess = topPaints[0]?.value ?? (areaPaints.length === 1 ? areaPaints[0].value : "");
      break;
    default:
      guess = topPaints[0] && topPaints[0].score >= 2 ? topPaints[0].value : "";
  }

  return { options, guess, derived, suggestions: [...new Set(suggestions)] };
}

/**
 * Hosts we can't download from unattended, so the UI routes them to the
 * download-it-yourself-then-pick-the-file flow instead of failing mid-install.
 *
 * Proton Drive shares are end-to-end encrypted: the decryption key is in the URL
 * fragment, which never reaches the server, and the file arrives as OpenPGP-encrypted
 * blocks. There is no direct link to resolve. Listing it here also sorts it *below* any
 * other mirror on the same mod, so a MediaFire alternative is preferred automatically.
 */
const BLOCKED_HOST_PATTERNS: string[] = [
  "drive.proton.me",
  "proton.me",
  // Project OEM publishes release notes here and sends players back to the mxb-mods
  // listing for the actual MediaFire / MEGA / Drive files. It is a web page, not a file
  // host; leave it available as the manual/info choice but never try to unpack its HTML.
  "oem.mxb-mods.com",
  // A store product page, not a file: mxb-mods posts link the track's mxbikes-shop.com
  // listing next to the real MEGA / Drive download, and the shop answers an unattended
  // request with a Cloudflare challenge (403). Ranked first, it took every one-click install
  // of LUMBERYARD down with "403 Forbidden" while the MEGA link beside it worked. Purchases
  // download through signed `index.php?eddfile=` links, which this doesn't match.
  "mxbikes-shop.com/downloads/",
];

export function isBlockedDownload(opt: { url: string; host: string }): boolean {
  const s = `${opt.url} ${opt.host}`.toLowerCase();
  return BLOCKED_HOST_PATTERNS.some((p) => s.includes(p));
}

/**
 * Every download a mod offers, best first.
 *
 * Dedicated-server builds are sorted last rather than dropped. Hiding them read as "this
 * mod has one file" while the flag was a guess — a mislabelled block took the only download
 * off the page, and a server build the parser missed was silently preselected instead.
 * Ranked below even a browser-only mirror, since that at least installs something playable.
 */
export function sortMirrors(
  detail: ModDetail,
  prefs: DownloadPrefs = readDownloadPrefs(),
): DownloadOption[] {
  return [...(detail.downloads ?? [])].sort((a, b) => {
    // Server builds last, unless someone has said they want them — a dedicated-server rig
    // installs nothing else, and picking it by hand on every mod is the thing being fixed.
    if (a.isServer !== b.isServer) {
      const rank = (m: DownloadOption) =>
        prefs.preferServer ? Number(!m.isServer) : Number(m.isServer);
      return rank(a) - rank(b);
    }
    const ab = isBlockedDownload(a) ? 1 : 0;
    const bb = isBlockedDownload(b) ? 1 : 0;
    if (ab !== bb) return ab - bb;
    // Then the preferred host, above even the author's own "Default" — a Drive link that
    // answers "too many downloads" is marked default just as often as one that works.
    if (prefs.preferredHost) {
      const ah = isHost(a, prefs.preferredHost) ? 0 : 1;
      const bh = isHost(b, prefs.preferredHost) ? 0 : 1;
      if (ah !== bh) return ah - bh;
    }
    return Number(b.isDefault) - Number(a.isDefault);
  });
}

/** The downloads that install something playable — everything but the server builds. */
export function playableMirrors(mirrors: DownloadOption[]): DownloadOption[] {
  return mirrors.filter((m) => !m.isServer);
}

/**
 * Which of `mirrors` (in {@link sortMirrors} order) a picker should start on: the best
 * playable file, never a server build while anything else is on offer.
 */
export function defaultMirrorIndex(
  mirrors: DownloadOption[],
  prefs: DownloadPrefs = readDownloadPrefs(),
): number {
  if (prefs.preferServer) {
    const server = mirrors.findIndex((m) => m.isServer);
    if (server >= 0) return server;
  }
  const i = mirrors.findIndex((m) => !m.isServer);
  return i >= 0 ? i : 0;
}

/** A mod whose every download is a dedicated-server build — nothing here is playable. */
export function isServerOnly(mirrors: DownloadOption[]): boolean {
  return mirrors.length > 0 && mirrors.every((m) => m.isServer);
}

/**
 * The displacement-shaped numbers a piece of text carries — two or three digits, so a year
 * can never pass for a machine ("2026 CLUBMX Redbud" names no bike). Whole runs only: `250`
 * is in `CR250`, and is not in `2023` or `1250`.
 */
const displacements = (s: string): Set<string> =>
  new Set(digitRuns(s).filter((n) => n.length >= 2 && n.length <= 3));

/** `MX1OEM_2023_KTM_250_SX-F/paints` → `MX1OEM_2023_KTM_250_SX-F`. */
export function bikeOfDest(dest: string): string {
  return dest.replace(/[/\\]paints$/i, "");
}

/** The bikes a destination list offers, taken from the `<bike>/paints` entry each one gets. */
export function bikeNamesFromDest(destOptions: DestOption[]): string[] {
  const out = new Set<string>();
  for (const o of destOptions) {
    const m = /^(.+)[/\\]paints$/i.exec(o.value);
    if (m) out.add(m[1]);
  }
  return [...out];
}

export interface BikeVariants {
  /** The bikes each download names, in `mirrors` order. Empty where it names none. */
  bikes: Set<string>[];
  /**
   * Whether these are per-bike *files* rather than mirrors of one — i.e. whether the file
   * to grab depends on which bike it's being installed for.
   */
  perBike: boolean;
}

/**
 * Which bike each download on a page is for, where the page has one file per bike.
 *
 * Authors label those blocks with the displacement and nothing else — `pitfactory 250f pub`
 * beside `pitfactory 125t pub`, or plain `250` beside `450` — while the site flags *both* as
 * the default file. Nothing about that says "different file" to a picker built for mirrors,
 * so the first block wins and the 250's paint lands in the 125's folder.
 *
 * A number in a label only counts when a bike actually installed carries that same run of
 * digits, which is what keeps a rider number ("Gieck 18") or a pack's name ("288essentials")
 * from reading as a machine. The page then only counts as per-bike when *every* playable
 * download names one and at least two of them disagree: pages that mix one paint with a
 * couple of model-swap links, or offer the same paint per rider, are mirrors as far as this
 * is concerned and keep the behaviour they had. Measured over 240 livery posts this picks out
 * the 7 real cases among the 64 with more than one download, and nothing else.
 */
export function bikeVariants(mirrors: DownloadOption[], bikes: string[]): BikeVariants {
  const bikeNums = bikes.map((b) => new Set(digitRuns(b)));
  const sets = mirrors.map((m) => {
    const want = displacements(m.label);
    const out = new Set<string>();
    if (want.size === 0) return out;
    bikes.forEach((b, i) => {
      for (const n of want)
        if (bikeNums[i].has(n)) {
          out.add(b);
          break;
        }
    });
    return out;
  });

  // Server builds are named after the bike too, but nobody rides one — they say nothing
  // about whether the *playable* files differ.
  const idx = mirrors.map((_, i) => i).filter((i) => !mirrors[i].isServer);
  const disjoint = (a: Set<string>, b: Set<string>) => ![...a].some((v) => b.has(v));
  const perBike =
    idx.length >= 2 &&
    idx.every((i) => sets[i].size > 0) &&
    idx.some((i, n) => idx.slice(n + 1).some((j) => disjoint(sets[i], sets[j])));

  return { bikes: sets, perBike };
}

/**
 * The download meant for `bike`, or `null` when no block names it.
 *
 * The narrowest match wins: a file labelled for one bike beats one labelled for several.
 */
export function variantForBike(
  mirrors: DownloadOption[],
  variants: BikeVariants,
  bike: string,
): DownloadOption | null {
  let best: DownloadOption | null = null;
  let bestSize = Infinity;
  for (let i = 0; i < mirrors.length; i++) {
    const set = variants.bikes[i];
    if (mirrors[i].isServer || !set?.has(bike) || set.size >= bestSize) continue;
    best = mirrors[i];
    bestSize = set.size;
  }
  return best;
}

/**
 * The destination a per-bike download is asking for, out of the ones the post itself names,
 * or `null` where that's ambiguous.
 *
 * A label reading `250` fits every 250 in the library, so only the post's own bikes can say
 * which one was meant — and only when exactly one of them is on offer.
 */
export function destForVariant(
  variants: BikeVariants,
  index: number,
  suggestions: string[],
): string | null {
  const set = variants.bikes[index];
  if (!set) return null;
  const hits = suggestions.filter((v) => set.has(bikeOfDest(v)));
  return hits.length === 1 ? hits[0] : null;
}

export function pickDownloadForBike(
  mirrors: DownloadOption[],
  bikeName: string,
): DownloadOption | null {
  if (mirrors.length === 0) return null;
  // A sound pack's server build is named after the same bike as the file to play with, so
  // it matches just as well — pick among the playable ones while there are any.
  const playable = playableMirrors(mirrors);
  const pool = playable.length ? playable : mirrors;
  const fallback = () => pool.find((m) => m.isDefault) ?? pool[0];
  const want = tokens(bikeName);
  if (want.size === 0) return fallback();

  // Deliberately word-matching only, no displacement pass: sound packs are labelled by
  // brand ("Just KTM 250SX-F") and a bare 250 would hand a Honda the KTM's sound. A livery's
  // per-bike files are read by {@link bikeVariants} instead, which has the bikes to check against.
  let best: { m: DownloadOption; score: number } | null = null;
  for (const m of pool) {
    const fname = m.url.split(/[/\\]/).pop() ?? "";
    const hay = tokens(`${m.label} ${m.host} ${fname}`);
    let score = 0;
    for (const t of want) if (hay.has(t)) score++;
    if (!best || score > best.score) best = { m, score };
  }
  return best && best.score > 0 ? best.m : fallback();
}

/**
 * Where the last-used folder for a kind of mod is remembered.
 *
 * Keyed by title as well as kind: the two games' rider folders barely overlap, so an MX
 * Bikes choice preselecting on GP Bikes would put a suit in `boots`.
 */
export function destStorageKey(game: GameInfo, modType: ModType): string {
  return game.id === "mxb"
    ? // The key MX Bikes has always used — renaming it would forget every existing choice.
      `frost-dest-${modType.id}`
    : `frost-dest-${game.id}-${modType.id}`;
}

/** `helmets/AGV/paints` → `helmets/*\/paints`. Two destinations of the same shape are
 *  interchangeable choices; different shapes are different *kinds* of place, and a folder
 *  remembered from one is no answer for the other. */
function destShape(value: string): string {
  const segs = value.split("/").filter(Boolean);
  return segs.length > 1 ? `${segs[0]}/*/${segs[segs.length - 1]}` : (segs[0] ?? "");
}

export function resolveInitialFolder(
  game: GameInfo,
  modType: ModType,
  destOptions: DestOption[],
  guess: string,
  livery = false,
  sound = false,
  // `derived` is also how a track's categories naming its folder reaches here, with no target.
  rider: { target: RiderTarget | null; derived: boolean } | null = null,
): string {
  const remembered = localStorage.getItem(destStorageKey(game, modType)) ?? "";
  // An auto-routed type remembers a route, not a folder: anything else is "by content".
  if (routesByContent(modType)) return installTarget(modType, remembered).subpath;
  const rememberedIsPaints = /\/paints$/i.test(remembered);
  // An empty remembered value can't be told apart from never having chosen — both read as
  // `""`. For tracks that's the root, the one destination worth talking someone out of, so
  // let the guess (the first existing folder) have it.
  if (modType.id === "tracks" && !remembered && guess) return guess;
  // The post's categories named a track folder (`derived` from `buildDestinations`).
  if (modType.id === "tracks" && rider?.derived && guess) return guess;
  if (modType.id === "bikes" && rememberedIsPaints && !livery) return guess;
  // Liveries and sounds are *per bike*, so the folder used last time is the previous bike's,
  // not this mod's. Whenever we could work out which bike this one is for — its categories
  // name it — that beats the memory. With no match at all, fall through and keep it.
  if (modType.id === "bikes" && (livery || sound) && guess) return guess;
  if (rider?.target) {
    // The post named the model this is for; that outranks the last folder used.
    if (rider.derived) return guess;
    // Otherwise the memory stands, but only where it's the same kind of place: a helmet
    // paint's folder is no home for a helmet model, nor a boot paint for a suit.
    if (destShape(remembered) !== destShape(guess)) return guess;
  }
  if (destOptions.some((o) => o.value === remembered)) return remembered;
  return guess;
}

export interface QuickInstallParams {
  slug: string;
  title: string;
  subpath: string;
  destFolder: string;
  url: string;
  host: string;
}

export type QuickInstallResult =
  | { ok: true; params: QuickInstallParams }
  | {
      ok: false;
      /** `serverOnly` — every file the page offers is a dedicated-server build. */
      reason: "blocked" | "none" | "serverOnly";
      title: string;
      host?: string;
    };

/**
 * The folder a one-click install from the Browse grid uses — the same answer the install
 * dialog would have preselected, worked out without opening it.
 *
 * Rider mods route through `buildRiderDestinations` exactly as the dialog does. They used to
 * fall through the generic (track/bike) logic instead, which knows nothing of gear models and
 * so filed every quick-installed helmet, kit and suit in the `mods/rider` root.
 */
export async function resolveQuickInstall(
  slug: string,
  modType: ModType,
  game: GameInfo,
  categoryId: number | null | undefined,
): Promise<QuickInstallResult> {
  const prefs = readDownloadPrefs();
  const detail = await getModDetail(slug);
  const mirrors = sortMirrors(detail, prefs);
  const primary = mirrors[defaultMirrorIndex(mirrors, prefs)];
  if (!primary) return { ok: false, reason: "none", title: detail.title };
  // One click can't ask which build was meant, and a dedicated-server file installed by
  // mistake looks installed while the game shows nothing. Send them to the mod's page,
  // where every download is spelled out — unless they have said server builds are what
  // they want, which is exactly the answer this refusal could not guess.
  if (primary.isServer && !prefs.preferServer)
    return { ok: false, reason: "serverOnly", title: detail.title };

  const { destFolder, installed, bikeTargets } = await quickDestination(
    game,
    modType,
    categoryId,
    detail.title,
    detail.categories,
  );

  // A page with a file per bike has no single "the download": one click otherwise installs
  // the 250's paint into the folder it just picked for the 125. The file follows the folder.
  const variants =
    modType.id === "bikes"
      ? bikeVariants(mirrors, bikeNames(installed, bikeTargets))
      : { bikes: [], perBike: false };
  const match = variants.perBike
    ? variantForBike(mirrors, variants, bikeOfDest(destFolder))
    : null;
  // Our copy of the same file, when the mirror holds one: a blocked host stops mattering then.
  const file = await preferMirror(game.id, slug, match ?? primary);
  if (isBlockedDownload(file))
    return { ok: false, reason: "blocked", title: detail.title, host: file.host };

  return {
    ok: true,
    params: {
      slug,
      title: detail.title,
      ...installTarget(modType, destFolder),
      url: file.url,
      host: file.host,
    },
  };
}

/**
 * The folder a one-click install puts a mod in, from what is on disk now: what the install
 * dialog would preselect. Shared by the Browse grid's quick install and the catalog's install
 * link. The installed list and bike folders come back too, for a per-bike file pick.
 */
export async function quickDestination(
  game: GameInfo,
  modType: ModType,
  categoryId: number | null | undefined,
  title: string,
  categories: string[],
): Promise<{ destFolder: string; installed: InstalledMod[]; bikeTargets: string[] }> {
  if (modType.id === "rider") {
    const target = riderTarget(game, modType, categoryId);
    const targets = await scanRiderTargets().catch(() => EMPTY_RIDER_TARGETS);
    const { options, guess, derived } = buildRiderDestinations(game, targets, title, categories, target);
    return {
      destFolder: resolveInitialFolder(game, modType, options, guess, false, false, { target, derived }),
      installed: [],
      bikeTargets: [],
    };
  }
  let installed: InstalledMod[] = [];
  let bikeTargets: string[] = [];
  try {
    installed = (await Promise.all(scanSubpaths(modType).map((s) => getInstalledMods(s)))).flat();
  } catch {
    installed = [];
  }
  if (modType.id === "bikes") {
    bikeTargets = await scanBikeTargets().catch(() => []);
  }
  const livery = isLiveryContext(modType, categoryId, categories);
  const sound = isSoundContext(modType, categoryId, categories);
  const { options, guess, derived } = buildDestinations(
    modType,
    title,
    installed,
    livery,
    sound,
    categories,
    bikeTargets,
  );
  return {
    destFolder: resolveInitialFolder(game, modType, options, guess, livery, sound, {
      target: null,
      derived,
    }),
    installed,
    bikeTargets,
  };
}

export function onInstallProgress(
  cb: (progress: InstallProgress) => void,
): Promise<UnlistenFn> {
  return listen<InstallProgress>("install-progress", (event) =>
    cb(event.payload),
  );
}

export interface ShopItem extends ModSummary {
  /**
   * The product's own name, without the file label. `title` is the display string (and folds
   * the file label in for a multi-file product); this is the string that groups a product's
   * files onto one card and matches it against the public catalog.
   */
  product: string;
  /** Which file of the product this is (`PRO`, `AMS`, …). Empty for a single-file product. */
  fileLabel: string;
  downloadUrl: string;
}

export function shopLogin(): Promise<void> {
  return invoke<void>("shop_login");
}

/** Whether a shop session is currently held. */
export function shopStatus(): Promise<boolean> {
  return invoke<boolean>("shop_status");
}

/** Sign out of the shop and forget the stored session. */
export function shopLogout(): Promise<void> {
  return invoke<void>("shop_logout");
}

/** The signed-in user's purchased downloads ("All My Downloads"). */
/**
 * The purchases page is read out of a hidden WebView parked on it — an HTTP client can't get
 * past the store's Cloudflare challenge. That window keeps whatever it last loaded, so
 * `reload` is what makes Refresh actually re-fetch rather than re-read the same DOM.
 */
export function shopMyDownloads(reload = false): Promise<ShopItem[]> {
  return invoke<ShopItem[]>("shop_my_downloads", { reload });
}

/**
 * Download a purchased file and install it where the caller chose.
 *
 * The shop's `addToLibrary`: same destination arguments, same progress events, same placement —
 * only the bytes differ, arriving through a WebView because the store's file URLs sit behind
 * Cloudflare's managed challenge.
 */
export function shopInstall(
  item: ShopItem,
  subpath: string,
  destFolder: string,
): Promise<void> {
  return invoke<void>("shop_install", { item, subpath, destFolder });
}

/**
 * Which purchased products have a recorded install, and the folders they claim.
 *
 * Recorded at install time so the "Installed" badge is a fact. It used to be inferred by
 * comparing the product name to library folder names, which routinely disagree — `2022 ARL MX
 * Round 1` ships as `2022.ARL.MX.RD01.pkz` and lands in a folder named after the file. The
 * fuzzy comparison stays as the fallback for anything installed before this existed.
 */
export function shopInstalledMap(): Promise<Record<string, string[]>> {
  return invoke<Record<string, string[]>>("shop_installed_map");
}

/**
 * The download history — everything the app installed, newest first, failures included.
 *
 * Kept in Rust rather than derived from the library scan because a scan can only see what is
 * on disk: it has no idea when a mod arrived, and a download that failed left nothing to find.
 */
export function downloadHistory(): Promise<DownloadRecord[]> {
  return invoke<DownloadRecord[]>("download_history");
}

/** Note a finished download. Resolves to `null` if there was nothing worth recording. */
export function recordDownload(entry: NewDownload): Promise<DownloadRecord | null> {
  return invoke<DownloadRecord | null>("record_download", { entry });
}

export function forgetDownload(id: string): Promise<void> {
  return invoke<void>("forget_download", { id });
}

export function clearDownloadHistory(): Promise<void> {
  return invoke<void>("clear_download_history");
}

/**
 * Mods under `subpath` the tree no longer holds — deleted, or parked by Manage.
 *
 * Only the missing ones: what is installed came back from {@link scanLibrary} already, and a
 * thumbnail inflated for a mod the Library can see for itself is bytes over IPC for nothing.
 *
 * Distinct from {@link downloadHistory}, which knows only what the app itself fetched. This
 * covers everything that was ever in the folder, however it got there — a track built in the
 * editor and copied in by hand included.
 */
export function libraryLedger(subpath: string): Promise<LedgerRow[]> {
  return invoke<LedgerRow[]>("library_ledger", { subpath });
}

/**
 * Snapshot title, author, location and thumbnail for installed mods whose ledger row hasn't
 * got one yet.
 *
 * Call after {@link primeMetaCache}: most of the work is then already done and reduces to a
 * file read per mod. It is the only chance to capture any of it — once the files are deleted
 * there is no way to learn what they were.
 */
export function ledgerCapture(): Promise<void> {
  return invoke<void>("ledger_capture");
}

/**
 * Put a mod the app deleted back where it came from.
 *
 * Only possible when the row carries a `trashedAt`, or on a platform whose Trash can be
 * asked to undo its own recycle. Refuses rather than overwrites if something is already
 * installed at that path.
 */
export function restoreLedgerEntry(key: string): Promise<void> {
  return invoke<void>("restore_ledger_entry", { key });
}

/** Drop one row, and its thumbnail, from the ledger. */
export function forgetLedgerEntry(key: string): Promise<void> {
  return invoke<void>("forget_ledger_entry", { key });
}

/** Forget everything no longer installed. Rows still on disk stay. */
export function clearLedger(): Promise<void> {
  return invoke<void>("clear_ledger");
}

/** Fires after a WebView sign-in completes; payload is whether it succeeded. */
export function onShopAuth(cb: (ok: boolean) => void): Promise<UnlistenFn> {
  return listen<boolean>("shop-auth", (event) => cb(event.payload));
}

export function reloadFrostmod(): Promise<ReloadOutcome> {
  return invoke<ReloadOutcome>("frostmod_reload");
}

/** Is FrostMod currently running on this PC? */
export function isFrostmodRunning(): Promise<boolean> {
  return invoke<boolean>("frostmod_running");
}

/** Did FrostMod actually get into the running game, and if not, why not?
 *
 *  Distinct from {@link isFrostmodRunning}, which only reports that the launcher is up. */
export function frostmodAttachment(): Promise<Attachment> {
  return invoke<Attachment>("frostmod_attachment");
}

/** Start MX Bikes. Resolves to `already_running` when the game is already up. */
export function launchGame(): Promise<LaunchOutcome> {
  return invoke<LaunchOutcome>("launch_game");
}

/** A launch that closed within 30 s, and the mods enabled since the last one that didn't. */
export interface LaunchDied {
  livedSecs: number;
  code: number;
  mods: { rel: string; name: string }[];
}

export function onLaunchDied(cb: (payload: LaunchDied) => void): Promise<UnlistenFn> {
  return listen<LaunchDied>("launch-died", (event) => cb(event.payload));
}

/** Set those mods aside (as Manage does) and start MX Bikes again. */
export function startWithout(rels: string[]): Promise<LaunchOutcome> {
  return invoke<LaunchOutcome>("start_without", { rels });
}

/** Why the last launch handed to Steam never started the game (taken once), or null. */
export function launchStallReason(): Promise<string | null> {
  return invoke<string | null>("launch_stall_reason");
}

/**
 * Start MX Bikes connected straight to `address` (`host` or `host:port`; the port
 * defaults to 54210).
 *
 * Resolves to `already_running` when the game is already up — the connect flag is only
 * read at startup, so a running copy can't be steered into a server.
 */
export function joinServer(address: string, hint?: JoinHint): Promise<LaunchOutcome> {
  return invoke<LaunchOutcome>("join_server", { address, hint: hint ?? null });
}

/** What the server list knows about a row being joined. A passworded server is launched
 *  through the game's own password dialog, since `-directconnect` never asks for one. */
export interface JoinHint {
  passworded: boolean;
  name: string;
  lanAddress: string;
}

/** The {@link JoinHint} for a listed server. */
export function joinHint(s: { passworded: boolean; name: string; lanAddress: string }): JoinHint {
  return { passworded: s.passworded, name: s.name, lanAddress: s.lanAddress };
}

/** Join from the app's live server list, selecting a compatible installed bike first when
 *  the server restricts its bike categories/models. */
export function joinListedServer(
  address: string,
  categories: string[],
  bikes: string[],
  hint?: JoinHint,
): Promise<LaunchOutcome> {
  return invoke<LaunchOutcome>("join_listed_server", {
    address,
    categories,
    bikes,
    hint: hint ?? null,
  });
}

/**
 * Close the running game, then join `address` with the copy that replaces it.
 *
 * What to offer after `already_running`. The connect flag is read at startup and nowhere
 * else, so the only join is a new process — and the old one has to go first. Rejects with
 * the reason when the game wouldn't close.
 */
export function closeAndJoin(address: string): Promise<LaunchOutcome> {
  return invoke<LaunchOutcome>("close_and_join", { address });
}

/** Close the running game, select a bike accepted by a listed server, and launch into it. */
export function closeAndJoinListedServer(
  address: string,
  categories: string[],
  bikes: string[],
  hint?: JoinHint,
): Promise<LaunchOutcome> {
  return invoke<LaunchOutcome>("close_and_join_listed_server", {
    address,
    categories,
    bikes,
    hint: hint ?? null,
  });
}

/** Is MX Bikes currently running? Probes for real on all three platforms — under Wine and
 *  Proton the game is an ordinary process whose argv still names the exe. */
export function isGameRunning(): Promise<boolean> {
  return invoke<boolean>("game_running");
}

/**
 * Bring the running game's window to the front.
 *
 * The app starts MX Bikes itself, so a running game sits behind the app window and a player
 * who never alt-tabbed has no reason to believe it is open. Resolves `false` when the window
 * could not be activated — they are still one alt-tab away.
 */
export function focusGame(): Promise<boolean> {
  return invoke<boolean>("focus_game");
}

/** Install/version/running snapshot (hits GitHub for the latest tag). */
export function frostmodStatus(): Promise<FrostmodStatus> {
  return invoke<FrostmodStatus>("frostmod_status");
}

/** Download (or update to) the latest FrostMod release. All-or-nothing: it either
 *  puts both binaries in place or leaves the previous install untouched. */
export function frostmodInstall(): Promise<FrostmodInstallReport> {
  return invoke<FrostmodInstallReport>("frostmod_install");
}

/** Install a Visual C++ runtime `frostmodStatus` reported missing.
 *
 *  Raises a Windows UAC prompt — Microsoft's redistributables need admin rights. A
 *  declined prompt resolves to `"cancelled"` rather than throwing, so the caller can
 *  offer the manual download instead of reporting a failure. */
export function frostmodInstallRuntime(
  runtime: VcRuntime,
): Promise<RuntimeInstallOutcome> {
  return invoke<RuntimeInstallOutcome>("frostmod_install_runtime", { runtime });
}

/** Install everything this PC is short of, and clear a stray `msvcr90.dll` beside the exe.
 *
 *  The repair the warning bar can't reach: it runs whatever detection said, because a
 *  machine can report every runtime present and still fail to start the game. Raises UAC
 *  once per installer, and never rejects — what it couldn't do comes back in
 *  `stillMissing` for the caller to offer links for. */
export function frostmodRepairRuntimes(): Promise<RuntimeRepairReport> {
  return invoke<RuntimeRepairReport>("frostmod_repair_runtimes");
}

/** Move a loose `msvcr90.dll` beside the game exe out of the loader's way.
 *
 *  Renames it to `msvcr90.dll.disabled` rather than deleting: the loader matches the exact
 *  filename, so the rename is what defuses it, and a file somebody else put there survives
 *  the decision. Resolves to where it went; rejects with a message worth showing — a file
 *  the running game holds open is the common one. */
export function frostmodClearStrayMsvcr90(): Promise<string> {
  return invoke<string>("frostmod_clear_stray_msvcr90");
}

/** Where to send someone whose UAC prompt we can't raise (or who declined it).
 *
 *  Microsoft's own direct downloads, the same ones the backend fetches — a download page
 *  would make them pick an architecture, and picking the wrong one fixes nothing. Both
 *  2015–2022 builds are here because that is what Microsoft's "Latest Supported Visual C++
 *  Downloads" page hands out, and a 32-bit plugin or the dedicated-server build needs the
 *  x86 one no matter how many x64 packages are already installed. */
export const RUNTIME_DOWNLOAD_URL: Record<VcRuntime, string> = {
  vc90: "https://download.microsoft.com/download/5/D/8/5D8C65CB-C849-4025-8E95-C3966CAFD8AE/vcredist_x64.exe",
  vc140: "https://aka.ms/vs/17/release/vc_redist.x64.exe",
  vc140_x86: "https://aka.ms/vs/17/release/vc_redist.x86.exe",
};

/** Microsoft's index page for the pair above, for a player who'd rather see the source. */
export const RUNTIME_DOWNLOADS_PAGE =
  "https://learn.microsoft.com/cpp/windows/latest-supported-vc-redist";

/** Translation key naming each runtime the way Microsoft's installer does.
 *
 *  The architecture is part of the name on purpose: someone told to install "Visual C++"
 *  who already has the x64 package needs to see that it's the other one being asked for. */
export const RUNTIME_NAME_KEY: Record<VcRuntime, BaseTKey> = {
  vc90: "runtime.componentVc90",
  vc140: "runtime.componentVc140",
  vc140_x86: "runtime.componentVc140X86",
};

/** Launch the managed FrostMod process if it isn't already running. */
export function frostmodStart(): Promise<boolean> {
  return invoke<boolean>("frostmod_start");
}

/** Stop FrostMod, whoever started it — a hand-launched `frostmod.exe` included.
 *  Resolves to whether it's actually gone; `false` means it outlived the kill. */
export function frostmodStop(): Promise<boolean> {
  return invoke<boolean>("frostmod_stop");
}

/** Toggle auto-running FrostMod when the app opens. */
export function setAutoRunFrostmod(enabled: boolean): Promise<void> {
  return invoke<void>("set_auto_run_frostmod", { enabled });
}

/** Toggle closing an open game to launch into a queued server's slot. */
export function setQueueRestartGame(enabled: boolean): Promise<void> {
  return invoke<void>("set_queue_restart_game", { enabled });
}

/** Toggle Race mode: set aside what the server can't use on an app-launched join. */
export function setRaceMode(enabled: boolean): Promise<void> {
  return invoke<void>("set_race_mode", { enabled });
}

/** What Race mode is holding aside right now. `active` is false when nothing is. */
export interface RaceModeStatus {
  active: boolean;
  count: number;
  serverName: string;
}

export function raceModeStatus(): Promise<RaceModeStatus> {
  return invoke<RaceModeStatus>("race_mode_status");
}

/** Fires whenever Race mode sets mods aside or puts them back. */
export function onRaceMode(cb: (status: RaceModeStatus) => void): Promise<UnlistenFn> {
  return listen<RaceModeStatus>("race-mode", (e) => cb(e.payload));
}

/** Extra command-line flags handed to `frostmod.exe`, exactly as typed. */
export function setFrostmodArgs(args: string): Promise<void> {
  return invoke<void>("set_frostmod_args", { args });
}

/** Compressed-textures opt-in: whether the installed FrostMod supports it, and if it is on. */
export interface TexCompress {
  supported: boolean;
  enabled: boolean;
  gameRunning: boolean;
}

export function texcompressState(): Promise<TexCompress> {
  return invoke<TexCompress>("texcompress_state");
}

/** Write or remove `texcompress=1` in FrostMod's cfg. Takes effect on the next game start. */
export function setTexcompress(enabled: boolean): Promise<void> {
  return invoke<void>("set_texcompress", { enabled });
}

/** NaN crash trap opt-in: whether the installed FrostMod supports it, and if it is on. */
export interface NanTrap {
  supported: boolean;
  enabled: boolean;
  gameRunning: boolean;
}

export function nantrapState(): Promise<NanTrap> {
  return invoke<NanTrap>("nantrap_state");
}

/** Write or remove `nantrap=1` in FrostMod's cfg. Takes effect on the next game start. */
export function setNantrap(enabled: boolean): Promise<void> {
  return invoke<void>("set_nantrap", { enabled });
}

/** Aussie mode (high-ping riding): whether the installed FrostMod supports it, and if it is on. */
export interface AussieMode {
  supported: boolean;
  enabled: boolean;
  gameRunning: boolean;
}

export function aussiemodeState(): Promise<AussieMode> {
  return invoke<AussieMode>("aussiemode_state");
}

/** Write or remove `aussiemode=1` in FrostMod's cfg. Takes effect on the next game start. */
export function setAussiemode(enabled: boolean): Promise<void> {
  return invoke<void>("set_aussiemode", { enabled });
}

export function setInstantRefresh(enabled: boolean): Promise<void> {
  return invoke<void>("set_instant_refresh", { enabled });
}

export type VoiceDevice = { name: string; isDefault: boolean };
export type VoiceDevices = {
  inputs: VoiceDevice[];
  outputs: VoiceDevice[];
  /** Set when the machine has no audio at all, so the UI can say so instead of
   *  showing two empty dropdowns. */
  error: string | null;
};

/** Every microphone and output the machine currently offers.
 *
 * Call it each time the picker opens rather than caching — the point is to notice the
 * headset that was plugged in after the app launched. */
export function voiceDevices(): Promise<VoiceDevices> {
  return invoke<VoiceDevices>("voice_devices");
}

export function setVoiceEnabled(enabled: boolean): Promise<void> {
  return invoke<void>("set_voice_enabled", { enabled });
}

/** Share this rider's look with the grid, and install the grid's back. */
export function setPaintSyncEnabled(enabled: boolean): Promise<void> {
  return invoke<void>("set_paint_sync_enabled", { enabled });
}

/** Share model-swap identities alongside paints. */
export function setPaintSyncModels(enabled: boolean): Promise<void> {
  return invoke<void>("set_paint_sync_models", { enabled });
}

export interface RiderModels {
  rider?: string;
  helmet?: string;
  boots?: string;
  bikes?: { bikeId: string; swap: string }[];
}

/** The public rider shape returned by PaintSync joins and room arrivals. */
export interface PaintSyncRiderView {
  riderName: string;
  guid: string | null;
  joinedAt: number;
  paints: { slot: string; fileName: string; sha256: string; size: number; relDest: string; viewOnly?: true }[];
  models?: RiderModels;
}

/** Whether paint sync can run here. It needs Game Integration installed and set to start. */
export interface PaintSyncReadiness {
  ready: boolean;
  reason: "frostmodMissing" | "frostmodDisabled" | null;
}

export function paintSyncReadiness(): Promise<PaintSyncReadiness> {
  return invoke<PaintSyncReadiness>("paint_sync_readiness");
}

/** Pick the tyre pack the 3D previews fit. `""` means "whatever the bike names". */
export function setPreviewTyres(tyres: string): Promise<void> {
  return invoke<void>("set_preview_tyres", { tyres });
}

/** Pick the microphone. `""` means "follow the system default". */
export function setVoiceInputDevice(device: string): Promise<void> {
  return invoke<void>("set_voice_input_device", { device });
}

/** Pick where other riders come out. `""` means "follow the system default". */
export function setVoiceOutputDevice(device: string): Promise<void> {
  return invoke<void>("set_voice_output_device", { device });
}

/** Rebind push-to-talk. Rejects (leaving the old one live) if the combo is taken. */
export function setVoicePttHotkey(hotkey: string): Promise<void> {
  return invoke<void>("set_voice_ptt_hotkey", { hotkey });
}

/** Switch between push-to-talk (hold) and toggle (latch). Rebinds the mic key. */
export function setVoiceToggleToTalk(toggle: boolean): Promise<void> {
  return invoke<void>("set_voice_toggle_to_talk", { toggle });
}

export function setVoiceLevels(inputGain: number, outputVolume: number): Promise<void> {
  return invoke<void>("set_voice_levels", { inputGain, outputVolume });
}

/** Hear riders from where they are on the track, or flat. Applies to the next session. */
export function setVoiceProximity(proximity: boolean): Promise<void> {
  return invoke<void>("set_voice_proximity", { proximity });
}

/** Open the mic and start the level meter. Resolves to a warning when the saved device
 *  is gone and we fell back to the default — the unplugged-headset case. */
export function voiceMeterStart(): Promise<string | null> {
  return invoke<string | null>("voice_meter_start");
}

export function voiceMeterStop(): Promise<void> {
  return invoke<void>("voice_meter_stop");
}

/** Play a short tone on the configured output. Same warning contract as the meter. */
export function voiceTestOutput(): Promise<string | null> {
  return invoke<string | null>("voice_test_output");
}

export type VoiceLevel = { rms: number; peak: number };

/** Live microphone level while the meter is running. */
export function onVoiceInputLevel(cb: (level: VoiceLevel) => void): Promise<UnlistenFn> {
  return listen<VoiceLevel>("voice-input-level", (e) => cb(e.payload));
}

/** Fires when the microphone was opened and then sent no audio at all — which is what
 *  "the mic test does nothing" actually is. The payload says what to check. */
export function onVoiceInputDead(cb: (message: string) => void): Promise<UnlistenFn> {
  return listen<string>("voice-input-dead", (e) => cb(e.payload));
}

/** Fires on both edges of the push-to-talk key: `true` on press, `false` on release. */
export function onVoicePtt(cb: (down: boolean) => void): Promise<UnlistenFn> {
  return listen<boolean>("voice-ptt", (e) => cb(e.payload));
}

/** One other rider in voice on this server. */
export type VoicePeer = {
  peerId: string;
  /** What they call themselves in game. A label — never trusted as an identity. */
  riderName: string;
  /** Their race number, or 0 before they are on the grid. */
  raceNum: number;
  /** The direct connection to them is up. False while it is still being made, and for
   *  anyone whose router we cannot get through to. */
  connected: boolean;
  talking: boolean;
  muted: boolean;
};

export type VoiceStatus = {
  joined: boolean;
  /** The server this room belongs to. */
  server: string;
  peers: VoicePeer[];
  /** Why voice isn't working, when it isn't. */
  error: string | null;
};

/** Who is in voice right now. The panel also gets these pushed; this is the first paint. */
export function voiceStatus(): Promise<VoiceStatus> {
  return invoke<VoiceStatus>("voice_status");
}

/** Silence one rider for the rest of this session. */
export function voiceMute(peerId: string, muted: boolean): Promise<void> {
  return invoke<void>("voice_mute", { peerId, muted });
}

/** Fires whenever the room changes — someone joined, left, started or stopped talking. */
export function onVoiceStatus(cb: (status: VoiceStatus) => void): Promise<UnlistenFn> {
  return listen<VoiceStatus>("voice-status", (e) => cb(e.payload));
}

/** MX Bikes is set to load a profile it can't: its name can't be a Windows folder name, or
 *  the folder isn't there. Either way the game quietly starts a blank profile. */
export interface ProfileProblem {
  kind: "illegalName" | "missingFolder";
  /** `lastprofile` from the game's global.ini, as written. */
  profile: string;
  /** Forbidden characters in the name (illegalName only). */
  badChars: string[];
  /** Real profile folders to pick instead; empty when there are too many to list. */
  existing: string[];
}

/** The problem found at the last check, for a window that opened after it ran. */
export function getProfileProblem(): Promise<ProfileProblem | null> {
  return invoke<ProfileProblem | null>("profile_problem");
}

/** Fires when the check re-runs and the answer changed; `null` means it's fixed. */
export function onProfileProblem(
  cb: (problem: ProfileProblem | null) => void,
): Promise<UnlistenFn> {
  return listen<ProfileProblem | null>("profile-problem", (e) => cb(e.payload));
}

/**
 * Fires at the start of each game session when the mods tree is on a cloud sync tool —
 * either with bytes actually evicted, or merely sitting behind the sync driver.
 */
export function onModsDehydrated(
  cb: (info: ModsDehydrated) => void,
): Promise<UnlistenFn> {
  return listen<ModsDehydrated>("mods-dehydrated", (e) => cb(e.payload));
}

/** The ReShade and tyre health checks, read fresh. */
export function healthCheck(): Promise<HealthReport> {
  return invoke<HealthReport>("health_check");
}

/** Move empty folders out of `mods/tyres` into `mxbapp_moved/tyres`. Returns where each went.
 *  Refused while the game runs. */
export function moveEmptyTyreFolders(): Promise<string[]> {
  return invoke<string[]>("move_empty_tyre_folders");
}

/** Turn ReShade off (`opengl32.dll` → `opengl32.dll.off`) or back on. Refused while the game runs. */
export function setReshadeEnabled(enabled: boolean): Promise<ReshadeHealth> {
  return invoke<ReshadeHealth>("set_reshade_enabled", { enabled });
}

/** Subscribe to trainer repairs.
 *
 *  The game writes a trainer file with uninitialised memory after the bike name, then crashes
 *  reading it back at track load - the most common MX Bikes crash there is. After the player
 *  presses Repair, the app clears that slack, sends the original to the recycle bin, and says
 *  so here. Fires only when something was actually repaired. */
export function onTrainersRepaired(
  cb: (info: TrainersRepaired) => void,
): Promise<UnlistenFn> {
  return listen<TrainersRepaired>("trainers-repaired", (e) => cb(e.payload));
}

/** Toggle watching the mods folder to reload the game on external changes. */
export function setWatchModsReload(enabled: boolean): Promise<void> {
  return invoke<void>("set_watch_mods_reload", { enabled });
}

/** Offer beta builds through the in-app updater, not only full releases. */
export function setBetaUpdates(enabled: boolean): Promise<void> {
  return invoke<void>("set_beta_updates", { enabled });
}

/** Install updates without asking: at launch, or once the app sits unused. */
export function setAutoInstallUpdates(enabled: boolean): Promise<void> {
  return invoke<void>("set_auto_install_updates", { enabled });
}

export function trainerRepairStatus(): Promise<TrainerRepairStatus> {
  return invoke<TrainerRepairStatus>("trainer_repair_status");
}

export function trainerRepairNow(): Promise<TrainerRepairStatus> {
  return invoke<TrainerRepairStatus>("trainer_repair_now");
}

export function onTrainerRepairNeeded(
  cb: (status: TrainerRepairStatus) => void,
): Promise<UnlistenFn> {
  return listen<TrainerRepairStatus>("trainer-repair-needed", (e) => cb(e.payload));
}

/** Allow automatic crash-report and loaded-module diagnostics uploads. */
export function setSendDiagnostics(enabled: boolean): Promise<void> {
  return invoke<void>("set_send_diagnostics", { enabled });
}

export const MODS_WATCH_SLUG = "__mods_watch__";

/** Fires after each install with whether FrostMod picked the new mod up live. */
export function onFrostmodReload(
  cb: (payload: FrostmodReload) => void,
): Promise<UnlistenFn> {
  return listen<FrostmodReload>("frostmod-reload", (event) => {
    installedModsCache.clear();
    cb(event.payload);
  });
}

/**
 * Fires whenever the mods folder gains content — an in-app install or a file dropped in
 * and caught by the watcher. Screens that scan the folder use this to stay current
 * instead of relying on the user to hit Rescan.
 */
export function onModsChanged(cb: () => void): Promise<UnlistenFn> {
  return onFrostmodReload(() => cb());
}

/** The profiles folder as the backend resolved it, and what it holds. */
export type ProfilesScan = {
  /** Absolute path the profiles were read from. */
  dir: string;
  /** Whether that folder is actually there — an empty list means something different
   *  when it isn't (wrong path) than when it is (game never made a profile). */
  exists: boolean;
  profiles: string[];
  /** The profile the rider was last playing (newest `profile.ini` mtime), or `null` when
   *  none could be read. The Presets and Manage screens open on this one instead of
   *  whatever profile happens to sort first, so "Save current" captures the profile the
   *  rider was actually tuning. */
  active: string | null;
};

export function presetsListProfiles(): Promise<ProfilesScan> {
  return invoke<ProfilesScan>("presets_list_profiles");
}

/** Bike ids present in a profile — the targets a loadout can be applied to. */
export function presetsListBikes(profile: string): Promise<string[]> {
  return invoke<string[]>("presets_list_bikes", { profile });
}

/**
 * Drop a bike from a profile and return what's left.
 *
 * The list above is `profile.ini`, not the mods folder, so bikes whose mod is gone linger
 * there with nothing in the Library to uninstall. This is how they go.
 */
export function presetsForgetBike(profile: string, bikeid: string): Promise<string[]> {
  return invoke<string[]>("presets_forget_bike", { profile, bikeid });
}

/** Read a bike's current cosmetic column (for "capture current look"). */
export function presetsReadLoadout(
  profile: string,
  bikeid: string,
): Promise<Loadout> {
  return invoke<Loadout>("presets_read_loadout", { profile, bikeid });
}

export function presetsApply(
  profile: string,
  bikeid: string,
  loadout: Loadout,
  makeActive: boolean,
): Promise<PresetApplyOutcome> {
  return invoke<PresetApplyOutcome>("presets_apply", {
    profile,
    bikeid,
    loadout,
    makeActive,
  });
}

/** All saved presets. */
export function presetsList(): Promise<Preset[]> {
  return invoke<Preset[]>("presets_list");
}

/** Save (or overwrite by name) a preset. */
export function presetsSave(preset: Preset): Promise<void> {
  return invoke<void>("presets_save", { preset });
}

/** Delete a preset by name. */
export function presetsDelete(name: string): Promise<void> {
  return invoke<void>("presets_delete", { name });
}

/** Export a saved preset as a portable one-line share code (`MXBP1-…`). */
export function presetsExport(name: string): Promise<string> {
  return invoke<string>("presets_export", { name });
}

/** Decode a share code *without* saving — preview a shared preset + check mods. */
export function presetsDecode(text: string): Promise<Preset> {
  return invoke<Preset>("presets_decode", { text });
}

/** Import a share code: decode + save + return the stored preset. */
export function presetsImport(text: string): Promise<Preset> {
  return invoke<Preset>("presets_import", { text });
}

/**
 * A riding-feel preset: the settings half of a profile, saved by name.
 *
 * The game keeps these in two files — `profile.ini` (aids, view, input options, graphics
 * quality) and `controls.txt` (per-control gain, deadzone, linearity, smoothing). A preset
 * carries the settings from both and never the bindings, so a shared one can't rebind
 * anyone's controller.
 */
export type Feel = {
  name: string;
  /** `profile.ini` values: section -> key -> value. */
  ini: Record<string, Record<string, string>>;
  /** `controls.txt` tuning, keyed by the game's control name (`CTRL_THROTTLE`). */
  controls: Record<string, Record<string, string>>;
};

/** What applying a feel preset actually changed. */
export type FeelApplyReport = {
  /** `profile.ini` keys written. */
  settings: number;
  /** `controls.txt` tuning values written. */
  tuning: number;
  /** Controls the preset tunes that this profile hasn't bound. */
  missingControls: string[];
};

/** All saved feel presets. */
export function feelList(): Promise<Feel[]> {
  return invoke<Feel[]>("feel_list");
}

/** Read the settings a profile is running right now, ready to be named and saved. */
export function feelCapture(profile: string): Promise<Feel> {
  return invoke<Feel>("feel_capture", { profile });
}

/** Save (or overwrite by name) a feel preset. */
export function feelSave(feel: Feel): Promise<void> {
  return invoke<void>("feel_save", { feel });
}

/** Delete a feel preset by name. */
export function feelDelete(name: string): Promise<void> {
  return invoke<void>("feel_delete", { name });
}

/**
 * Write a saved feel back into a profile.
 *
 * Rejects while the game is running: MX Bikes holds both files for the session and writes
 * them out on exit, so an apply mid-session would be silently overwritten.
 */
export function feelApply(profile: string, name: string): Promise<FeelApplyReport> {
  return invoke<FeelApplyReport>("feel_apply", { profile, name });
}

/** Export a saved feel as a portable one-line share code (`MXBF1-…`). */
export function feelExport(name: string): Promise<string> {
  return invoke<string>("feel_export", { name });
}

/** Decode a feel code *without* saving — preview before importing. */
export function feelDecode(text: string): Promise<Feel> {
  return invoke<Feel>("feel_decode", { text });
}

/** Import a feel code: decode + save + return the stored preset. */
export function feelImport(text: string): Promise<Feel> {
  return invoke<Feel>("feel_import", { text });
}

/** Every mod the Manage tab can act on, enabled and disabled alike. */
export function modsStateScan(): Promise<ModEntry[]> {
  return invoke<ModEntry[]>("mods_state_scan");
}

/** What racing this preset would enable and disable — nothing moves. */
export function modsStatePlan(name: string): Promise<StatePlan> {
  return invoke<StatePlan>("mods_state_plan", { name });
}

/** Enable or disable a hand-picked set of mods, by `rel` path. */
export function modsStateSet(
  rels: string[],
  enabled: boolean,
): Promise<ModsStateOutcome> {
  return invoke<ModsStateOutcome>("mods_state_set", { rels, enabled });
}

/** Send mods to the recycle bin, enabled or disabled, by `rel` path. */
export function modsStateDelete(rels: string[]): Promise<ModsStateOutcome> {
  return invoke<ModsStateOutcome>("mods_state_delete", { rels });
}

/**
 * Race mode: apply the preset's look and leave the game holding only the content it
 * needs. Blank `profile`/`bikeid` skips the cosmetics and does the content alone.
 */
export function modsStateApply(
  name: string,
  profile: string,
  bikeid: string,
): Promise<ModsStateOutcome> {
  return invoke<ModsStateOutcome>("mods_state_apply", { name, profile, bikeid });
}

/** Move every disabled mod back to where it came from. */
export function modsStateRestoreAll(): Promise<ModsStateOutcome> {
  return invoke<ModsStateOutcome>("mods_state_restore_all");
}

export function presetBundleStats(loadout: Loadout): Promise<BundlePlan> {
  return invoke<BundlePlan>("preset_bundle_stats", { loadout });
}

export function presetBundleCreate(name: string): Promise<string> {
  return invoke<string>("preset_bundle_create", { name });
}

export function presetBundleImport(text: string): Promise<Preset> {
  return invoke<Preset>("preset_bundle_import", { text });
}

/** Subscribe to bundle create/import phase updates. */
export function onPresetBundleProgress(
  cb: (p: BundleProgress) => void,
): Promise<UnlistenFn> {
  return listen<BundleProgress>("preset-bundle-progress", (event) => cb(event.payload));
}

// ── Sharing installed files (any track, paint or pack — not just presets) ────

/** What sharing these installed paths would carry, and what it would leave out. */
export function fileSharePlan(paths: string[]): Promise<SharePlan> {
  return invoke<SharePlan>("file_share_plan", { paths });
}

/** Pack + upload the picked files, returning a one-line share code (`MXBS1-…`). */
export function fileShareCreate(paths: string[]): Promise<string> {
  return invoke<string>("file_share_create", { paths });
}

/** Read a share code *without* downloading — preview what it carries. */
export function fileSharePreview(text: string): Promise<SharePreview> {
  return invoke<SharePreview>("file_share_preview", { text });
}

/** Download a share code's files and install them where the sender had them. */
export function fileShareImport(text: string): Promise<FileShare> {
  return invoke<FileShare>("file_share_import", { text });
}

// ── Live share codes (one code, every version) ───────────────────────────────

/**
 * Publish the picked paths under a live code, or push a new version to one already
 * published. `code` names an existing share; omit it to mint a new one.
 *
 * Nothing here signs in: publishing needs no account, and the update key that owns the
 * code is written into the config by the backend and never shown.
 */
export function liveSharePublish(
  paths: string[],
  name?: string,
  code?: string,
): Promise<LiveShareInfo> {
  return invoke<LiveShareInfo>("live_share_publish", { paths, name, code });
}

/** Read a live code *without* installing — same preview a `MXBS1-` code gets. */
export function liveSharePreview(text: string): Promise<SharePreview> {
  return invoke<SharePreview>("live_share_preview", { text });
}

/** Follow a live code and install what it points at now. */
export function liveShareSubscribe(text: string): Promise<FileShare> {
  return invoke<FileShare>("live_share_subscribe", { text });
}

/** Install the version a followed code points at now. */
export function liveShareSync(text: string): Promise<FileShare> {
  return invoke<FileShare>("live_share_sync", { text });
}

/** Ask the control plane what version every followed code is on. */
export function liveShareCheck(): Promise<LiveShareInfo[]> {
  return invoke<LiveShareInfo[]>("live_share_check");
}

/** Every live code this machine publishes or follows. Local — makes no request. */
export function liveShareList(): Promise<LiveShareInfo[]> {
  return invoke<LiveShareInfo[]>("live_share_list");
}

/** Stop following a code. Files it installed stay where they are. */
export function liveShareForget(text: string): Promise<void> {
  return invoke<void>("live_share_forget", { text });
}

/** Install new versions of a followed code as soon as they appear. */
export function liveShareSetAuto(text: string, auto: boolean): Promise<void> {
  return invoke<void>("live_share_set_auto", { text, auto });
}

/**
 * The code plus its update key, for moving a published share to another machine.
 *
 * Fetched only when asked for: whoever holds this string can replace the track for
 * everyone following the code, so it is never rendered beside the code you hand out.
 */
export function liveShareOwnerCode(code: string): Promise<string> {
  return invoke<string>("live_share_owner_code", { code });
}

/** Take over a share published on another machine, from its owner code. */
export function liveShareAdopt(text: string): Promise<LiveShareInfo> {
  return invoke<LiveShareInfo>("live_share_adopt", { text });
}

/** Subscribe to file-share create/import phase updates. Same payload as the preset
 *  bundle's, on its own event so the two dialogs never cross. */
export function onFileShareProgress(
  cb: (p: BundleProgress) => void,
): Promise<UnlistenFn> {
  return listen<BundleProgress>("file-share-progress", (event) => cb(event.payload));
}

/** `"windows"` | `"macos"` | `"linux"`. Features gated on the OS ask the backend rather
 *  than guessing from `navigator.userAgent`, which can't tell Windows from Linux. */
export function appPlatform(): Promise<string> {
  return invoke<string>("app_platform");
}

// ── Experimental features, beta builds, paint sync ───────────────────────────

export interface ExperimentalState {
  /** The MX Bikes GUID this account has claimed, if any. */
  guid?: string;
  version: string;
  /** A semver pre-release suffix (`0.8.0-beta.1`) — what makes this build a beta. */
  prerelease: boolean;
  /**
   * Whether this install has a control-plane account yet.
   *
   * No longer "typed in an invite code": paint sync claims one on its own the first time it
   * runs, so this is simply whether the control plane knows who this is.
   */
  enrolled: boolean;
  /** Whether paint sync is running at all. Off is a setting, not a missing account. */
  paintSyncEnabled: boolean;
  paintSyncModels: boolean;
  riderName: string;
  /** What paint sync last achieved — present so a cold start can say so straight away. */
  sync: SyncState;
  /**
   * The MX Bikes profile paint sync speaks for, or `null` when there is none.
   *
   * Null means nothing can ever be published, which is worth saying rather than leaving as
   * a publish that quietly does nothing.
   */
  profile: string | null;
  /** Paints the sync has installed and can still take back out. */
  syncedPaints: number;
}

export interface PublishOutcome {
  /** Paints sent, across every bike. */
  published: number;
  uploaded: number;
  /** Bikes that carried something worth publishing. */
  bikes: number;
  /** Bikes beyond the cap that were left out. */
  skippedBikes: number;
  /** Paints too large for the control plane to store, so nobody else will see them. */
  oversizedPaints: number;
  digest: string;
  /** The look already matched what was last sent, so nothing went up. */
  unchanged: boolean;
}

export interface PullOutcome {
  riders: number;
  installed: number;
  alreadyHad: number;
  /** Entries refused because their destination wasn't safe to write. */
  rejected: number;
  /** Paints left alone because that file is the player's own, not one the sync installed. */
  keptYours: number;
  /** Destinations two riders disagreed about, where neither was installed. */
  conflicted: number;
}

/** What the last publish and the last pull achieved, as the backend recorded them. */
export interface SyncState {
  publishedDigest: string;
  /** Unix milliseconds; `0` means never. */
  publishedAt: number;
  publishedBikes: number;
  publishedPaints: number;
  pulledAt: number;
  pulledRiders: number;
  keptYours: number;
  conflicted: number;
}

/**
 * A background publish or pull, as it happens.
 *
 * Both run in spawned tasks off actions the player didn't ask for directly — an apply, a
 * launch, a file changing under us. Before this event they were invisible: the only report
 * was a log line, so "is this working?" had no answer anywhere on screen.
 */
export interface SyncEvent {
  phase: "publishing" | "published" | "pulling" | "pulled" | "failed";
  publish?: PublishOutcome;
  pull?: PullOutcome;
  error?: string;
}

export function onSyncEvent(cb: (event: SyncEvent) => void): Promise<UnlistenFn> {
  return listen<SyncEvent>("paint-sync", (e) => cb(e.payload));
}

/** Riders on this server's grid who aren't sharing paints (not on paint sync, or on an app
 *  too old for it). Empty when not on a server or not in a paint-sync room. */
export function paintSyncNotSharing(): Promise<string[]> {
  return invoke<string[]>("paint_sync_not_sharing");
}

export function experimentalState(): Promise<ExperimentalState> {
  return invoke<ExperimentalState>("experimental_state");
}

/** Trade an invite code for an account. The token is stored by the backend, never here. */
export function enrollAccount(code: string, riderName: string): Promise<string> {
  return invoke<string>("enroll_account", { code, riderName });
}

/**
 * Claim this player's MX Bikes GUID — the identity that survives a rider-name change and
 * the one the dedicated server logs on every connection. First-come on the server side.
 */
export function setGuid(guid: string): Promise<void> {
  return invoke<void>("set_guid", { guid });
}

/** Publish this rider's paints so everyone else on the server can see them. */
/**
 * Publish everything this rider is wearing, across every bike.
 *
 * The app does this on its own whenever the look changes, so this is the button for wanting
 * to see it happen. `force` sends an unchanged look anyway — without it, pressing Publish
 * after a successful one is correctly a no-op, which reads as the button being broken.
 */
export function publishPaints(force = false, profile?: string): Promise<PublishOutcome> {
  return invoke<PublishOutcome>("publish_paints", { profile: profile ?? null, force });
}

/**
 * Install every other rider's paints.
 *
 * The app already does this on its own when the game launches — this is the manual retry
 * for a sync that ran before someone had published, or that hit a flaky connection.
 */
export function syncPaints(): Promise<PullOutcome> {
  return invoke<PullOutcome>("sync_paints");
}

export interface RemoveOutcome {
  removed: number;
  /** Paints left alone because their bytes have changed since the sync wrote them. */
  keptYours: number;
  /** Recorded paints whose file had already gone. */
  missing: number;
}

/**
 * Take every synced paint back out of the mods folder.
 *
 * Turning the sync off leaves what it already installed, so this is the way to actually get
 * the folder back. Only files the sync wrote and nobody has edited since are touched.
 */
export function removeSyncedPaints(): Promise<RemoveOutcome> {
  return invoke<RemoveOutcome>("remove_synced_paints");
}

/** Someone besides the owner allowed to ride a locked paint: an MXB App rider by name, or a GUID. */
export interface PaintTeamEntry {
  kind: "account" | "guid";
  id: string;
}

/** One of the rider's own paints, with View-only, Locked and its team list. */
export interface OwnPaint {
  sha256: string;
  fileName: string;
  relDest: string;
  bikeId: string;
  slot: string | null;
  /** In the look last published; otherwise a policy kept on a paint the rider took off. */
  worn: boolean;
  viewOnly: boolean;
  locked: boolean;
  /** A bike paint: the only kind a server can refuse, so the only kind a lock applies to. */
  lockable: boolean;
  team: PaintTeamEntry[];
}

export interface OwnPaints {
  /** Steam sign-in proved this rider's GUID, which a lock needs. */
  canLock: boolean;
  /** The control plane has view-only/locked paints on. False: show no controls at all. */
  viewOnlyAvailable?: boolean;
  paints: OwnPaint[];
}

/** The rider's own paints and what they've said about each. */
export function paintPolicies(): Promise<OwnPaints> {
  return invoke<OwnPaints>("paint_policies");
}

/**
 * View-only: other riders see it on the server, and their app deletes it when the game closes.
 * Locked: only the owner and `team` may ride in it, on MXB servers that enforce locks.
 */
export function setPaintPolicy(
  sha256: string,
  viewOnly: boolean,
  locked: boolean,
  team: PaintTeamEntry[],
): Promise<void> {
  return invoke<void>("set_paint_policy", { sha256, viewOnly, locked, team });
}

// ── Dedicated servers ────────────────────────────────────────────────────────

/** A dedicated server the player administers, as stored in the app config. */
export interface ServerRef {
  id: string;
  name: string;
  /** Base URL of the `mxb-agent` on the host, e.g. `http://203.0.113.10:8787`. */
  url: string;
  /** Bearer token from that host's `agent.json`. */
  token: string;
  /** Control-plane id once this server is in the public list; empty when it isn't. */
  registryId?: string;
}

/** What `mxb-agent` reports about a server. */
export interface ServerStatus {
  game: {
    running: boolean;
    pid: number | null;
    uptime_secs: number;
    /** Times the agent brought the game back after it exited on its own. */
    restarts: number;
  };
  port: number;
  server: {
    name: string | null;
    track: string | null;
    maxClients: string | null;
  };
}

/** A server the control plane knows about — the list the join picker offers. */
export interface RegisteredServer {
  id: string;
  name: string;
  region: string;
  /** `host:port`, the form the game's connect flag takes. */
  address: string;
}

/**
 * The joinable servers. Empty when this install hasn't enrolled — the registry needs a
 * token — so callers should fall back to asking for an address rather than showing an error.
 */
export function cpServers(): Promise<RegisteredServer[]> {
  return invoke<RegisteredServer[]>("cp_servers");
}

/** One live server from the game's master list — what the Servers tab shows per row. */
export interface MasterServer {
  name: string;
  /** `ip:port`, ready for {@link joinServer}. */
  address: string;
  /** False when the game can't be pointed at that address — a server registered over IPv6
   *  with no routable IPv4 interface. The row still shows; its Join doesn't. */
  joinable: boolean;
  /** The address the server reports for itself, usually on its own LAN. Detail only. */
  lanAddress: string;
  players: number;
  maxPlayers: number;
  /** Round-trip in ms, or `null` when the server didn't answer. */
  pingMs: number | null;
  passworded: boolean;
  /** The operator's own label — "USA", "EU West". Not the track. */
  location: string;
  /** Bots riding on it, not counted in `players`. An MXB native server appends `+N bots` to
   *  its location; {@link splitBots} moves that here. 0 for every other server. */
  bots: number;
  /** Licence class required to join: "D" | "C" | "B" | "A", or "" for none. */
  rating: string;
  /** What it's running. */
  track: string;
  trackLayout: string;
  /** Allowed bike categories and models; empty means anything goes. */
  categories: string[];
  bikes: string[];
  /** The session in progress and how long it runs. */
  session: string;
  raceLength: string;
  /** "Sunny" | "Cloudy" | "Rainy", and whether it changes during the session. */
  conditions: string;
  realisticWeather: boolean;
  forceCockpit: boolean;
  noAids: boolean;
  limitedTyreSets: boolean;
  /** Why the spam filter would hide this row, or `""` to show it. Rows arrive either way so
   *  the tab can say how many it hid and let you look at them. */
  hidden: string;
}

/**
 * Every live MX Bikes server, as the in-game WORLD browser sees it, read straight from
 * PiBoSo's master server.
 *
 * Usually free: the app sweeps on its own beat for as long as it is open, so this hands back
 * the last sweep whenever that is still current and only goes to the master when it isn't.
 *
 * `source` says whose list it is. A machine with no MX Bikes on it can't sweep at all and gets
 * `shared` — the pooled list every other app has been feeding — so the tab can draw its age
 * instead of an error where the servers should be. Rejects only when there is no list anywhere:
 * this app couldn't sweep and the pool had nothing either.
 */
export function listMasterServers(): Promise<CachedServers> {
  return invoke<CachedServers>("list_master_servers").then(withBots);
}

/** The `+N bots` tag an MXB native server puts at the end of its location. */
const BOT_TAG = /(?:^|\s)\+(\d{1,3}) bots?$/;

/**
 * Move an MXB native server's `+N bots` tag out of its location into `bots`. Its rider count
 * is people only; the bots ride in the location text, which the game's own browser never
 * draws. Any other server comes back with `bots: 0` and its location untouched.
 */
export function splitBots(s: MasterServer): MasterServer {
  const location = s.location ?? "";
  const tag = BOT_TAG.exec(location);
  if (!tag) return { ...s, bots: s.bots ?? 0 };
  return { ...s, location: location.slice(0, tag.index).trim(), bots: Number(tag[1]) };
}

function withBots(list: CachedServers): CachedServers {
  return { ...list, servers: list.servers.map(splitBots) };
}

/**
 * Every background refresh, as it lands.
 *
 * The app keeps reading the list while nobody is on the tab, so a tab that stays open can be
 * kept current without asking for anything — no spinner, no second fetch, and no wait when
 * somebody comes back to it.
 */
export function onServersSwept(cb: (list: CachedServers) => void): Promise<UnlistenFn> {
  return listen<CachedServers>("servers-swept", (event) => cb(withBots(event.payload)));
}

/** A list to draw at once, and the moment it was true. */
export interface CachedServers {
  servers: MasterServer[];
  /** Milliseconds since the epoch; 0 when there was nothing to give. */
  asOf: number;
  /** `local` for this install's own last sweep, `shared` for the pooled one, `""` for neither. */
  source: "local" | "shared" | "";
}

/**
 * The list to paint while the real one is being fetched.
 *
 * A sweep is a Steam sign-in, a master login and a datagram to every server that answers, so
 * the tab has nothing on it for seconds. This is this install's own last sweep — or, for
 * somebody who has never had one, the snapshot another app contributed a minute ago. Never
 * rejects: it is a head start on a fetch that is happening anyway.
 */
export function cachedMasterServers(): Promise<CachedServers> {
  return invoke<CachedServers>("cached_master_servers").then(withBots);
}

/**
 * Ask one server about itself, right now.
 *
 * The list can be minutes old by the time somebody clicks a row, and the rider count, the
 * session and the track all move in that time. This costs one datagram and no sign-in.
 */
export function probeServer(address: string): Promise<MasterServer> {
  return invoke<MasterServer>("probe_server", { address }).then(splitBots);
}

/** A server the player saved by address: only what they typed, in the order they chose. */
export interface SavedServer {
  /** `host:port`, normalised the way Join takes it. */
  address: string;
  /** The player's label; `""` means "whatever the server calls itself". */
  name: string;
}

/**
 * Errors the saved-server commands return as codes rather than sentences, for the tab to
 * translate. Anything else is the address parser's own message.
 */
export const SAVED_SERVER_ERRORS = {
  duplicate: "saved_server_duplicate",
  missing: "saved_server_missing",
  full: "saved_server_full",
} as const;

export function savedServers(): Promise<SavedServer[]> {
  return invoke<SavedServer[]>("saved_servers");
}

/** Save a server. Resolves with the whole list as stored, the new address normalised. */
export function addSavedServer(address: string, name: string): Promise<SavedServer[]> {
  return invoke<SavedServer[]>("add_saved_server", { address, name });
}

export function editSavedServer(
  address: string,
  newAddress: string,
  name: string,
): Promise<SavedServer[]> {
  return invoke<SavedServer[]>("edit_saved_server", { address, newAddress, name });
}

export function removeSavedServer(address: string): Promise<SavedServer[]> {
  return invoke<SavedServer[]>("remove_saved_server", { address });
}

export function reorderSavedServers(order: string[]): Promise<SavedServer[]> {
  return invoke<SavedServer[]>("reorder_saved_servers", { order });
}

/**
 * Ask saved servers the sweep didn't carry about themselves, at once. Only saved addresses are
 * asked; a server that doesn't answer is simply missing from the result.
 */
export function probeSavedServers(addresses: string[]): Promise<MasterServer[]> {
  return invoke<MasterServer[]>("probe_saved_servers", { addresses });
}

/** `up`, `degraded`, `down`, or `unknown` when too few apps have checked to say. */
export type MasterState = "up" | "degraded" | "down" | "unknown";

/**
 * What every other app is seeing of MX Bikes' master server.
 *
 * Nobody can answer "is the master down or is it me" from one machine, which is exactly why
 * the game's own `connection timeout` sends people off to reinstall something that works.
 * This is the same failure, counted across everyone who tried recently.
 */
export interface MasterStatus {
  state: MasterState;
  /** The sentence, already written and carrying the numbers. English; see {@link masterStatus}. */
  summary: string;
  master: {
    /** Distinct installs that tried at all in the window. */
    installs: number;
    /** How many of them are failing right now. */
    failing: number;
    /** Minutes it has been failing, when the state is `down` and it can be said at all. */
    failingForMinutes: number | null;
  };
  windowMinutes: number;
}

/**
 * Ask what everyone else is seeing. `null` when the control plane couldn't be reached.
 *
 * `summary` arrives in English, from the control plane, because it is composed in one place
 * and the status page, this app and a Discord bot all show the same wording. The app pairs it
 * with a translated heading rather than rendering it alone.
 */
export function masterStatus(): Promise<MasterStatus | null> {
  return invoke<MasterStatus | null>("master_status");
}

/** One line of {@link connectionSelfTest}. `state` is `ok`, `fail`, or `skip`. */
export interface ConnectionCheck {
  id: "internet" | "dns" | "udp" | "master" | "others";
  state: "ok" | "fail" | "skip";
  /** The technical half — a host, an error, a count. Untranslated, for pasting into Discord. */
  detail: string;
}

export interface ConnectionSelfTest {
  /** `upstream` (the master, not you), `local` (this machine), `fine`, or `unknown`. */
  verdict: "upstream" | "local" | "fine" | "unknown";
  checks: ConnectionCheck[];
  summary: string | null;
}

/**
 * Walk this machine's side of the connection and say whose problem it is.
 *
 * Runs outwards from the machine — internet, the master's name, outbound UDP, our own fetch —
 * and finishes with what everyone else is seeing, which is the only check that can overturn
 * the rest: when the master is down, every machine in the world looks broken from the inside.
 */
export function connectionSelfTest(): Promise<ConnectionSelfTest> {
  return invoke<ConnectionSelfTest>("connection_selftest");
}

/** What came of a command sent to FrostMod. Mirrors `frostmod::CommandOutcome`. */
export type FrostmodCommandOutcome =
  | "signaled"
  | "not_running"
  | "write_failed"
  | "unsupported"
  | "held"
  | "withheld";

/**
 * Unwedge MX Bikes' own server browser, without restarting the game.
 *
 * For the bug where Browse says "connection timeout" for the rest of a session once you have
 * left a server. The game's master login is left half-open and its opener sends nothing at all
 * while it stays that way, so the screen times out on a master that is answering everyone else
 * perfectly well. FrostMod recognises that state and clears it on its own; this is the button
 * for the cases it deliberately sits out.
 *
 * `withheld` means the installed FrostMod predates the verb — it would drop it silently, and
 * saying so beats reporting a success that never happened.
 */
export function resetServerBrowser(): Promise<FrostmodCommandOutcome> {
  return invoke<FrostmodCommandOutcome>("reset_server_browser");
}

/**
 * Put a server on the shared address book deliberately, as its own operator.
 *
 * The app already contributes every address a master sweep turned up, and the control plane
 * holds each one back until distinct networks have independently seen it — which is what makes
 * an anonymous write safe to hand back to thousands of apps. This is the way round that for a
 * server two strangers will never happen to report: a new one, or a private one that was never
 * in the master's list to be seen in.
 *
 * Needs an enrolled account; rejects with the control plane's own wording when there isn't one.
 * Resolves with the address as stored — normalised, default port filled in — which is worth
 * showing back, since it is usually not quite what was typed.
 */
export function registerServerAddress(address: string): Promise<string> {
  return invoke<string>("register_server_address", { address });
}

/** Where a rider stands in a server's line. */
export type QueuePhase = "waiting" | "turn" | "launched" | "joined" | "ended";

export interface QueueState {
  /** Normalized `host:port`. */
  address: string;
  name: string;
  /** `turn`: a slot is ours but the game was already open, so join it from the game. */
  phase: QueuePhase;
  position: number;
  waiting: number;
  players: number | null;
  maxPlayers: number | null;
  /** `"missed"`, `"offline"`, or a launch error to show as is. */
  error: string | null;
}

/**
 * Wait in line for a full server. The app watches the server and launches the game into it
 * when a slot is ours. Only riders using MXB App are in the line.
 */
export function queueJoin(
  address: string,
  name: string,
  categories: string[],
  bikes: string[],
): Promise<QueueState> {
  return invoke<QueueState>("queue_join", { address, name, categories, bikes });
}

export function queueLeave(): Promise<void> {
  return invoke<void>("queue_leave");
}

export function queueStatus(): Promise<QueueState | null> {
  return invoke<QueueState | null>("queue_status");
}

/** How many are waiting for each server, keyed by normalized `host:port`. */
export function queueCounts(addresses: string[]): Promise<Record<string, number>> {
  return invoke<Record<string, number>>("queue_counts", { addresses });
}

export function onServerQueue(cb: (state: QueueState) => void): Promise<UnlistenFn> {
  return listen<QueueState>("server-queue", (event) => cb(event.payload));
}

/** Who the app can name on a server, and how it knows. */
export interface ServerRiders {
  riders: string[];
  /** `"session"` is the game's own grid, for the server you're on — everyone.
   *  `"app"` is the riders whose own apps reported being there, which is a subset. */
  source: "session" | "app" | "";
}

/**
 * The riders on a server, as far as anything can honestly say.
 *
 * MX Bikes never tells a stranger who is on a server, so a full list only exists for the
 * server you are on. Everywhere else this names the players running MXB App and nobody else —
 * which is why {@link ServerRiders.source} has to be shown beside it.
 */
export function serverRiders(address: string, name: string): Promise<ServerRiders> {
  return invoke<ServerRiders>("server_riders", { address, name });
}

/**
 * How many riders on each of these servers are running paint sync, keyed by address.
 *
 * Servers with nobody on them are left out rather than sent back as zero — the browser draws
 * a badge or it doesn't, and there is no row that wants to say "0 riders synced".
 *
 * One request for the whole list, which is why this takes the list rather than being called
 * per row: {@link serverRiders} names the people on one server and is what the detail panel
 * asks once a row is open.
 */
export function serversWithPaintSync(
  servers: { name: string; address: string }[],
): Promise<Record<string, number>> {
  return invoke<Record<string, number>>("servers_with_paint_sync", { servers });
}

/** The addresses among `servers` run by somebody with the supporter pack. Best-effort. */
export function supporterServers(
  servers: { name: string; address: string }[],
): Promise<string[]> {
  return invoke<string[]>("supporter_servers", { servers });
}

/** What track a server is running, matched against what you have and what you could get. */
export interface TrackGuess {
  /** The internal id the server published, e.g. `mmx_supercross`. */
  id: string;
  /**
   * The installed track's file or folder name; `""` when it isn't installed. For a stock
   * track this is the name the game shows — "Forest Raceway", not `forest`.
   */
  installed: string;
  /**
   * True when the track shipped with the game. Still means you have it — there is just
   * nowhere to go and get it, because it was never a mod.
   */
  stock: boolean;
  /** The installed track's own preview image, as a data URL. */
  preview: string;
  /**
   * Where a copy could come from: `"mods"` (mxb-mods.com), `"shop"`, `"hub"`, or `""` when
   * nothing matched.
   */
  source: "mods" | "shop" | "hub" | "";
  productId: number;
  productName: string;
  productUrl: string;
  productImage: string;
  /** False when the name only resembles the track — show it as a guess. */
  exact: boolean;
  /**
   * You have this track but it is switched off in Manage: the `rel` that {@link modsStateSet}
   * turns back on. `""` otherwise. `installed` is empty for these — the game can't see it.
   */
  inactive: string;
}

/**
 * Work out which track a server means. The server publishes an internal id and nothing else,
 * which is not a product title and not something anyone can search for.
 */
export function guessServerTrack(track: string, hint?: string): Promise<TrackGuess> {
  return invoke<TrackGuess>("guess_server_track", { track, hint });
}

/** Card art for the server browser: track id to its preview, for every id the player has
 *  installed or got with the game; `""` for one of those with no picture. The rest are left
 *  out. One call for the whole list. */
export function serverTrackPreviews(tracks: string[]): Promise<Record<string, string>> {
  return invoke<Record<string, string>>("server_track_previews", { tracks });
}

/** Of these track ids, the ones you have but Manage has switched off, each mapped to the `rel`
 *  that {@link modsStateSet} turns back on. Active and absent ids are left out. */
export function serverTrackInactive(tracks: string[]): Promise<Record<string, string>> {
  return invoke<Record<string, string>>("server_track_inactive", { tracks });
}

export interface CatalogPrice {
  currency: string | null;
  base: number | null;
  /** The discounted price, when there is one. */
  sale: number | null;
  free: boolean;
}

/** A track the player doesn't have, as our server knows it. */
export interface CatalogTrack {
  source: "mods" | "shop";
  /** False when the product only resembles the track. */
  exact: boolean;
  name: string;
  url: string;
  /** mxb-mods.com's post slug, which is what an install needs. */
  slug: string | null;
  /** Our copy of its picture. */
  image: string | null;
  price: CatalogPrice | null;
}

/** What our server knows about tracks the player doesn't have. Ids it hasn't looked up yet
 *  are left out, and it goes to find them, so asking later fills them in. */
export function serverTrackCatalog(tracks: string[]): Promise<Record<string, CatalogTrack>> {
  return invoke<Record<string, CatalogTrack>>("server_track_catalog", { tracks });
}

export type ServerAction = "start" | "stop" | "restart";

/** Close (or bring back) the ReShade busy-server warning for this install. */
export function setReshadeWarningDismissed(dismissed: boolean): Promise<void> {
  return invoke<void>("set_reshade_warning_dismissed", { dismissed });
}

export function listServers(): Promise<ServerRef[]> {
  return invoke<ServerRef[]>("list_servers");
}

/** Replace the whole saved list — the UI owns add/edit/remove and ordering. */
export function saveServers(servers: ServerRef[]): Promise<void> {
  return invoke<void>("save_servers", { servers });
}

/** Commands take an id, not a token: the frontend never hands back a secret it was given. */
export function serverStatus(id: string): Promise<ServerStatus> {
  return invoke<ServerStatus>("server_status", { id });
}

export function serverAction(id: string, action: ServerAction): Promise<unknown> {
  return invoke<unknown>("server_action", { id, action });
}

/** The tracks that host has installed — the only values its `.ini` will accept. */
export function serverTracks(id: string): Promise<string[]> {
  return invoke<string[]>("server_tracks", { id });
}

/**
 * Ask an agent to describe itself before it's saved, so the add form can fill in the name
 * the host already knows — and so a bad address or token fails here rather than as a dead
 * row in the list.
 */
export function serverProbe(url: string, token: string): Promise<ServerStatus> {
  return invoke<ServerStatus>("server_probe", { url, token });
}

/**
 * What an `mxb://` link asked the app to open.
 *
 * The only shapes it answers — and what a shared https link (see `serverLink` and
 * `modLink`) sends the browser on to:
 *
 * - `mxb://enroll?code=…` — enrollment, with the invite code filled in
 * - `mxb://server?addr=1.2.3.4:54210` — the join dialog, on that address
 * - `mxb://mod?game=mxb&type=tracks&slug=…&cat=12` — that mod's page
 * - `mxb://install?id=<uuid>` — the install prompt for an mxbsecure.com catalog mod
 *
 * Every field has already been checked by the backend. None of them acts on its own: a
 * link fills a form in or opens a page, and joining, enrolling and installing stay behind
 * the button they always were — any page the player visits can open one of these.
 */
export type DeepLink =
  | { kind: "enroll"; code: string }
  | { kind: "server"; address: string }
  | {
      kind: "mod";
      /** Which catalog the slug belongs to — `mxb` or `gpb`. */
      game: string;
      slug: string;
      /** The browse tab's id, e.g. `tracks`. */
      modType: string;
      /** The browse category it was shared from, when the sharer's page knew one. */
      category: number | null;
    }
  | { kind: "install"; /** The catalog mod's public id, a lowercase UUID. */ id: string };

/**
 * An `mxb://` link was opened.
 *
 * The event carries nothing: the link is taken from the backend, which parsed and checked it.
 * The app's two remote-origin windows can emit events, so a `deep-link` event's payload is not
 * something to trust; one we didn't send finds nothing to take.
 */
export function onDeepLink(cb: (link: DeepLink) => void): Promise<UnlistenFn> {
  return listen("deep-link", () => {
    void invoke<DeepLink | null>("take_deep_link")
      .then((link) => {
        if (link) cb(link);
      })
      .catch(() => {});
  });
}

/**
 * Where a shared link points — the page that hands a browser the `mxb://` link above.
 *
 * What gets copied is an ordinary https link, not the `mxb://` one: a custom scheme does
 * nothing at all in the browser of someone who hasn't installed the app, which is most of
 * the people a server or a mod gets shared with. The page at the other end opens the app
 * for everyone who has it, and says what the link was for and where to get it for everyone
 * who doesn't. It lives in `links/` in the mxbsecure-web repo.
 */
const SHARE_HOST = "https://open.mxbsecure.com";

/** The link to share a server: opens its join dialog, address filled in. */
export function serverLink(address: string): string {
  return `${SHARE_HOST}/server/${address.trim()}`;
}

/** The link to share a mod: opens its page, on the right tab and category. */
export function modLink(opts: {
  game: string;
  modType: string;
  slug: string;
  category?: number | null;
}): string {
  const path = `${SHARE_HOST}/mod/${opts.game}/${opts.modType}/${opts.slug}`;
  return opts.category == null ? path : `${path}?cat=${opts.category}`;
}

/** Where a server can be hosted, as the control plane will accept it. */
export const SERVER_REGIONS = [
  "eu-central-1",
  "eu-west-1",
  "us-east-1",
  "us-west-2",
  "ap-southeast-2",
] as const;

/**
 * What the region picker starts on.
 *
 * Where somebody else's hardware physically sits is unknowable from here, so this is a
 * guess either way — but the control plane provisions in `us-west-2` and nothing else, so
 * that is the better guess than whichever region happened to be first in the list.
 */
export const DEFAULT_SERVER_REGION = "us-west-2";

/**
 * A server the control plane runs for this account.
 *
 * Carries the agent token, which the public list never does. That is the point: a
 * provisioned box has no console and prints its pairing code to nobody, so its owner has no
 * other way to get the credential for a server they are paying for.
 */
export interface CloudServer {
  id: string;
  name: string;
  region: string;
  /** `host:port` players connect to. Empty until the box has announced itself. */
  address: string;
  agentUrl: string | null;
  agentToken: string | null;
  instanceId: string | null;
  published: boolean;
  createdAt: number;
  /** When it was last seen empty, or `null` while someone is riding. */
  idleSince: number | null;
  /** Minutes of emptiness before it destroys itself. */
  idleMinutes: number;
  /** `pending` | `running` | `stopping` | `stopped` | `gone` | `self-hosted`. */
  state: string;
  publicIp: string | null;
  /**
   * What the box last reported doing — `downloading the game`, `ready`, `failed`.
   *
   * The only window into a machine with no console and no key pair. A bootstrap that failed
   * and one still downloading are otherwise indistinguishable from here.
   */
  bootstrapStage: string | null;
  bootstrapAt: number | null;
  /** The tail of the transcript, present only when the bootstrap gave up. */
  bootstrapLog: string | null;
}

/** The servers the control plane runs for this account, and what it takes to drive them. */
export function cloudServers(): Promise<CloudServer[]> {
  return invoke<CloudServer[]>("cloud_servers");
}

/** Destroy one, and stop paying for it. */
export function destroyCloudServer(id: string): Promise<void> {
  return invoke<void>("destroy_cloud_server", { id });
}

export interface PublishResult {
  /** The registry id, needed to take it back out of the list. */
  id: string;
  /** False when the control plane couldn't reach the agent — recorded, but not advertised. */
  published: boolean;
}

/**
 * Put a server into the public list.
 *
 * Takes nothing but the region: the address is the agent's host joined to the port it
 * reports, and the name comes from the server's own `.ini`.
 */
export function publishServer(id: string, region: string): Promise<PublishResult> {
  return invoke<PublishResult>("publish_server", { id, region });
}

/** Take it back out. Only the account that registered it may. */
export function unpublishServer(registryId: string): Promise<void> {
  return invoke<void>("unpublish_server", { registryId });
}

/** The address and token packed into the one-line code `mxb-agent` prints at startup. */
export interface Pairing {
  url: string;
  token: string;
}

/**
 * Unpack that code. The agent already knows its own address and token, so pairing is a
 * paste rather than two fields transcribed off a terminal.
 */
export function parsePairing(blob: string): Promise<Pairing> {
  return invoke<Pairing>("parse_pairing", { blob });
}

/** Change server settings. The agent restarts the game, which reads its `.ini` only at startup. */
export function serverSetConfig(
  id: string,
  patch: { track?: string; name?: string; maxClients?: number },
): Promise<unknown> {
  return invoke<unknown>("server_set_config", { id, patch });
}

/** Where Frost's Studio is installed, if it is. `null` when it isn't. */
export type StudioInstall = { path: string; version: string };

/** Is Frost's Studio installed? Windows answers from the registry; elsewhere this is a
 *  search of the usual places, plus whatever path the player pointed at. */
export function studioInstall(): Promise<StudioInstall | null> {
  return invoke<StudioInstall | null>("studio_install");
}

/**
 * Start Frost's Studio, optionally on a named screen (`"replay"`).
 *
 * The screen name is how a plugin whose panels live in the Studio is opened from here: the
 * manager still sells, installs and updates it, and hands the person straight to the window
 * its panels are actually in. Rejects with a real reason when the Studio can't be started.
 */
export function launchStudio(view?: string): Promise<void> {
  return invoke<void>("launch_studio", { view: view ?? null });
}

/** Which screen this Studio was started on, from `--view`. Null when nobody asked.
 *  Registered by Frost's Studio only — it is how the manager's handoff arrives. */
export function initialView(): Promise<string | null> {
  return invoke<string | null>("initial_view");
}

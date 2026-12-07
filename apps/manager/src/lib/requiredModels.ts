import { MOD_TYPES, type ModType } from "@frost/shared/api/mods";
import type { BikeModels, ModSummary } from "@frost/shared/types";

export type RequiredModelKind =
  | "bike"
  | "rider"
  | "helmet"
  | "boots"
  | "protection"
  | "gloves"
  | "tyres"
  | "other";

export interface RequiredModel {
  kind: RequiredModelKind;
  label: string;
  url: string | null;
  slug: string | null;
  paid: boolean;
  evidence: string;
}

export interface InstalledModels {
  bikes: string[];
  helmets: string[];
  boots: string[];
  protection: string[];
  riders: string[];
  tyres: string[];
}

export interface ListingLink {
  href: string;
  text: string;
}

export interface ListingText {
  text: string;
  links: ListingLink[];
}

/**
 * Turn WordPress' rendered description into the two things requirement detection needs:
 * readable prose and the links that were attached to that prose. This deliberately uses no
 * browser APIs: the detector also runs in Bun's test process, where `document` does not exist.
 * Blocks become newlines before tags disappear so two paragraphs cannot accidentally form one
 * requirement sentence. A small numeric/named entity decoder covers WordPress output without
 * pulling an HTML parser into the manager bundle.
 */
export function htmlToListingText(html: string): ListingText {
  const links: ListingLink[] = [];
  let marked = html.replace(
    /<a\b[^>]*\bhref\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s>]+))[^>]*>([\s\S]*?)<\/a>/gi,
    (_all, dq: string, sq: string, bare: string, body: string) => {
      const href = decodeEntities(dq || sq || bare || "").trim();
      const text = decodeEntities(body.replace(/<[^>]*>/g, " ")).replace(/\s+/g, " ").trim();
      links.push({ href, text });
      return ` ${text} ${href} `;
    },
  );
  marked = marked
    .replace(/<(?:br|\/p|\/div|\/li|\/h[1-6])\b[^>]*>/gi, "\n")
    .replace(/<[^>]*>/g, " ");
  const text = decodeEntities(marked)
    .replace(/[\u2018\u2019]/g, "'")
    .replace(/[\u201c\u201d]/g, '"')
    .replace(/\r/g, "")
    .replace(/[ \t]+/g, " ")
    .replace(/ *\n */g, "\n")
    .replace(/\n{2,}/g, "\n")
    .trim();
  return { text, links };
}

function decodeEntities(value: string): string {
  const named: Record<string, string> = {
    amp: "&", apos: "'", gt: ">", lt: "<", nbsp: " ", quot: '"',
    ndash: "–", mdash: "—", rsquo: "'", lsquo: "'", rdquo: '"', ldquo: '"',
  };
  return value.replace(/&(#x[0-9a-f]+|#\d+|[a-z]+);/gi, (whole, code: string) => {
    if (code[0] !== "#") return named[code.toLowerCase()] ?? whole;
    const hex = code[1].toLowerCase() === "x";
    const point = Number.parseInt(code.slice(hex ? 2 : 1), hex ? 16 : 10);
    return Number.isFinite(point) ? String.fromCodePoint(point) : whole;
  });
}

const URL_RE = /https?:\/\/[^\s<>"')\]]+/gi;
const NEGATED = /requires?\s+(?:zero|no)\b|no\s+model\s+swaps?\s+(?:are\s+)?needed|does(?:n't| not)\s+require|model\s+swaps?\s+are\s+supported|works?\s+on\s+every\s+bike/i;
const TRIGGER = /\b(?:requires?|required|you\s+need|need\s+the|must\s+have|only\s+works?\s+(?:for|with|on|by)|works?\s+only|made\s+for|for\s+the\s+.+?model\s*swap|model\s+here\s+is\s+a\s+link|link\s+for\s+(?:the\s+)?|you\s+can\s+only\s+make\s+this\s+work\s+by\s+having)\b/i;
const IGNORE = /\b(?:psd|template|discord|youtube|patreon|paypal|password|font|plugin|tool|app)\b/i;

function kindOf(value: string): RequiredModelKind {
  if (/tyres?|tires?/i.test(value)) return "tyres";
  if (/helmets?|\bsm10\b|moto\s*10|\bse[45]\b/i.test(value)) return "helmet";
  if (/boots?|tech\s*10|tech10/i.test(value)) return "boots";
  if (/gloves?/i.test(value)) return "gloves";
  if (/protection|neck\s*brace|chest\s*protector/i.test(value)) return "protection";
  if (/hoodie|rider\s*(?:body|model)/i.test(value)) return "rider";
  if (/bike|model\s*swap|modelswap|\bk[xt]f\b|\bcrf\b|supporter\s+model/i.test(value)) return "bike";
  return "other";
}

function slugFromUrl(url: string | null): string | null {
  if (!url) return null;
  try {
    const parsed = new URL(url);
    if (!/(?:^|\.)mxb-mods\.com$/i.test(parsed.hostname)) return null;
    return parsed.pathname.split("/").filter(Boolean)[0] ?? null;
  } catch {
    return null;
  }
}

const GENERIC_LINK_TEXT = /^(?:download(?: it)?(?: here)?|click here|here|link|model|helmet(?: model)?|boots?(?: model)?)$/i;

/** Turn a catalog slug into a useful human search term when the author's link text is only
 * "here" or "helmet". Release/container suffixes describe the download, not the model. */
function labelFromSlug(slug: string): string {
  const useful = slug
    .replace(/-(?:new-)?colorways?(?:-psd)?$/i, "")
    .replace(/-psd$/i, "")
    .replace(/-pack$/i, "")
    .split("-")
    .filter(Boolean);
  return useful.map((word) => {
    if (/^\d+$/.test(word)) return word;
    if (/^(?:tld|se\d+|sm\d+|v\d+|w)$/i.test(word)) return word.toUpperCase();
    if (/^[a-z]+\d+$/i.test(word)) return `${word[0].toUpperCase()}${word.slice(1)}`;
    return `${word[0].toUpperCase()}${word.slice(1).toLowerCase()}`;
  }).join(" ");
}

function usefulLinkedLabel(url: string | null, links: ListingLink[]): string | null {
  if (!url) return null;
  const text = links.find((link) => link.href === url)?.text.trim();
  if (text && !GENERIC_LINK_TEXT.test(text)) return text;
  const slug = slugFromUrl(url);
  return slug ? labelFromSlug(slug) : null;
}

/** A requirement may be followed by a WordPress paragraph/heading containing only its link. */
function standaloneLinkedUrl(block: string | undefined, links: ListingLink[]): string | null {
  if (!block) return null;
  for (const link of links) {
    const text = link.text.trim();
    const shortText = text.length <= 30 && text.split(/\s+/).length <= 4;
    if (text !== link.href && !shortText) continue;
    const remainder = block
      .split(link.href).join(" ")
      .split(text).join(" ")
      .replace(/\s+/g, " ")
      .trim();
    if (!remainder) return link.href;
  }
  return null;
}

function isGenericLabel(label: string): boolean {
  return /^(?:(?:paid\s+)?(?:helmet|boots?|rider|supporter)\s+model|helmet|boots?)$/i.test(label.trim());
}

function cleanLabel(value: string): string {
  return value
    .replace(URL_RE, " ")
    .replace(/^[\s*([{-]+|[\s*\])},.!;:-]+$/g, "")
    .replace(/^(?:p\.?s\.?\s*)?(?:this|the)\s+/i, "")
    .replace(/\b(?:is|are)\s+required\b.*$/i, "")
    .replace(/^(?:requires?|required|you\s+need|need\s+the|must\s+have)\s+/i, "")
    .replace(/\b(?:if\s+you|so\s+you|you\s+can|to\s+make|for\s+the\s+paint).*/i, "")
    .replace(/\s+/g, " ")
    .trim()
    .replace(/[.!,;:*)-]+$/g, "")
    .trim();
}

function labelFor(part: string, kind: RequiredModelKind, title: string): string {
  let label = cleanLabel(part);
  if (kind === "tyres" && /original\s+mod\s+is\s+required/i.test(part)) return "Original mod tyres";
  if (kind === "rider" && /hoodie/i.test(part)) {
    const author = part.match(/thanks\s+to\s+([a-z0-9]+)/i)?.[1]
      ?? part.match(/rider-hoodie-([a-z0-9]+)/i)?.[1];
    const readable = /^abdesigns$/i.test(author ?? "") ? "ABDesigns" : author;
    return readable ? `Hoodie model (${readable})` : "Hoodie model";
  }
  if (/if\s+you\s+would\s+like\s+(?:the\s+)?(?:helmet|boots?)\s+model/i.test(part))
    return kind === "boots" ? "boots model" : "helmet model";
  const madeFor = part.match(/made\s+for\s+the\s+(.+?)(?:\s+on\s+MXB\s+Shop|[.!]|$)/i)?.[1];
  if (madeFor) return madeFor.trim();
  label = label
    .replace(/^.*?\b(?:requires?|need(?:s)?|having)\s+(?:the\s+)?/i, "")
    .replace(/^(?:the\s+)?(?:paid\s+)?/i, "")
    .replace(/\s+that\s+you\s+(?:purchase|buy).*$/i, "")
    .replace(/\bmodel\s+by\s+/i, "model by ")
    .trim();
  if (kind === "bike" && /supporter\s+models?/i.test(part)) return "Supporter model";
  if (!label || /^(?:model|original mod)$/i.test(label)) return kind === "tyres" ? `${title} tyres` : title;
  return label.length > 90 ? label.slice(0, 90).trim() : label;
}

/**
 * Read only assertions, never ordinary mentions. Catalog descriptions are informal enough
 * that one giant regular expression becomes permissive in surprising ways; sentence-level
 * gates keep credits and feature claims out, then the small special cases below extract the
 * searchable noun phrase. Links are associated with the sentence that contains them.
 */
export function detectRequiredModels(input: {
  html: string;
  title: string;
  categories: string[];
}): RequiredModel[] {
  const parsed = htmlToListingText(input.html);
  const paragraphs = parsed.text.split(/\n+/).map((paragraph) =>
    paragraph.split(/(?<=[.!?])\s+(?=[A-Z*(])/).map((sentence) => sentence.trim()).filter(Boolean),
  ).filter((paragraph) => paragraph.length > 0);
  const out: RequiredModel[] = [];

  for (let paragraphIndex = 0; paragraphIndex < paragraphs.length; paragraphIndex++) {
    const paragraph = paragraphs[paragraphIndex];
    for (let sentenceIndex = 0; sentenceIndex < paragraph.length; sentenceIndex++) {
    const evidence = paragraph[sentenceIndex];
    if (NEGATED.test(evidence) || !TRIGGER.test(evidence)) continue;
    const originalTyres = /does(?:n't| not)\s+include\s+the\s+(?:tyres?|tires?).*original\s+mod\s+is\s+required/i.test(evidence);
    if (IGNORE.test(evidence) && !/helmet|boots?|tyres?|hoodie|model\s*swap|supporter\s+model/i.test(evidence)) continue;
    if (/original\s+mod\s+is\s+required/i.test(evidence) && !originalTyres) continue;

    // Authors often end "This helmet is required!" and put the linked "Download here" right
    // after it. Carry only within this paragraph, never across an unrelated block.
    const currentUrls = evidence.match(URL_RE) ?? [];
    const nextUrls = paragraph[sentenceIndex + 1]?.match(URL_RE) ?? [];
    const nextBlockUrl = sentenceIndex === paragraph.length - 1
      ? standaloneLinkedUrl(paragraphs[paragraphIndex + 1]?.join(" "), parsed.links)
      : null;
    const urls = currentUrls.length ? currentUrls : nextUrls.length ? nextUrls : nextBlockUrl ? [nextBlockUrl] : [];
    let parts: string[] = [evidence];
    const twoModels = evidence.match(/(.+?\b(?:SM10|helmet|model\s*swap))\s+and\s+(?:the\s+)?(.+?\b(?:Tech\s*10|Tech10|boots?)).*?models?\s+are\s+required/i);
    if (twoModels) parts = [twoModels[1], twoModels[2]];

    for (const part of parts) {
      const context = originalTyres ? `${part} tyres` : part;
      const kind = kindOf(context);
      if (kind === "other" && !/\bmodel\b/i.test(part)) continue;
      const url = urls.find((u) => kindOf(u) === kind) ?? urls[0] ?? null;
      const initialLabel = labelFor(context, kind, input.title);
      const linkedLabel = usefulLinkedLabel(url, parsed.links);
      const label = url && isGenericLabel(initialLabel) && linkedLabel ? linkedLabel : initialLabel;
      if (!label || IGNORE.test(label)) continue;
      const requirement: RequiredModel = {
        kind,
        label,
        url,
        slug: slugFromUrl(url),
        paid: /\b(?:paid|purchase|buy|shop|donat(?:e|ion))\b/i.test(evidence) || /mxbikes-shop\.com/i.test(url ?? ""),
        evidence,
      };
      const key = normalize(label);
      if (!out.some((r) => (url && r.url === url) || normalize(r.label) === key)) out.push(requirement);
      if (out.length >= 6) return out;
    }
    }
  }
  return out;
}

/** Model swaps are stored below their bike folder. Both names are useful: listings may call
 * the prerequisite by its variant alone or by the combined "bike variant" phrase. */
export function installedModelSwapNames(swaps: BikeModels[]): string[] {
  return swaps.flatMap(({ bike, variants }) => variants.flatMap(({ name }) => [name, `${bike} ${name}`]));
}

export function paidRequirementUrl(requirement: Pick<RequiredModel, "label" | "url">): string {
  return requirement.url ?? `https://mxbikes-shop.com/?s=${encodeURIComponent(requirement.label)}`;
}

export function quickInstallFailureKeys(reason: string): {
  title: "browse.needsBrowser" | "browse.serverOnly" | "browse.noDownload";
  description?: "browse.needsBrowserDesc" | "browse.serverOnlyDesc";
} {
  if (reason === "blocked") return { title: "browse.needsBrowser", description: "browse.needsBrowserDesc" };
  if (reason === "serverOnly") return { title: "browse.serverOnly", description: "browse.serverOnlyDesc" };
  return { title: "browse.noDownload" };
}

function normalize(value: string): string {
  return value.toLowerCase().replace(/[^a-z0-9]+/g, " ").trim();
}

/** Build progressively broader catalog searches from the informal names used in listings. */
export function searchQueriesFor(req: Pick<RequiredModel, "label">): string[] {
  const full = req.label.replace(/\s+/g, " ").trim();
  const stripped = full
    .replace(/\bby\s+[a-z0-9][a-z0-9 '&.-]*(?=$|\b(?:model|swap|paid)\b)/gi, " ")
    .replace(/\b[a-z0-9]+['’]s\b/gi, " ")
    .replace(/^.*?(?=\b(?:20\d{2}|[a-z]+\s*\d+[a-z0-9-]*)\b)/i, "")
    .replace(/\b(?:model|swap|paid)\b/gi, " ")
    .replace(/\s+/g, " ").trim();
  const year = stripped.match(/\b20\d{2}\b/)?.[0];
  const modelTokens = stripped.match(/\b(?=[a-z0-9-]*[a-z])(?=[a-z0-9-]*\d)[a-z0-9-]+\b/gi) ?? [];
  const yearAndModels = [year, ...modelTokens.filter((token) => token !== year)].filter(Boolean).join(" ");
  const queries = [full, stripped, yearAndModels, ...modelTokens.filter((token) => token !== year)];
  const seen = new Set<string>();
  return queries.filter((query) => {
    const key = normalize(query);
    if (!key || seen.has(key)) return false;
    seen.add(key);
    return true;
  });
}

function numbers(value: string): string[] {
  return value.toLowerCase().match(/\d+/g) ?? [];
}

function numbersAgree(a: string, b: string): boolean {
  const left = numbers(a);
  const right = numbers(b);
  if (left.length === 0 || right.length === 0) return true;
  const years = (values: string[]) => values.filter((n) => /^20\d{2}$/.test(n));
  const modelNumbers = (values: string[]) => values.filter((n) => !/^20\d{2}$/.test(n));
  const leftYears = years(left);
  const rightYears = years(right);
  if (leftYears.length && rightYears.length && !leftYears.some((n) => rightYears.includes(n))) return false;
  const leftModels = modelNumbers(left);
  const rightModels = modelNumbers(right);
  return leftModels.length === 0 || rightModels.length === 0 || leftModels.some((n) => rightModels.includes(n));
}

const MODEL_FILLER = new Set([
  "a", "an", "the", "by", "paid", "model", "swap", "helmet", "helmets", "boot", "boots",
  "bike", "bikes", "rider", "protection", "glove", "gloves", "tyre", "tyres",
  "tire", "tires", "hoodie", "supporter",
]);

/** Reduce informal requirement credits and filesystem punctuation to comparable model tokens. */
function modelTokens(value: string, requirement: boolean): Set<string> {
  let comparable = value
    .replace(/\.pkz$/i, " ")
    .replace(/([a-z])([A-Z])/g, "$1 $2");
  if (requirement) {
    comparable = comparable
      .replace(/\bby\s+[a-z0-9][a-z0-9 '&.-]*(?=$|\b(?:model|swap|paid)\b)/gi, " ")
      .replace(/\b[a-z0-9]+['’]s\b/gi, " ")
      .replace(/^.*?(?=\b(?:20\d{2}|[a-z]+\s*\d+[a-z0-9-]*)\b)/i, " ");
  }
  const raw = comparable.toLowerCase().match(/[a-z]+|\d+/g) ?? [];
  const tokens = new Set<string>();
  for (let i = 0; i < raw.length; i++) {
    let token = raw[i];
    if (/^20\d{2}$/.test(token)) token = token.slice(2);
    if (!MODEL_FILLER.has(token)) tokens.add(token);
    if (/^[a-z]+$/.test(token) && /^\d{1,2}$/.test(raw[i + 1] ?? "")) {
      tokens.add(`${token}${raw[i + 1]}`);
    }
  }
  return tokens;
}

/** Match within the model's own on-disk family. Requirement credits and filler are ignored,
 * while every remaining model token and compatible number must be present. */
export function matchInstalled(req: RequiredModel, installed: InstalledModels): string | null {
  const lists: Record<RequiredModelKind, string[]> = {
    bike: installed.bikes,
    rider: installed.riders,
    helmet: installed.helmets,
    boots: installed.boots,
    protection: installed.protection,
    gloves: installed.riders,
    tyres: installed.tyres,
    other: Object.values(installed).flat(),
  };
  const candidates = lists[req.kind];
  const exact = candidates.find((name) => normalize(name) === normalize(req.label));
  if (exact) return exact;
  const wanted = modelTokens(req.label, true);
  // A requirement made entirely from category/filler or author-credit words contains no
  // identity evidence. Do not let the vacuous "every token matches" check select a model.
  if (wanted.size === 0) return null;
  const compactLabel = req.label.replace(/[^a-z0-9]/gi, "").toLowerCase();
  let best: { name: string; extras: number } | null = null;
  for (const name of candidates) {
    if (!numbersAgree(req.label, name)) continue;
    if (compactLabel === name.replace(/[^a-z0-9]/gi, "").toLowerCase()) return name;
    const available = modelTokens(name, false);
    if (![...wanted].every((token) => available.has(token))) continue;
    const extras = [...available].filter((token) => !wanted.has(token)).length;
    if (!best || extras < best.extras) best = { name, extras };
  }
  return best?.name ?? null;
}

/** Rank search results conservatively: an exact linked slug is authoritative, otherwise a
 * result needs meaningful word overlap and compatible numbers before one-click installation
 * is offered. */
export function pickSearchResult(req: RequiredModel, results: ModSummary[]): ModSummary | null {
  if (req.slug) {
    const exact = results.find((result) => result.slug === req.slug);
    if (exact) return exact;
  }
  const query = new Set(normalize(req.label).split(" ").filter((w) => w.length > 2 && !["model", "swap", "paid"].includes(w)));
  let best: { result: ModSummary; score: number } | null = null;
  for (const result of results) {
    if (!numbersAgree(req.label, result.title)) continue;
    const words = new Set(normalize(result.title).split(" "));
    let shared = 0;
    for (const word of query) if (words.has(word)) shared++;
    const requiredYear = req.label.match(/\b20\d{2}\b/)?.[0];
    const hasRequiredYear = requiredYear ? new RegExp(`\\b${requiredYear}\\b`).test(result.title) : false;
    const packPenalty = /\b(?:psd|paint|liver(?:y|ies)|colorways?)\b/i.test(result.title) ? 0.08 : 0;
    const score = (query.size ? shared / query.size : 0) + (hasRequiredYear ? 0.12 : 0) - packPenalty;
    if (shared > 0 && score >= 0.4 && (!best || score > best.score)) best = { result, score };
  }
  return best?.result ?? null;
}

const BIKES = MOD_TYPES.find((type) => type.id === "bikes")!;
const RIDER = MOD_TYPES.find((type) => type.id === "rider")!;

export function searchCategoryFor(kind: RequiredModelKind): number {
  switch (kind) {
    case "bike": return 29;
    case "rider": return 30;
    case "helmet": return 313;
    case "boots": return 343;
    case "protection": return 36;
    case "gloves": return 32;
    case "tyres": return 29;
    default: return 0;
  }
}

/** Installation routing is broader than search filtering: all worn models land through the
 * rider resolver, while bikes and tyres use the bikes tree. */
export function modTypeFor(kind: RequiredModelKind): ModType {
  return kind === "bike" || kind === "tyres" ? BIKES : RIDER;
}

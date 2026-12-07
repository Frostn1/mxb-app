import { describe, expect, test } from "bun:test";
import { readdir, readFile } from "node:fs/promises";
import { join } from "node:path";
import type { ModSummary } from "@frost/shared/types";
import {
  detectRequiredModels,
  htmlToListingText,
  installedModelSwapNames,
  matchInstalled,
  pickSearchResult,
  paidRequirementUrl,
  quickInstallFailureKeys,
  searchQueriesFor,
  type RequiredModel,
} from "../src/lib/requiredModels";

const FIXTURES = join(import.meta.dir, "fixtures", "required-models");

async function detected(file: string) {
  const html = await readFile(join(FIXTURES, `${file}.html`), "utf8");
  const title = html.match(/<!--\s*title:\s*(.*?)\s*-->/i)?.[1] ?? file;
  return detectRequiredModels({ html, title, categories: [] });
}

describe("required-model listing text", () => {
  test("decodes entities without a DOM and retains links", () => {
    const parsed = htmlToListingText('<p>Eyezaya&#8217;s <a href="https://mxb-mods.com/a/">model</a></p>');
    expect(parsed.text).toContain("Eyezaya's model https://mxb-mods.com/a/");
    expect(parsed.links).toEqual([{ href: "https://mxb-mods.com/a/", text: "model" }]);
  });

  test("all synthetic source fixtures have an explicit expectation", async () => {
    const files = (await readdir(FIXTURES)).filter((file) => file.endsWith(".html"));
    expect(files.length).toBe(18);
  });
});

describe("required-model detection", () => {
  const cases: Array<[string, Array<[RequiredModel["kind"], string]>]> = [
    ["kawasaki-kx-2027", [["bike", "Eyezaya's model swap"]]],
    ["94-crf-style", [["bike", "CRF RS12 Model Swap"]]],
    ["astars-supertech", [["helmet", "Stu's 2022 SM10"], ["boots", "TCrain Tech10"]]],
    ["blitz-co-bell-moto-10", [["helmet", "2022 Bell Moto 10"]]],
    ["crusty-demon", [["helmet", "TLD SE5 Helmet W Oakley Airbrakes"], ["boots", "2015 Tech10 V2"]]],
    ["bud-racing-venum", []],
    ["grymm-cyber", [["tyres", "Dunlop Supermoto tyres"]]],
    ["levi-kitchen", [["helmet", "helmet model by LC creations"]]],
    ["rival-ink-vintage-2021-kxf", [["bike", "2021 KXF model swap"]]],
    ["36-production-merch", [["rider", "Hoodie model (ABDesigns)"]]],
    ["2026-hrc-redbud", []],
    ["mxb-damage-plugin", []],
    ["mx-casale", []],
    ["rockstar-energy-yamaha-pack", [["bike", "Supporter model"]]],
    ["a-minecraft-vespa", [["tyres", "Original mod tyres"]]],
    ["2025-26-kawasaki-byd-chiz", [["bike", "Eyezaya's OEM Modelswap"]]],
    ["tm-cup-legends", []],
    ["2026-mxon-a-boot-pack", [["boots", "A Boot"]]],
  ];

  for (const [file, expected] of cases) {
    test(file, async () => {
      const rows = await detected(file);
      expect(rows.map((row) => [row.kind, row.label])).toEqual(expected);
    });
  }

  test("keeps catalog slug and identifies paid links", async () => {
    const blitz = await detected("blitz-co-bell-moto-10");
    expect(blitz[0].slug).toBe("2022-bell-moto-10-pack");
    const crusty = await detected("crusty-demon");
    expect(crusty[0].slug).toBe("tld-se5-helmet-w-oakley-airbrakes");
    expect((await detected("kawasaki-kx-2027"))[0]).toMatchObject({
      url: "https://mxbikes-shop.com/downloads/2024-kx-450/",
      paid: true,
    });
    expect((await detected("levi-kitchen"))[0].paid).toBe(true);
    expect((await detected("36-production-merch"))[0].paid).toBe(true);
  });

  test("does not carry a link from a next paragraph containing other prose", () => {
    const rows = detectRequiredModels({
      html: '<p>This helmet model is required!</p><p>Another option: <a href="https://mxb-mods.com/wrong-helmet/">Download here</a></p>',
      title: "Paint", categories: [],
    });
    expect(rows[0]).toMatchObject({ label: "helmet model", url: null, slug: null });
  });
});

const emptyInstalled = {
  bikes: [], helmets: [], boots: [], protection: [], riders: [], tyres: [],
};

describe("installed and catalog matching", () => {
  const req = (label: string): RequiredModel => ({
    kind: "boots", label, url: null, slug: null, paid: false, evidence: label,
  });
  test("matches a spelling variant", () => {
    expect(matchInstalled(req("TCrain Tech10 boots"), { ...emptyInstalled, boots: ["tcrain_tech_10"] })).toBe("tcrain_tech_10");
  });
  test("matches installed CamelCase names", () => {
    expect(matchInstalled(req("TCrain Tech10"), { ...emptyInstalled, boots: ["TCrainTech10"] })).toBe("TCrainTech10");
    expect(matchInstalled(req("TCrain Tech10"), { ...emptyInstalled, boots: ["TCrainTech7"] })).toBeNull();
  });
  test("misses an unrelated model", () => {
    expect(matchInstalled(req("Tech10 boots"), { ...emptyInstalled, boots: ["Gaerne SG12"] })).toBeNull();
  });
  test("never crosses model numbers", () => {
    expect(matchInstalled(req("Tech10 boots"), { ...emptyInstalled, boots: ["Tech7 boots"] })).toBeNull();
  });
  test("does not match vague labels without identifying core tokens", () => {
    const helmets = ["2022 Bell Moto 10", "2022_Astars_SM10-Oakley"];
    expect(matchInstalled(
      { ...req("helmet model by LC creations"), kind: "helmet" },
      { ...emptyInstalled, helmets },
    )).toBeNull();
    expect(matchInstalled(
      { ...req("Eyezaya's model swap"), kind: "bike" },
      { ...emptyInstalled, bikes: ["KTM 450 SXF 2024"] },
    )).toBeNull();
    expect(matchInstalled(
      { ...req("Supporter model"), kind: "bike" },
      { ...emptyInstalled, bikes: ["KTM 450 SXF 2024"] },
    )).toBeNull();
  });
  test("accepts an exact remembered picked title", () => {
    expect(matchInstalled(
      { ...req("KTM 450 SXF 2024"), kind: "bike" },
      { ...emptyInstalled, bikes: ["KTM 450 SXF 2024"] },
    )).toBe("KTM 450 SXF 2024");
  });

  const summary = (slug: string, title: string): ModSummary => ({
    id: 1, slug, title, link: "", date: "", image: null, categoryId: 313, author: null,
  });
  test("prefers the linked slug", () => {
    const requirement = { ...req("Bell Moto 10 helmet"), kind: "helmet" as const, slug: "right" };
    expect(pickSearchResult(requirement, [summary("near", "Bell Moto 10"), summary("right", "Something else")])?.slug).toBe("right");
  });
  test("uses overlap but observes the number guard", () => {
    expect(pickSearchResult(req("Tech10 boots"), [summary("seven", "Tech 7 boots"), summary("ten", "TCrain Tech10 boot model")])?.slug).toBe("ten");
  });
  test("matches model requirements by core tokens and guards years and model numbers", () => {
    const helmet = (label: string): RequiredModel => ({ ...req(label), kind: "helmet" });
    expect(matchInstalled(helmet("Stu's 2022 SM10"), { ...emptyInstalled, helmets: ["2022_Astars_SM10-Oakley"] }))
      .toBe("2022_Astars_SM10-Oakley");
    expect(matchInstalled(req("TCrain Tech10"), { ...emptyInstalled, boots: ["2015 Tech10 V2"] })).toBe("2015 Tech10 V2");
    expect(matchInstalled(helmet("2022 Bell Moto 10"), { ...emptyInstalled, helmets: ["2022 Bell Moto 10"] }))
      .toBe("2022 Bell Moto 10");
    expect(matchInstalled(req("TCrain Tech10"), { ...emptyInstalled, boots: ["Tech 7 boots", "tech7"] })).toBeNull();
    expect(matchInstalled({ ...req("2021 KXF model swap"), kind: "bike" }, { ...emptyInstalled, bikes: ["2023 KXF"] })).toBeNull();
    expect(matchInstalled(helmet("Stu's 2022 SM10"), { ...emptyInstalled, helmets: ["2021 Alpinestars SM10"] })).toBeNull();
    expect(matchInstalled(req("Tech 10"), { ...emptyInstalled, boots: ["Tech10"] })).toBe("Tech10");
  });
  test("builds broader model searches without credits", () => {
    expect(searchQueriesFor(req("Stu's 2022 SM10 model paid"))).toEqual([
      "Stu's 2022 SM10 model paid", "2022 SM10", "SM10",
    ]);
    expect(searchQueriesFor(req("TCrain Tech10"))).toEqual(["TCrain Tech10", "Tech10"]);
    expect(searchQueriesFor(req("helmet model by LC creations"))).toEqual([
      "helmet model by LC creations", "helmet",
    ]);
  });
  test("prefers the requested year and slightly penalizes paint packs", () => {
    const requirement = { ...req("Stu's 2022 SM10"), kind: "helmet" as const };
    const results = [
      summary("old", "2021 Alpinestars SM10 Premium"),
      summary("paint", "SM10 paint PSD"),
      summary("right", "2022 Astars SM10 Oakley Airbrakes"),
      summary("other", "2022 Astars SM10 Scott & Spy Goggles"),
    ];
    expect(pickSearchResult(requirement, results)?.slug).toBe("right");
    expect(pickSearchResult(req("TCrain Tech10"), [
      summary("pack", "2015 Tech10 V2 + New colorways + PSD"),
      summary("model", "TCrain Tech10 boots"),
    ])?.slug).toBe("model");
  });

  test("includes model-swap variants alone and with their bike", () => {
    expect(installedModelSwapNames([{
      bike: "2021 KXF", active: "Eyezaya", variants: [
        { name: "Eyezaya", active: true, valid: true, empty: false, fileCount: 1, paints: [] },
      ],
    }])).toEqual(["Eyezaya", "2021 KXF Eyezaya"]);
  });

  test("paid requirements without a link search the store", () => {
    expect(paidRequirementUrl({ label: "LC helmet model", url: null }))
      .toBe("https://mxbikes-shop.com/?s=LC%20helmet%20model");
    expect(paidRequirementUrl({ label: "ignored", url: "https://store.example/model" }))
      .toBe("https://store.example/model");
  });

  test("maps every resolver rejection to the existing browse error copy", () => {
    expect(quickInstallFailureKeys("blocked")).toEqual({
      title: "browse.needsBrowser", description: "browse.needsBrowserDesc",
    });
    expect(quickInstallFailureKeys("serverOnly")).toEqual({
      title: "browse.serverOnly", description: "browse.serverOnlyDesc",
    });
    expect(quickInstallFailureKeys("noDownload")).toEqual({ title: "browse.noDownload" });
  });
});

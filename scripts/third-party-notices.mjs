// THIRD-PARTY-NOTICES.txt for an app: every Rust crate and npm package its release ships, with
// its version, licence and the licence texts the package itself carries.
//
//   bun scripts/third-party-notices.mjs                 MXB App (apps/manager)
//   bun scripts/third-party-notices.mjs --app <dir> --crate <cargo package name>
//
// Rust: `cargo metadata` for Windows x64, normal dependencies only (build and dev dependencies
// are not in the exe), walked from the app's crate. npm: the app's `dependencies`, walked through
// node_modules (devDependencies are build tools, not shipped). Our own workspace crates and
// packages are left out. Identical licence texts are printed once, with every package that uses
// them listed above. Run it after changing dependencies; the file is bundled by tauri.conf.json.
import { execFileSync } from "node:child_process";
import { existsSync, readFileSync, readdirSync, writeFileSync, statSync, realpathSync } from "node:fs";
import { createHash } from "node:crypto";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const arg = (name, fallback) => {
  const i = process.argv.indexOf(name);
  return i > 0 ? process.argv[i + 1] : fallback;
};
const appDir = arg("--app", "apps/manager");
const crateName = arg("--crate", "mxb-app");
const product = arg("--product", "MXB App");

const LICENSE_FILE = /^(licen[cs]e|copying|notice|unlicense|copyright)([-._].*)?$/i;
const norm = (t) => t.replace(/\r\n/g, "\n").trim();

function licenceTexts(dir) {
  if (!dir || !existsSync(dir)) return [];
  return readdirSync(dir)
    .filter((f) => LICENSE_FILE.test(f) && statSync(join(dir, f)).isFile())
    .sort()
    .map((f) => norm(readFileSync(join(dir, f), "utf8")))
    .filter((t) => t.length > 0);
}

// ---- Rust ----
const meta = JSON.parse(
  execFileSync(
    "cargo",
    ["metadata", "--format-version", "1", "--locked", "--filter-platform", "x86_64-pc-windows-msvc"],
    { cwd: root, maxBuffer: 1 << 30, encoding: "utf8" },
  ),
);
const members = new Set(meta.workspace_members);
const byId = new Map(meta.packages.map((p) => [p.id, p]));
const nodes = new Map(meta.resolve.nodes.map((n) => [n.id, n]));
const start = meta.packages.find((p) => p.name === crateName && members.has(p.id));
if (!start) throw new Error(`no workspace crate named ${crateName}`);
const seen = new Set();
const queue = [start.id];
while (queue.length) {
  const id = queue.pop();
  if (seen.has(id)) continue;
  seen.add(id);
  for (const dep of nodes.get(id)?.deps ?? []) {
    if (dep.dep_kinds.some((k) => k.kind === null)) queue.push(dep.pkg);
  }
}
// Ours: workspace members and path crates, except third-party code vendored under vendor/.
const vendored = (p) => /[\\/]vendor[\\/]/.test(p.manifest_path);
const rust = [...seen]
  .map((id) => byId.get(id))
  .filter((p) => vendored(p) || (!members.has(p.id) && p.source !== null))
  .map((p) => ({
    name: p.name,
    version: p.version,
    license: p.license ?? (p.license_file ? `see ${p.license_file}` : "unknown"),
    url: p.repository ?? p.homepage ?? `https://crates.io/crates/${p.name}`,
    texts: licenceTexts(dirname(p.manifest_path)),
  }));

// ---- npm ----
const pkgJson = (dir) => JSON.parse(readFileSync(join(dir, "package.json"), "utf8"));
function findModule(name, fromDir) {
  for (let d = fromDir; ; d = dirname(d)) {
    const c = join(d, "node_modules", name);
    if (existsSync(join(c, "package.json"))) return c;
    if (dirname(d) === d) return null;
  }
}
const npm = new Map();
const appPkg = pkgJson(join(root, appDir));
const npmQueue = Object.keys(appPkg.dependencies ?? {}).map((n) => [n, join(root, appDir)]);
while (npmQueue.length) {
  const [name, from] = npmQueue.pop();
  const dir = findModule(name, from);
  if (!dir) continue;
  const p = pkgJson(dir);
  const key = `${p.name}@${p.version}`;
  if (npm.has(key)) continue;
  // A workspace package (ours) is a link out of node_modules; a real dependency lives inside it.
  const workspace = !/[\\/]node_modules[\\/]/.test(realpathSync(dir));
  if (!workspace) {
    const license = typeof p.license === "string" ? p.license : (p.license?.type ?? ((p.licenses ?? []).map((l) => l.type).join(" OR ") || "unknown"));
    const repo = typeof p.repository === "string" ? p.repository : p.repository?.url;
    npm.set(key, {
      name: p.name,
      version: p.version,
      license,
      url: (repo ?? p.homepage ?? `https://www.npmjs.com/package/${p.name}`).replace(/^git\+/, ""),
      texts: licenceTexts(dir),
    });
  } else {
    npm.set(key, null);
  }
  for (const dep of Object.keys({ ...(p.dependencies ?? {}), ...(p.optionalDependencies ?? {}) })) npmQueue.push([dep, dir]);
}

// ---- write ----
const all = [
  ...rust.map((p) => ({ ...p, kind: "Rust crate" })),
  ...[...npm.values()].filter(Boolean).map((p) => ({ ...p, kind: "npm package" })),
].sort((a, b) => a.name.localeCompare(b.name) || a.version.localeCompare(b.version));

const texts = new Map(); // hash -> { text, users[] }
for (const p of all) {
  p.refs = [];
  for (const t of p.texts) {
    const h = createHash("sha256").update(t).digest("hex").slice(0, 10);
    if (!texts.has(h)) texts.set(h, { text: t, users: [] });
    texts.get(h).users.push(`${p.name} ${p.version}`);
    p.refs.push(h);
  }
}

let out = `THIRD-PARTY NOTICES FOR ${product.toUpperCase()}\n\n`;
out += `${product} includes the open-source software listed below. Each part is used under its own licence, shown here; those licences, not the ${product} End User License Agreement, govern that part.\n`;
out += `${all.length} packages: ${rust.length} Rust crates and ${all.length - rust.length} npm packages. Made by scripts/third-party-notices.mjs.\n\n`;
out += "=".repeat(78) + "\nPACKAGES\n" + "=".repeat(78) + "\n\n";
for (const p of all) {
  out += `${p.name} ${p.version} (${p.kind})\n  Licence: ${p.license}\n  Source: ${p.url}\n`;
  out += p.refs.length ? `  Licence text: ${p.refs.map((r) => `[${r}]`).join(" ")}\n\n` : `  Licence text: the standard text of the licence named above\n\n`;
}
out += "=".repeat(78) + "\nLICENCE TEXTS\n" + "=".repeat(78) + "\n";
for (const [h, { text, users }] of texts) {
  out += `\n[${h}] used by: ${users.join(", ")}\n${"-".repeat(78)}\n${text}\n`;
}
const target = join(root, appDir, "src-tauri", "legal", "THIRD-PARTY-NOTICES.txt");
writeFileSync(target, out);
console.log(`wrote ${target}: ${all.length} packages, ${texts.size} distinct licence texts`);

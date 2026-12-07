"""Cut the public mxb-sdk repo (Frostn1/mxb-sdk) out of the private monorepo, as a snapshot.

Usage:
    python -I scripts/sdk-split/sdk_split.py <out-dir>          # write the tree, then scan it
    python -I scripts/sdk-split/sdk_split.py --list             # print what would be copied

Unlike scripts/public-split/split.py (which rewrites history for the MXB App repo), this copies
the current tree only. Each sync is one commit in the public repo, so nothing that was ever
private in an older commit can surface there.

Three gates, in order, and the script fails closed at each:
  1. ALLOW: only paths under the prefixes below are copied. Everything else is never read.
  2. DENY: a copied path or file whose text matches a denied pattern stops the split. The
     patterns cover keys and tokens, the private formats and services, and the private
     FrostMod hook library. A match that is genuinely fine needs an entry in EXCEPTIONS with
     the reason, so every exception is reviewed in a diff.
  3. DEPENDENCIES: a Cargo path dependency or a package.json dependency that points outside
     the copied set stops the split; one that points inside it gets a version, which
     crates.io and npm need.
The public repo runs the same scan (scripts/leak_check.py in the overlay) on every push.
"""
import json
import os
import re
import shutil
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
OVERLAY = os.path.join(HERE, "overlay")

# The public packages, and nothing else. Paths stay the same in the public repo, so the
# docs' relative links keep working.
ALLOW = (
    "crates/content/",          # mxb-content: headless readers mxb-core builds on
    "crates/mxb-core/",
    "crates/mxb-game/",
    "crates/mxb-extensions/",
    "crates/mxb-plugins/",
    "crates/mxb-mcp/",
    "crates/mxb-sdk/",
    "packages/mxb-core/",
    "packages/mxb-game/",
    "packages/mxb-extensions/",
    "packages/mxb-plugins/",
    "packages/mxb-mcp/",
    "packages/mxb-sdk/",
    "docs/sdk/",
    "schema/",
    "scripts/gamesdk/",
    "extensions/samples/lap-timer/",
)
# Licence texts (MIT OR Apache-2.0) from the overlay, copied into every crate and package too.
LICENSE_FILES = ("LICENSE-MIT", "LICENSE-APACHE")
SKIP_PARTS = {"target", "node_modules", "dist", ".turbo"}

# Path fragments that must never be copied, even under an allowed prefix.
DENY_PATHS = (
    "mxbsecure", "secure", "sidecar", "keylease", "antidebug", "track-protocol", "hooklib",
    "hookhost", "frostmod_hooks", "frostmod-hooks", ".pem", ".key", ".env", "id_rsa",
)

# Text that must never appear in a copied file.
DENY_TEXT = [
    (r"-----BEGIN [A-Z ]*PRIVATE KEY-----", "a private key"),
    (r"\bgh[pousr]_[A-Za-z0-9]{30,}", "a GitHub token"),
    (r"\bgithub_pat_[A-Za-z0-9_]{30,}", "a GitHub token"),
    (r"\bnpm_[A-Za-z0-9]{30,}", "an npm token"),
    (r"\bcio[A-Za-z0-9]{30,}", "a crates.io token"),
    (r"\bsk-(ant|proj|live|test)[A-Za-z0-9_-]{16,}", "an API key"),
    (r"\bAKIA[0-9A-Z]{16}\b", "an AWS key"),
    (r"\bxox[abpr]-[A-Za-z0-9-]{10,}", "a Slack token"),
    (r"(?i)mxbsecure", "the private mxbsecure service"),
    (r"(?i)\bsecuresource\b|\bkeylease\b|\bantidebug\b", "a private module"),
    (r"\bKCOL\b|\b3KCL\b", "a private lock format"),
    (r"(?i)\bsidecar\b", "the private sidecar"),
    (r"(?i)frostmod[-_ ]?hooks|\bfmh_entry\b|FMH_ABI", "the private hook library"),
    (r"(?i)track[- ]protocol|track program", "the private track generator"),
    (r"(?i)frostmod-private|mxbapp-private|mxb-apps-private", "a private repo"),
    (r"(?i)\b[a-z0-9.-]+\.workers\.dev\b", "an internal worker URL"),
    (r"(?i)control[- ]plane", "the private control plane"),
    (r"\b(?:10|192\.168|172\.(?:1[6-9]|2\d|3[01]))\.\d{1,3}\.\d{1,3}(?:\.\d{1,3})?\b", "a private address"),
]

# (path, pattern description) -> why it is fine. Keep this short and specific.
EXCEPTIONS = {
}

TEXT_EXT = {
    ".rs", ".toml", ".ts", ".tsx", ".js", ".mjs", ".cjs", ".json", ".md", ".html", ".css",
    ".py", ".yml", ".yaml", ".txt", ".lock", ".d.ts", "",
}


def tracked_files():
    out = subprocess.run(["git", "-C", ROOT, "ls-files", "-z"], check=True, capture_output=True).stdout
    return [p for p in out.decode("utf-8").split("\0") if p]


def allowed(path):
    if not path.startswith(ALLOW):
        return False
    return not (set(path.split("/")) & SKIP_PARTS)


def denied_path(path):
    low = path.lower()
    return [d for d in DENY_PATHS if d in low]


def scan_text(path, text):
    hits = []
    for pattern, what in DENY_TEXT:
        for m in re.finditer(pattern, text):
            if (path, what) in EXCEPTIONS:
                continue
            line = text.count("\n", 0, m.start()) + 1
            hits.append(f"{path}:{line}: {what} ({m.group(0)[:40]!r})")
    return hits


def is_text(path):
    _, ext = os.path.splitext(path)
    return ext.lower() in TEXT_EXT


def crate_dirs(files):
    return {os.path.dirname(p) for p in files if p.endswith("/Cargo.toml")}


def fix_cargo(path, text, copied_crates):
    """Give in-tree path dependencies a version; refuse ones that leave the copied set."""
    problems = []
    base = os.path.dirname(path)

    def repl(m):
        dep_path = m.group("path")
        target = os.path.normpath(os.path.join(base, dep_path)).replace("\\", "/")
        if target not in copied_crates:
            problems.append(f"{path}: depends on {target}, which is not public")
            return m.group(0)
        with open(os.path.join(ROOT, target, "Cargo.toml"), encoding="utf-8") as f:
            ver = re.search(r'^version\s*=\s*"([^"]+)"', f.read(), re.M)
        if not ver:
            problems.append(f"{target}/Cargo.toml has no version")
            return m.group(0)
        body = m.group(0)
        if "version" in body:
            return body
        return body.replace(f'path = "{dep_path}"', f'path = "{dep_path}", version = "{ver.group(1)}"')

    text = re.sub(r'\{[^{}\n]*path\s*=\s*"(?P<path>[^"]+)"[^{}\n]*\}', repl, text)
    # Public crates are published: drop the monorepo's `publish = false`.
    text = re.sub(r'^publish\s*=\s*false\s*\n', "", text, flags=re.M)
    return text, problems


def fix_package_json(path, text, copied_packages):
    """Workspace deps between @mxb packages are fine; anything internal is not."""
    problems = []
    data = json.loads(text)
    for field in ("dependencies", "peerDependencies", "optionalDependencies"):
        for name, spec in (data.get(field) or {}).items():
            if name.startswith("@frost/") or "file:" in str(spec) or "link:" in str(spec):
                problems.append(f"{path}: {field} {name}@{spec} points into the private monorepo")
            if name.startswith("@mxb/") and name not in copied_packages:
                problems.append(f"{path}: {field} {name} is not a public package")
    data.pop("private", None)
    # Each package ships its licence texts (copied next to it in main).
    files = data.get("files")
    if isinstance(files, list):
        for extra in LICENSE_FILES:
            if extra not in files:
                files.append(extra)
    return json.dumps(data, indent=2) + "\n", problems


def main():
    args = sys.argv[1:]
    # Tracked and still on disk: a file deleted in the working tree is not part of this cut.
    files = [p for p in tracked_files() if allowed(p) and os.path.isfile(os.path.join(ROOT, p))]
    if args[:1] == ["--list"]:
        print("\n".join(files))
        return 0
    if len(args) != 1:
        print(__doc__)
        return 2
    out = os.path.abspath(args[0])
    if os.path.exists(out) and os.listdir(out):
        print(f"{out} is not empty; refusing to write into it")
        return 2

    problems = []
    for p in files:
        for d in denied_path(p):
            problems.append(f"{p}: denied path fragment {d!r}")
    copied_crates = crate_dirs(files)
    copied_packages = set()
    for p in files:
        if p.startswith("packages/") and p.endswith("/package.json") and p.count("/") == 2:
            with open(os.path.join(ROOT, p), encoding="utf-8") as f:
                copied_packages.add(json.load(f).get("name", ""))

    written = []
    for p in files:
        src = os.path.join(ROOT, p)
        dst = os.path.join(out, p)
        os.makedirs(os.path.dirname(dst), exist_ok=True)
        if not is_text(p):
            shutil.copyfile(src, dst)
            written.append(p)
            continue
        with open(src, encoding="utf-8", newline="") as f:
            text = f.read()
        if p.endswith("/Cargo.toml"):
            text, more = fix_cargo(p, text, copied_crates)
            problems += more
        elif p.startswith("packages/") and p.endswith("/package.json"):
            text, more = fix_package_json(p, text, copied_packages)
            problems += more
        problems += scan_text(p, text)
        with open(dst, "w", encoding="utf-8", newline="") as f:
            f.write(text)
        written.append(p)

    # The public repo's own root files.
    for base, _, names in os.walk(OVERLAY):
        for n in names:
            src = os.path.join(base, n)
            rel = os.path.relpath(src, OVERLAY).replace("\\", "/")
            dst = os.path.join(out, rel)
            os.makedirs(os.path.dirname(dst), exist_ok=True)
            with open(src, encoding="utf-8", newline="") as f:
                text = f.read()
            if rel != "scripts/leak_check.py":
                problems += scan_text(rel, text)
            with open(dst, "w", encoding="utf-8", newline="") as f:
                f.write(text)
            written.append(rel)

    # Every crate and npm package carries the licence texts itself, so a published
    # .crate or tarball has them too.
    pkg_dirs = {os.path.dirname(p) for p in files
                if p.startswith("packages/") and p.endswith("/package.json") and p.count("/") == 2}
    for d in sorted(copied_crates | pkg_dirs):
        for name in LICENSE_FILES:
            shutil.copyfile(os.path.join(OVERLAY, name), os.path.join(out, d, name))
            written.append(f"{d}/{name}")

    if problems:
        print("REFUSED: the split would publish something it must not:")
        for p in problems:
            print("  " + p)
        return 1
    print(f"ok: {len(written)} files in {out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())

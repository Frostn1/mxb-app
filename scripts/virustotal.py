"""Scan a published release's files on VirusTotal and add the scan links to its notes.

Usage:
    python -I scripts/virustotal.py --repo Frostn1/mxb-app --tag v0.20.36 [--dry-run]
    python -I scripts/virustotal.py --repo ... --tag ... --files a.exe b.dll   (local files)

Run by release.yml after a release is published. Every shipped Windows binary and installer
on the release (.exe, .dll, .msi, .dmg, .AppImage, .deb, .rpm) is downloaded and uploaded to
VirusTotal through its API (v3); the script waits for each analysis and then writes a
"VirusTotal" section into the release notes: one row per file with its detections and a link
to its report. A re-run replaces that section instead of adding a second one. --dry-run
prints the section instead of editing the release.

VT_API_KEY is the VirusTotal API key. Without it the scan is skipped with a warning and
nothing fails. The free (public) API allows 4 requests a minute, so requests are spaced 15 s
apart (VT_MIN_INTERVAL overrides that, for a paid key or a test). A file VirusTotal already
knows is not uploaded again: its existing report is used. The release is already public when
this runs, so trouble with VirusTotal is a warning; only a scan where no file at all could be
checked fails the job.

GH_TOKEN is used by `gh` to read and edit the release. VT_API_BASE overrides the API address
(for a test against a local stand-in).
"""
import argparse
import hashlib
import json
import os
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.request
import uuid

SHIPPED = (".exe", ".dll", ".msi", ".dmg", ".appimage", ".deb", ".rpm")
API = os.environ.get("VT_API_BASE", "https://www.virustotal.com/api/v3").rstrip("/")
GUI = "https://www.virustotal.com/gui/file/"
# Files up to 32 MB go straight to /files; bigger ones to an upload URL (up to 650 MB).
DIRECT_LIMIT = 32 * 1024 * 1024
START, END = "<!-- virustotal:start -->", "<!-- virustotal:end -->"


def warn(msg):
    print(f"::warning::{msg}", flush=True)


class VT:
    def __init__(self, key, min_interval):
        self.key, self.min_interval, self.last = key, min_interval, 0.0

    def call(self, method, url, body=None, headers=None, tries=4):
        if not url.startswith("http"):
            url = API + url
        for attempt in range(tries):
            wait = self.last + self.min_interval - time.monotonic()
            if wait > 0:
                time.sleep(wait)
            self.last = time.monotonic()
            req = urllib.request.Request(url, data=body, method=method,
                                         headers={"x-apikey": self.key, "accept": "application/json",
                                                  **(headers or {})})
            try:
                with urllib.request.urlopen(req, timeout=600) as r:
                    return json.load(r)
            except urllib.error.HTTPError as e:
                if e.code == 404:
                    return None
                # Over the per-minute quota: wait a minute and try again.
                if e.code == 429 and attempt + 1 < tries:
                    print("VirusTotal quota reached; waiting 60 s")
                    time.sleep(60)
                    continue
                detail = e.read().decode("utf-8", "replace")[:300]
                raise RuntimeError(f"{method} {url.replace(API, '')}: HTTP {e.code} {detail}") from None
        raise RuntimeError(f"{method} {url}: still over quota after {tries} tries")

    def upload(self, path):
        name = os.path.basename(path)
        with open(path, "rb") as f:
            data = f.read()
        url = "/files"
        if len(data) > DIRECT_LIMIT:
            url = self.call("GET", "/files/upload_url")["data"]
        boundary = uuid.uuid4().hex
        body = (f'--{boundary}\r\nContent-Disposition: form-data; name="file"; filename="{name}"\r\n'
                f"Content-Type: application/octet-stream\r\n\r\n").encode() + data + \
            f"\r\n--{boundary}--\r\n".encode()
        res = self.call("POST", url, body, {"content-type": f"multipart/form-data; boundary={boundary}"})
        return res["data"]["id"]


def sha256(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def detections(stats):
    flagged = stats.get("malicious", 0)
    engines = sum(stats.get(k, 0) for k in ("malicious", "suspicious", "undetected", "harmless"))
    suspicious = stats.get("suspicious", 0)
    text = f"{flagged} / {engines}"
    return text + (f" ({suspicious} suspicious)" if suspicious else "")


def gh(*args):
    return subprocess.run(["gh", *args], check=True, capture_output=True, text=True,
                          encoding="utf-8").stdout


def download(repo, tag, folder):
    assets = json.loads(gh("release", "view", tag, "-R", repo, "--json", "assets"))["assets"]
    names = sorted(a["name"].strip() for a in assets if a["name"].strip().lower().endswith(SHIPPED))
    for n in names:
        gh("release", "download", tag, "-R", repo, "-p", n, "-D", folder, "--clobber")
    return [os.path.join(folder, n) for n in names]


def scan(vt, files, deadline_s):
    rows, pending = {}, {}
    for path in files:
        name, digest = os.path.basename(path), sha256(path)
        rows[name] = {"sha256": digest, "result": "not checked"}
        try:
            known = vt.call("GET", f"/files/{digest}")
            stats = known and known["data"]["attributes"].get("last_analysis_stats")
            if stats and known["data"]["attributes"].get("last_analysis_date"):
                print(f"{name}: already on VirusTotal, {detections(stats)}")
                rows[name]["result"] = detections(stats)
                continue
            print(f"{name}: uploading ({os.path.getsize(path) // 1024} KB)")
            pending[name] = vt.upload(path)
        except Exception as e:  # noqa: BLE001 - one file's trouble must not stop the others
            warn(f"VirusTotal: {name}: {e}")
            rows[name]["result"] = "upload failed"
    end = time.monotonic() + deadline_s
    while pending and time.monotonic() < end:
        for name, analysis in list(pending.items()):
            try:
                a = vt.call("GET", f"/analyses/{analysis}")["data"]["attributes"]
            except Exception as e:  # noqa: BLE001
                warn(f"VirusTotal: {name}: {e}")
                continue
            if a.get("status") == "completed":
                rows[name]["result"] = detections(a.get("stats", {}))
                print(f"{name}: {rows[name]['result']}")
                del pending[name]
    for name in pending:
        warn(f"VirusTotal: {name}: analysis not finished after {deadline_s} s; the link shows it when done")
        rows[name]["result"] = "still analysing"
    return rows


def section(rows):
    lines = [START, "## VirusTotal", "",
             f"Every file on this release was uploaded to VirusTotal after it was published "
             f"({time.strftime('%Y-%m-%d', time.gmtime())}). Detections are engines that flagged "
             f"the file out of those that scanned it, at that time; the report shows the current count.",
             "", "| File | Detections | Report |", "| --- | --- | --- |"]
    for name, r in rows.items():
        lines.append(f"| `{name}` | {r['result']} | [VirusTotal]({GUI}{r['sha256']}) |")
    lines.append(END)
    return "\n".join(lines)


def with_section(body, block):
    body = body.replace("\r\n", "\n")
    if START in body and END in body:
        head, rest = body.split(START, 1)
        return head + block + rest.split(END, 1)[1]
    return body.rstrip("\n") + "\n\n" + block + "\n"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--repo", required=True)
    ap.add_argument("--tag", required=True)
    ap.add_argument("--files", nargs="*", help="scan these local files instead of the release's")
    ap.add_argument("--dry-run", action="store_true", help="print the notes section, don't edit the release")
    ap.add_argument("--deadline", type=int, default=1800, help="seconds to wait for the analyses")
    args = ap.parse_args()

    key = os.environ.get("VT_API_KEY", "").strip()
    if not key:
        warn("VT_API_KEY is not set: the VirusTotal scan is skipped and the release notes get no "
             "scan links. Add a VirusTotal API key as the VT_API_KEY repository secret to turn it on.")
        return 0
    vt = VT(key, float(os.environ.get("VT_MIN_INTERVAL", "15.5")))

    with tempfile.TemporaryDirectory() as folder:
        files = args.files if args.files is not None else download(args.repo, args.tag, folder)
        if not files:
            warn(f"VirusTotal: {args.tag} has no {', '.join(SHIPPED)} files to scan")
            return 0
        rows = scan(vt, files, args.deadline)

    block = section(rows)
    if all(r["result"] in ("upload failed", "not checked") for r in rows.values()):
        print(f"::error::VirusTotal: none of {len(rows)} file(s) could be checked; the notes are unchanged")
        return 1
    if args.dry_run:
        print(block)
        return 0
    body = json.loads(gh("release", "view", args.tag, "-R", args.repo, "--json", "body"))["body"] or ""
    with tempfile.NamedTemporaryFile("w", suffix=".md", delete=False, encoding="utf-8", newline="\n") as f:
        f.write(with_section(body, block))
        notes = f.name
    try:
        gh("release", "edit", args.tag, "-R", args.repo, "--notes-file", notes)
    finally:
        os.remove(notes)
    print(f"{args.tag}: VirusTotal links added to the release notes")
    return 0


if __name__ == "__main__":
    sys.exit(main())

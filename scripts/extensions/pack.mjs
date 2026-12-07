#!/usr/bin/env node
// CLI wrapper. Package code owns the file format so scripts and API users stay in step.
import { createHash } from "node:crypto";
import { basename } from "node:path";
import { keygen, pack } from "../../packages/mxb-extensions/src/pack.mjs";

const args = process.argv.slice(2);
const option = (name) => {
  const index = args.indexOf(name);
  if (index < 0) return undefined;
  const value = args[index + 1];
  args.splice(index, 2);
  return value;
};
const fail = (message) => {
  console.error(`pack: ${message}`);
  process.exit(1);
};

try {
  const keyPath = option("--keygen");
  if (keyPath) {
    const result = keygen(keyPath);
    console.log(`wrote ${result.path}`);
    console.log(`public key: ${result.publicKey}`);
  } else {
    const key = option("--key");
    const out = option("--out");
    const folder = args[0];
    if (!folder) fail("usage: pack.mjs <folder> [--key author.pem] [--out name.mxbext] | --keygen author.pem");
    const result = pack(folder, { key, out, onWarning: (message) => console.warn(message) });
    // The same short key id the app shows ("Signed by key abcd..."): sha256 of the raw public key.
    if (result.signed && result.publicKey) {
      const id = createHash("sha256").update(Buffer.from(result.publicKey, "base64")).digest("hex").slice(0, 16);
      console.log(`signed with ${basename(key)} (key ${id})`);
    }
    console.log(`wrote ${result.path} (${result.files} files, ${(result.bytes / 1024).toFixed(1)} KB)`);
  }
} catch (error) {
  fail(error instanceof Error ? error.message : String(error));
}

// Prints latest.json, which tells installed apps where the newest version is.
// Usage: node latest-json.mjs VERSION FOLDER DOWNLOAD_URL [SKIPPED]
// SKIPPED is the start of the file endings to leave out, such as arm64.
import { createHash, createPublicKey, verify } from 'node:crypto';
import { readFileSync } from 'node:fs';

const [version, folder, url, skipped] = process.argv.slice(2);
const FILES = {
  'windows-x86_64': 'x64-setup.exe',
  'darwin-aarch64': 'arm64.app.tar.gz',
  'darwin-x86_64': 'x64.app.tar.gz',
  'linux-x86_64': 'amd64.AppImage',
  'linux-x86_64-deb': 'amd64.deb',
};
// The fixed bytes in front of an Ed25519 public key that Node.js can read.
const DER_PREFIX = Buffer.from('302a300506032b6570032100', 'hex');

const root = (path) => new URL(`../${path}`, import.meta.url);
/** Minisign keys and signatures: Base64 of a text whose second line is Base64 again. */
const unpack = (text) => Buffer.from(Buffer.from(text, 'base64').toString().split('\n')[1], 'base64');

const config = JSON.parse(readFileSync(root('app/src-tauri/tauri.conf.json'), 'utf8'));
const raw = unpack(config.plugins.updater.pubkey).subarray(10);
const publicKey = createPublicKey({ key: Buffer.concat([DER_PREFIX, raw]), format: 'der', type: 'spki' });

/** Installed apps refuse a file signed with another key, so it must not be published. */
function readSignature(file) {
  const signature = readFileSync(`${folder}/${file}.sig`, 'utf8');
  const hash = createHash('blake2b512').update(readFileSync(`${folder}/${file}`)).digest();
  if (!verify(null, hash, publicKey, unpack(signature).subarray(10))) {
    throw new Error(`${file} is not signed with the key of the installed apps.`);
  }
  return signature;
}

// The app shows the part above the install table in its update card.
const notes = readFileSync(root(`docs/releases/${version}.md`), 'utf8').split(/\r?\n### /)[0].trim();
const published = Object.entries(FILES).filter(([, ending]) => !skipped || !ending.startsWith(skipped));
const entries = published.map(([platform, ending]) => {
  const file = `Hyper-PDF_${version}_${ending}`;
  return [platform, { signature: readSignature(file), url: `${url}/${file}` }];
});
const latest = { version, notes, pub_date: new Date().toISOString(), platforms: Object.fromEntries(entries) };
console.log(JSON.stringify(latest, null, 2));

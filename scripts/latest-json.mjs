// Prints latest.json, which tells installed apps where the newest version is.
// Usage: node latest-json.mjs VERSION FOLDER DOWNLOAD_URL [SKIPPED]
// SKIPPED is the start of the file endings to leave out, such as arm64.
import { readFileSync } from 'node:fs';

const [version, folder, url, skipped] = process.argv.slice(2);
const FILES = {
  'windows-x86_64': 'x64-setup.exe',
  'darwin-aarch64': 'arm64.app.tar.gz',
  'darwin-x86_64': 'x64.app.tar.gz',
  'linux-x86_64': 'amd64.AppImage',
  'linux-x86_64-deb': 'amd64.deb',
};
const published = Object.entries(FILES).filter(([, ending]) => !skipped || !ending.startsWith(skipped));
// The app shows the part above the install table in its update card.
const notes = readFileSync(new URL(`../docs/releases/${version}.md`, import.meta.url), 'utf8').split('\n### ')[0].trim();
const entries = published.map(([platform, ending]) => {
  const file = `Hyper-PDF_${version}_${ending}`;
  return [platform, { signature: readFileSync(`${folder}/${file}.sig`, 'utf8'), url: `${url}/${file}` }];
});
const latest = { version, notes, pub_date: new Date().toISOString(), platforms: Object.fromEntries(entries) };
console.log(JSON.stringify(latest, null, 2));

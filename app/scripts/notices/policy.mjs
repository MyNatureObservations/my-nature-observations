import { createHash } from 'node:crypto';
import { readFileSync, existsSync, readdirSync } from 'node:fs';
import { resolve, relative } from 'node:path';

export function assertTarget(platform, arch, target, profile = 'official-rustup') {
  if (platform === 'darwin' && arch === 'arm64' && target === 'aarch64-apple-darwin' && profile === 'official-rustup') return 'native.json';
  if (platform === 'win32' && arch === 'x64' && target === 'x86_64-pc-windows-msvc' && profile === 'official-rustup') return 'native.windows.json';
  if (platform === 'linux' && arch === 'x64' && target === 'x86_64-unknown-linux-gnu' && profile === 'official-rustup') return 'native.json';
  if (platform === 'linux' && arch === 'x64' && target === 'x86_64-unknown-linux-gnu' && profile === 'fedora-rpm') return 'native.fedora.json';
  throw Error('Notices require a reviewed matching macOS arm64, Windows x86_64 MSVC or Linux x86_64 GNU host/target.');
}
export function validateNative(native, target) {
  if (!(native.targets ?? [native.target]).includes(target) || !native.rustVersion || !native.rustCommit || !native.sourceLock || !native.components?.length) throw Error('Missing or mismatched native dependency information');
  if (!['official-rustup', 'fedora-rpm'].includes(native.toolchainProfile) || !native.toolchainEvidence?.file || !/^[a-f0-9]{64}$/.test(native.toolchainEvidence.sha256)) throw Error('Missing reviewed Rust toolchain profile evidence');
  const rustTerms = new Map([
    ['Rust standard library — LICENSE-MIT', 'MIT'],
    ['Rust standard library — LICENSE-APACHE', 'Apache-2.0'],
    ['Rust standard library — COPYRIGHT', 'MIT OR Apache-2.0'],
    ['Rust standard library copyright inventory', 'MIT OR Apache-2.0'],
    ['Rust runtime — library/compiler-builtins/LICENSE.txt', 'MIT AND Apache-2.0 WITH LLVM-exception'],
    ['Rust runtime — library/compiler-builtins/libm/LICENSE.txt', 'MIT'],
    ['Rust Unicode data', 'Unicode-3.0'],
  ]);
  for (const [name, expression] of rustTerms) {
    const component = native.components.find(item => item.name === name);
    if (!component || component.version !== '1.100.0' || component.expression !== expression || !component.notices?.length) throw Error(`Missing mandatory Rust license evidence: ${name}`);
  }
  if (native.toolchainProfile === 'fedora-rpm') {
    const compilerRt = native.components.find(c => c.name === 'Fedora compiler-rt builtins source attribution');
    if (target !== 'x86_64-unknown-linux-gnu' || !compilerRt || compilerRt.version !== '23.1.5-2.fc45' || compilerRt.expression !== 'Apache-2.0 WITH LLVM-exception AND MIT AND NCSA' || compilerRt.notices?.length !== 2) throw Error('Incomplete Fedora runtime license evidence');
  }
  if (target === 'x86_64-pc-windows-msvc') {
    for (const name of ['Microsoft WebView2 Loader', 'Microsoft Visual C++ runtime', 'NSIS installer stub and standard plugins', 'Tauri NSIS helper']) {
      if (!native.components.some(c => c.name === name && c.notices?.length)) throw Error(`Missing reviewed Windows dependency: ${name}`);
    }
    if (!native.tauriCliVersion || !native.installerTerms || native.bundledFiles?.length !== 1 || native.bundledFiles[0].crate !== 'webview2-com-sys' || !native.bundledFiles[0].sha256 || !native.bundledFiles[0].sourceChecksum) throw Error('Missing Windows loader provenance or installer terms');
  }
}

export const digest = bytes => createHash('sha256').update(bytes).digest('hex');
export const escapeHtml = s => String(s).replace(/[&<>"']/g, c => ({'&':'&amp;', '<':'&lt;', '>':'&gt;', '"':'&quot;', "'":'&#39;'}[c]));
// The explicit Microsoft LicenseRef is reviewed native runtime evidence only;
// cargo-about's open-source acceptance policy remains unchanged.
export const allowed = new Set(['MIT','Apache-2.0','BSD-2-Clause','BSD-3-Clause','ISC','MPL-2.0','Unicode-3.0','Zlib','BSL-1.0','0BSD','Unlicense','CC0-1.0','MIT-0','CDLA-Permissive-2.0','NCSA','Apache-2.0 WITH LLVM-exception','LicenseRef-Microsoft-Visual-Studio-2022']);

// Inventory every regular file in rustc's target libdir. Paths are relative,
// slash-normalized and sorted; the digest is SHA-256(path NUL file-SHA newline).
export function runtimeInventory(root) {
  const files = [];
  function visit(directory, prefix = '') {
    for (const entry of readdirSync(directory, { withFileTypes: true }).sort((a, b) => a.name < b.name ? -1 : a.name > b.name ? 1 : 0)) {
      const path = prefix ? `${prefix}/${entry.name}` : entry.name;
      const absolute = resolve(directory, entry.name);
      if (entry.isDirectory()) visit(absolute, path);
      else if (entry.isFile()) files.push({ path: path.split('\\').join('/'), sha256: digest(readFileSync(absolute)) });
      else throw Error(`Unsupported runtime entry: ${path}`);
    }
  }
  visit(root);
  files.sort((a, b) => a.path < b.path ? -1 : a.path > b.path ? 1 : 0);
  const canonical = files.map(file => `${file.path}\0${file.sha256}\n`).join('');
  return { count: files.length, sha256: digest(canonical), files };
}
export function assertRuntimeInventory(actual, expected) {
  if (!expected || actual.count !== expected.count || actual.sha256 !== expected.sha256 || JSON.stringify(actual.files) !== JSON.stringify(expected.files)) {
    throw Error('Unreviewed Rust target runtime inventory (missing, modified or unexpected file)');
  }
  return true;
}

// SPDX AND binds more tightly than OR; WITH belongs to one license atom.
export function satisfies(expression, selected) {
  const tokens = expression.replace(/\s*\/\s*/g, ' OR ').match(/\(|\)|[^\s()]+/g) || [];
  let i = 0;
  function atom() {
    if (tokens[i] === '(') { i++; const result = or(); if (tokens[i++] !== ')') throw Error('Unclosed expression'); return result; }
    let id = tokens[i++];
    if (tokens[i] === 'WITH') { i++; id += ' WITH ' + tokens[i++]; }
    if (!allowed.has(id)) throw Error(`Unresolved license: ${id}`);
    return selected.includes(id);
  }
  function and() { let result = atom(); while (tokens[i] === 'AND') { i++; const next = atom(); result = result && next; } return result; }
  function or() { let result = and(); while (tokens[i] === 'OR') { i++; const next = and(); result = result || next; } return result; }
  const result = or();
  if (i !== tokens.length) throw Error('Invalid license expression');
  return result;
}
export function assertText(text) {
  if (!text?.trim()) throw Error('Missing mandatory license text');
  if (/copyright[^\n]*(?:<year>|<copyright|\[year\]|\[fullname\])/i.test(text)) throw Error('Attribution placeholder');
}
export function evidence(root, item) {
  const file = resolve(root, item.file);
  if (relative(root, file).startsWith('..')) throw Error('Evidence outside registry');
  const bytes = readFileSync(file);
  if (digest(bytes) !== item.sha256) throw Error(`Evidence checksum: ${item.file}`);
  const text = bytes.toString('utf8'); assertText(text); return text;
}
export function reviewedException(entry, pkg, checksum, commit) {
  if (!entry || entry.version !== pkg.version || entry.name !== pkg.name || entry.sourceChecksum !== checksum || entry.commit !== commit) throw Error(`Review required: ${pkg.name}@${pkg.version}`);
  if (!entry.reason || !entry.notices?.length) throw Error('Incomplete reviewed exception');
  return entry;
}
export function validateBundle(root) {
  const inventory = JSON.parse(readFileSync(resolve(root, 'inventory.json')));
  if (!inventory.components.length) throw Error('Empty component inventory');
  const html = readFileSync(resolve(root, 'THIRD-PARTY-NOTICES.html'), 'utf8');
  if (/<(?:script|link|img|iframe)\b/i.test(html) || /(?:src|href)=["'](?:https?:|\/\/)/i.test(html)) throw Error('External HTML dependency');
  for (const c of inventory.components) {
    if (!c.name || !c.version || !satisfies(c.expression, c.selected)) throw Error(`Unsatisfied license: ${c.name}`);
    if (!c.texts.length) throw Error(`Missing notices: ${c.name}`);
    for (const text of c.texts) {
      assertText(text);
      if (!html.includes(escapeHtml(text))) throw Error(`Lost notice: ${c.name}`);
    }
  }
  const sources = JSON.parse(readFileSync(resolve(root, 'source-checksums.json')));
  for (const c of inventory.components.filter(c => c.selected.includes('MPL-2.0'))) {
    if (!sources.some(s => s.name === c.name && s.version === c.version)) throw Error(`Missing MPL source: ${c.name}`);
  }
  for (const s of sources) {
    if (relative(root, resolve(root, s.file)).startsWith('..') || digest(readFileSync(resolve(root, s.file))) !== s.sha256) throw Error(`Source checksum: ${s.file}`);
  }
  for (const match of html.matchAll(/href="([^"]+)"/g)) {
    const path = match[1];
    if (path.startsWith('#')) continue;
    if (relative(root, resolve(root, path)).startsWith('..') || !existsSync(resolve(root, path))) throw Error(`Missing offline reference: ${path}`);
  }
  return inventory;
}

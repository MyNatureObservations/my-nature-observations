import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync, realpathSync } from 'node:fs';
import { delimiter, dirname, resolve } from 'node:path';
import { homedir } from 'node:os';
import { fileURLToPath } from 'node:url';
import { assertRuntimeInventory, runtimeInventory } from './policy.mjs';

const EXPECTED_RUST = '1.100.0';
const EXPECTED_RUST_COMMIT = '0ef1bc386059596dada8fb65b50425aab2ea637a';
const EXPECTED_CARGO = '1.100.0';
const EXPECTED_CARGO_COMMIT = '3acc79c0c841844675bc53a605922dbfc441e750';

function parseFields(output) {
  return Object.fromEntries(output.trim().split(/\r?\n/).map(line => {
    const split = line.indexOf(':');
    return split < 0 ? ['', ''] : [line.slice(0, split).trim(), line.slice(split + 1).trim()];
  }));
}

export function assertProfileFacts({ profile, evidence, target, rustc, cargo, inventory, provenance }) {
  if (!['official-rustup', 'fedora-rpm'].includes(profile) || evidence?.profile !== profile) throw Error('Unapproved Rust toolchain profile');
  const rust = parseFields(rustc), cargoFields = parseFields(cargo);
  if (rust.release !== EXPECTED_RUST || rust['commit-hash'] !== EXPECTED_RUST_COMMIT || rust.host !== target) throw Error('Rust version, upstream commit or host does not match the reviewed release baseline');
  if (cargoFields['release']?.split(' ')[0] !== EXPECTED_CARGO || cargoFields['commit-hash'] !== EXPECTED_CARGO_COMMIT || cargoFields.host !== target) throw Error('Cargo version, upstream commit or host does not match the reviewed release baseline');
  const evidenceRust = evidence.rust || evidence;
  if ((evidenceRust.version ?? evidenceRust.rustVersion) !== rust.release || (evidenceRust.commit ?? evidenceRust.rustCommit) !== rust['commit-hash'] || evidence.cargo?.version !== cargoFields.release || evidence.cargo?.commit !== cargoFields['commit-hash']) throw Error('Profile Rust/Cargo identity does not match its evidence');
  const expected = profile === 'official-rustup' ? evidence.targets?.[target]?.inventory : evidence.target === target ? evidence.runtimeInventory : undefined;
  if (!expected) throw Error(`Profile has no reviewed runtime for ${target}`);
  assertRuntimeInventory(inventory, expected);
  if (profile === 'fedora-rpm') {
    if (provenance?.distribution !== 'fedora:45:x86_64' || provenance?.rustPackage !== evidence.rust?.package || provenance?.rustSourceRpm !== evidence.rust?.sourceRpm || provenance?.cargoPackage !== evidence.cargo?.package || provenance?.cargoSourceRpm !== evidence.cargo?.sourceRpm || provenance?.stdPackage !== evidence.rustStd?.package || provenance?.kojiBuildId !== evidence.koji?.rustBuildId || provenance?.buildrootId !== evidence.koji?.buildrootId) throw Error('Fedora Rust toolchain provenance is not the reviewed Koji build');
  } else if (provenance?.activeToolchain !== `1.100.0-${target}` || provenance?.rustupRustc !== true || provenance?.rustupCargo !== true) {
    throw Error('Official Rustup toolchain selection is not verified');
  }
  return true;
}

export function assertFedoraNoticeEvidence(native, evidence) {
  assertNativeProfileEvidence(native, evidence, evidence.target);
  if (native.toolchainProfile !== 'fedora-rpm' || native.target !== evidence.target || evidence.compilerRt?.nevra !== 'compiler-rt-23.1.5-2.fc45.x86_64' || evidence.compilerRt?.sourceTag !== 'llvmorg-23.1.5') throw Error('Fedora compiler-rt provenance does not match the reviewed source build');
  const component = native.components.find(item => item.name === 'Fedora compiler-rt builtins source attribution' && item.version === '23.1.5-2.fc45');
  const hashes = new Set((component?.notices || []).map(item => item.sha256));
  if (!hashes.has(evidence.compilerRt.licenseFileSha256) || !hashes.has(evidence.compilerRt.creditsFileSha256)) throw Error('Fedora compiler-rt license or attribution evidence is missing');
  const builtin = evidence.runtimeInventory?.files?.find(file => file.path === evidence.compilerBuiltinsRlib?.path);
  if (!builtin || builtin.sha256 !== evidence.compilerBuiltinsRlib.sha256 || evidence.compilerBuiltinsRlib.compilerRtCObjectCount !== 170 || evidence.compilerBuiltinsRlib.spdxCounts?.['Apache-2.0 WITH LLVM-exception'] !== 168 || evidence.compilerBuiltinsRlib.spdxCounts?.['MIT AND University of Illinois Open Source License'] !== 2) throw Error('Fedora compiler_builtins attribution inventory is incomplete');
  for (const hash of [evidence.compilerRt.builtinsSourceArchiveSha256, evidence.compilerRt.licenseFileSha256, evidence.compilerRt.creditsFileSha256]) if (!/^[a-f0-9]{64}$/.test(hash)) throw Error('Malformed Fedora compiler-rt source checksum');
  return true;
}

export function assertNativeProfileEvidence(native, evidence, target) {
  const rust = evidence.rust || evidence;
  if (native.toolchainProfile !== evidence.profile || native.rustVersion !== (rust.version ?? rust.rustVersion) || native.rustCommit !== (rust.commit ?? rust.rustCommit) || native.sourceLock?.sha256 !== evidence.libraryCargoLockSha256) throw Error('Native license registry does not match the reviewed Rust source/profile evidence');
  if (!(native.targets ?? [native.target]).includes(target) || (evidence.target && evidence.target !== target) || (evidence.targets && !evidence.targets[target])) throw Error('Native license registry target does not match toolchain evidence');
  return true;
}

function findExecutable(name) {
  const extensions = process.platform === 'win32' ? (process.env.PATHEXT || '.EXE;.CMD;.BAT').split(';') : [''];
  for (const directory of (process.env.PATH || '').split(delimiter)) {
    for (const extension of extensions) {
      const path = resolve(directory || '.', `${name}${extension}`);
      if (existsSync(path)) return path;
    }
  }
  throw Error(`Required executable not found: ${name}`);
}
const run = (program, args) => execFileSync(program, args, { encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'], maxBuffer: 8 * 1024 * 1024 }).trim();
function osRelease() {
  return Object.fromEntries(readFileSync('/etc/os-release', 'utf8').split(/\r?\n/).filter(Boolean).map(line => {
    const at = line.indexOf('=');
    return [line.slice(0, at), line.slice(at + 1).replace(/^['"]|['"]$/g, '')];
  }));
}
function rpmRecord(name) {
  return run('rpm', ['-q', '--qf', '%{NAME}|%{VERSION}|%{RELEASE}|%{ARCH}|%{SOURCERPM}|%{VENDOR}', name]);
}
function rpmOwner(path) {
  try { return run('rpm', ['-qf', '--qf', '%{NAME}', path]); } catch { return ''; }
}
function rejectCargoCompilerWrappers() {
  const app = resolve(dirname(fileURLToPath(import.meta.url)), '../..');
  const cargoHome = process.env.CARGO_HOME || resolve(homedir(), '.cargo');
  const files = [
    resolve(app, '../.cargo/config.toml'), resolve(app, '../.cargo/config'),
    resolve(app, '.cargo/config.toml'), resolve(app, '.cargo/config'),
    resolve(app, 'src-tauri/.cargo/config.toml'), resolve(app, 'src-tauri/.cargo/config'),
    resolve(cargoHome, 'config.toml'), resolve(cargoHome, 'config'),
  ];
  for (const file of new Set(files)) {
    if (!existsSync(file)) continue;
    const text = readFileSync(file, 'utf8').split(/\r?\n/).map(line => line.split('#', 1)[0]).join('\n');
    if (/\brustc(?:-workspace)?-wrapper\s*=|\brustc(?:_workspace)?_wrapper\s*=/.test(text)) throw Error(`Cargo compiler wrapper configured in ${file}`);
  }
}

function cargoConfigFiles(cwd, env) {
  const files = [];
  for (let directory = resolve(cwd); ; directory = dirname(directory)) {
    files.push(resolve(directory, '.cargo/config.toml'), resolve(directory, '.cargo/config'));
    if (dirname(directory) === directory) break;
  }
  const app = resolve(dirname(fileURLToPath(import.meta.url)), '../..');
  files.push(resolve(app, 'src-tauri/.cargo/config.toml'), resolve(app, 'src-tauri/.cargo/config'));
  files.push(resolve(env.CARGO_HOME || resolve(homedir(), '.cargo'), 'config.toml'), resolve(env.CARGO_HOME || resolve(homedir(), '.cargo'), 'config'));
  return [...new Set(files)].filter(existsSync);
}

function uncomment(line) {
  let quote = '';
  for (let i = 0; i < line.length; i++) {
    if (quote) {
      if (line[i] === quote && line[i - 1] !== '\\') quote = '';
    } else if (line[i] === '"' || line[i] === "'") quote = line[i];
    else if (line[i] === '#') return line.slice(0, i);
  }
  return line;
}

function valueTokens(value) {
  const quoted = [...value.matchAll(/"((?:\\.|[^"\\])*)"|'([^']*)'/g)].map(match => (match[1] ?? match[2]).replace(/\\([\\"])/g, '$1'));
  return quoted.length ? quoted : value.trim().replace(/^\[|\]$/g, '').split(/[\s,]+/).filter(Boolean);
}

function isSysrootFlag(tokens) {
  return tokens.some(token => /(?:^|[=,])--sysroot(?:=|\s|$)/.test(token));
}

function configEntries(file) {
  const lines = readFileSync(file, 'utf8').split(/\r?\n/).map(uncomment);
  const entries = [];
  let section = '';
  for (let index = 0; index < lines.length; index++) {
    const line = lines[index].trim();
    const heading = line.match(/^\[([^\]]+)\]$/);
    if (heading) { section = heading[1].trim(); continue; }
    const assignment = line.match(/^([A-Za-z0-9_.-]+)\s*=\s*(.*)$/);
    if (!assignment) continue;
    const key = section ? `${section}.${assignment[1]}` : assignment[1];
    let value = assignment[2];
    let depth = (value.match(/\[/g) || []).length - (value.match(/\]/g) || []).length;
    while (depth > 0 && index + 1 < lines.length) {
      value += ` ${lines[++index].trim()}`;
      depth += (lines[index].match(/\[/g) || []).length - (lines[index].match(/\]/g) || []).length;
    }
    entries.push({ key: normalizeCargoKey(key), value });
  }
  return entries;
}

function normalizeCargoKey(key) {
  return key.replace(/^target\.(?:'([^']+)'|"([^"]+)")\./, (_match, single, double) => `target.${single ?? double}.`);
}

function cfgTargetFacts(target) {
  const facts = new Set(['target_endian="little"', 'target_pointer_width="64"']);
  const triples = {
    'aarch64-apple-darwin': ['target_arch="aarch64"','target_os="macos"','target_vendor="apple"','target_env=""','target_family="unix"','unix'],
    'x86_64-pc-windows-msvc': ['target_arch="x86_64"','target_os="windows"','target_vendor="pc"','target_env="msvc"','target_family="windows"','windows'],
    'x86_64-unknown-linux-gnu': ['target_arch="x86_64"','target_os="linux"','target_vendor="unknown"','target_env="gnu"','target_family="unix"','unix'],
  };
  for (const fact of triples[target] || []) facts.add(fact);
  return facts;
}

function cfgSelectorMatches(selector, target) {
  if (!selector.startsWith('cfg(')) return selector === target;
  const tokens = selector.slice(4, -1).match(/[A-Za-z_][A-Za-z_0-9]*|"(?:\\.|[^"\\])*"|[(),=]/g) || [];
  const facts = cfgTargetFacts(target);
  let index = 0;
  function expression() {
    const name = tokens[index++];
    if (name === 'all' || name === 'any' || name === 'not') {
      if (tokens[index++] !== '(') throw Error('bad cfg');
      const values = [];
      while (tokens[index] && tokens[index] !== ')') {
        values.push(expression());
        if (tokens[index] === ',') index++;
        else if (tokens[index] !== ')') throw Error('bad cfg');
      }
      if (tokens[index++] !== ')') throw Error('bad cfg');
      if (name === 'not') return values.length === 1 ? values[0] === undefined ? undefined : !values[0] : undefined;
      if (name === 'all') return values.includes(false) ? false : values.every(value => value === true) ? true : undefined;
      return values.includes(true) ? true : values.every(value => value === false) ? false : undefined;
    }
    if (!name) throw Error('bad cfg');
    if (tokens[index] === '=') {
      index++;
      const value = tokens[index++];
      return value ? facts.has(`${name}=${value}`) : undefined;
    }
    return facts.has(name) ? true : ['unix','windows'].includes(name) ? false : undefined;
  }
  try { const result = expression(); return index === tokens.length ? result !== false : true; }
  catch { return true; }
}

function targetArguments(args, label) {
  const result = [];
  for (let index = 0; index < args.length; index++) {
    const arg = args[index];
    if (arg === '--target') {
      const value = args[++index];
      if (!value || value.startsWith('-')) throw Error(`${label} has --target without a target triple`);
      result.push(value);
    } else if (arg.startsWith('--target=')) {
      const value = arg.slice('--target='.length);
      if (!value) throw Error(`${label} has an empty --target`);
      result.push(value);
    }
  }
  return result;
}

function cargoConfigOverrides(args, cwd = process.cwd()) {
  const entries = [];
  for (let index = 0; index < args.length; index++) {
    let setting;
    if (args[index] === '--config' || args[index] === '-Zconfig') setting = args[++index];
    else if (args[index].startsWith('--config=')) setting = args[index].slice('--config='.length);
    if (!setting) continue;
    const at = setting.indexOf('=');
    if (at < 0) {
      const file = resolve(cwd, setting);
      if (!existsSync(file)) throw Error(`Unrecognized Cargo --config override: ${setting}`);
      entries.push(...configEntries(file));
      continue;
    }
    entries.push({ key: normalizeCargoKey(setting.slice(0, at)), value: setting.slice(at + 1) });
  }
  return entries;
}

export function resolveReleaseTarget({ args, env = process.env, cwd = process.cwd(), hostTarget }) {
  const boundary = args.indexOf('--');
  const tauriArgs = boundary < 0 ? args : args.slice(0, boundary);
  const cargoArgs = boundary < 0 ? [] : args.slice(boundary + 1);
  const candidates = [
    ...targetArguments(tauriArgs, 'Tauri arguments'),
    ...targetArguments(cargoArgs, 'Cargo arguments'),
  ];
  if (env.TAURI_ENV_TARGET_TRIPLE) candidates.push(env.TAURI_ENV_TARGET_TRIPLE);
  if (env.CARGO_BUILD_TARGET) candidates.push(env.CARGO_BUILD_TARGET);
  const config = cargoConfigFiles(cwd, env).flatMap(configEntries);
  const overrides = cargoConfigOverrides(cargoArgs, cwd);
  for (const { key, value } of [...config, ...overrides]) {
    if (key === 'build.target') {
      const targets = valueTokens(value);
      candidates.push(...targets);
    }
  }
  if (hostTarget) candidates.push(hostTarget);
  const target = candidates[0] || hostTarget;
  if (!target || candidates.some(candidate => candidate !== target)) throw Error(`Conflicting release target settings: ${[...new Set(candidates)].join(', ') || 'missing host target'}`);
  return { target, cargoArgs };
}

export function assertNoAlternativeSysroot({ env = process.env, args = [], cwd = process.cwd(), target = env.TAURI_ENV_TARGET_TRIPLE || env.CARGO_BUILD_TARGET } = {}) {
  const targetEnv = target ? `CARGO_TARGET_${target.toUpperCase().replace(/-/g, '_')}_RUSTFLAGS` : undefined;
  for (const name of ['RUSTFLAGS', 'CARGO_ENCODED_RUSTFLAGS', 'CARGO_BUILD_RUSTFLAGS', targetEnv].filter(Boolean)) {
    const value = env[name];
    if (!value) continue;
    const tokens = name === 'CARGO_ENCODED_RUSTFLAGS' ? value.split('\x1f') : value.match(/(?:[^\s"']+|"[^"]*"|'[^']*')+/g) || [];
    if (isSysrootFlag(tokens.map(token => token.replace(/^['"]|['"]$/g, '')))) throw Error(`${name} may override the reviewed Rust sysroot`);
  }
  if (isSysrootFlag(args)) throw Error('Forwarded Cargo arguments may not override the reviewed Rust sysroot');
  for (let index = 0; index < args.length; index++) {
    if (args[index] === '-Zbuild-std' || args[index] === '-Z' && args[index + 1]?.startsWith('build-std')) {
      throw Error('Cargo build-std is not supported for reviewed release builds because it replaces the verified standard library runtime');
    }
  }
  const entries = cargoConfigFiles(cwd, env).flatMap(configEntries);
  entries.push(...cargoConfigOverrides(args, cwd));
  for (const { key, value } of entries) {
    if (key === 'unstable.build-std' && !/^\s*(?:false|\[\s*\])\s*$/.test(value)) {
      throw Error('Cargo build-std is not supported for reviewed release builds because it replaces the verified standard library runtime');
    }
    const targetRustflags = key.startsWith('target.') && key.endsWith('.rustflags');
    const selector = targetRustflags ? key.slice('target.'.length, -'.rustflags'.length) : '';
    if ((key === 'build.rustflags' || targetRustflags && cfgSelectorMatches(selector, target)) && isSysrootFlag(valueTokens(value))) {
      throw Error(`Cargo configuration ${key} may override the reviewed Rust sysroot`);
    }
  }
}

export function verifyReleaseToolchain({ target, profileData, fedoraProfileData, cargoArgs = [], cwd = process.cwd() }) {
  assertNoAlternativeSysroot({ args: cargoArgs, target, cwd });
  if (process.env.RUSTC_WRAPPER || process.env.RUSTC_WORKSPACE_WRAPPER) throw Error('Rust compiler wrappers are not allowed for reviewed release builds');
  rejectCargoCompilerWrappers();
  const rustcPath = process.platform === 'linux' ? findExecutable('rustc') : undefined;
  const owner = rustcPath ? rpmOwner(rustcPath) : '';
  let profile, provenance, selectedRustc, selectedCargo, rustcOutput, cargoOutput, evidence;
  if (owner === 'rustc' || owner === 'rust') {
    profile = 'fedora-rpm';
    const cargoPath = findExecutable('cargo');
    selectedRustc = rustcPath;
    selectedCargo = cargoPath;
    rustcOutput = run(selectedRustc, ['-vV']);
    cargoOutput = run(selectedCargo, ['-Vv']);
    const rustFields = parseFields(rustcOutput);
    if (rustFields['commit-hash'] !== EXPECTED_RUST_COMMIT || rustFields.release !== EXPECTED_RUST) throw Error('Unreviewed Fedora Rust compiler; stop before packaging');
    const os = osRelease();
    if (os.ID !== 'fedora' || os.VERSION_ID !== '45' || process.arch !== 'x64' || target !== 'x86_64-unknown-linux-gnu') throw Error('The Fedora Rust profile is approved only on Fedora 45 x86_64 GNU');
    const expectedPackages = [
      ['rust', fedoraProfileData.rust.package, fedoraProfileData.rust.sourceRpm],
      ['cargo', fedoraProfileData.cargo.package, fedoraProfileData.cargo.sourceRpm],
      ['rust-std-static', fedoraProfileData.rustStd.package, fedoraProfileData.rustStd.sourceRpm],
    ];
    for (const [name, expected, sourceRpm] of expectedPackages) {
      const actual = rpmRecord(name);
      const [rpmName, version, release, arch, actualSourceRpm, vendor] = actual.split('|');
      const nevra = `${rpmName}-${version}-${release}.${arch}`;
      if (nevra !== expected || actualSourceRpm !== sourceRpm || vendor !== 'Fedora Project') throw Error(`Unreviewed Fedora package provenance: ${name} (${actual})`);
      // The sandboxed Fedora install changes only RPM owner/group metadata;
      // keep content digests and symlink targets in the verification.
      const verify = run('rpm', ['-V', '--nouser', '--nogroup', '--nordev', '--nocaps', name]);
      if (verify) throw Error(`Modified Fedora toolchain package: ${name}`);
    }
    if (rpmOwner(cargoPath) !== 'cargo' || rpmOwner(rustcPath) !== 'rust') throw Error('Rust/Cargo executables are not provided by the reviewed Fedora packages');
    const libdir = run(rustcPath, ['--print', 'target-libdir', '--target', target]);
    const runtimeFiles = fedoraProfileData.runtimeInventory.files.map(file => resolve(libdir, file.path));
    const owners = run('rpm', ['-qf', '--qf', '%{NAME}\n', ...runtimeFiles]).split(/\r?\n/);
    if (owners.length !== runtimeFiles.length || owners.some(name => name !== 'rust-std-static')) throw Error('Fedora target runtime files are not all owned by rust-std-static');
    provenance = {
      distribution: 'fedora:45:x86_64',
      rustPackage: fedoraProfileData.rust.package,
      rustSourceRpm: fedoraProfileData.rust.sourceRpm,
      cargoPackage: fedoraProfileData.cargo.package,
      cargoSourceRpm: fedoraProfileData.cargo.sourceRpm,
      stdPackage: fedoraProfileData.rustStd.package,
      kojiBuildId: fedoraProfileData.koji.rustBuildId,
      buildrootId: fedoraProfileData.koji.buildrootId,
    };
    evidence = fedoraProfileData;
  } else {
    profile = 'official-rustup';
    const activeToolchain = run('rustup', ['show', 'active-toolchain']).split(/\s/)[0];
    const rustupRustc = run('rustup', ['which', 'rustc']);
    const rustupCargo = run('rustup', ['which', 'cargo']);
    selectedRustc = rustupRustc;
    selectedCargo = rustupCargo;
    rustcOutput = run(selectedRustc, ['-vV']);
    cargoOutput = run(selectedCargo, ['-Vv']);
    if (activeToolchain !== `1.100.0-${target}`) throw Error('The active Rustup toolchain does not match the reviewed host target');
    const cargoProof = parseFields(cargoOutput);
    if (cargoProof.release !== profileData.cargo?.version || cargoProof['commit-hash'] !== profileData.cargo?.commit) throw Error('Official Cargo identity is not in the reviewed release evidence');
    provenance = { activeToolchain, rustupRustc: true, rustupCargo: true };
    evidence = profileData;
  }
  const libdir = run(selectedRustc, ['--print', 'target-libdir', '--target', target]);
  const actualInventory = runtimeInventory(libdir);
  assertProfileFacts({ profile, evidence, target, rustc: rustcOutput, cargo: cargoOutput, inventory: actualInventory, provenance });
  if (process.env.RUSTC && realpathSync(process.env.RUSTC) !== realpathSync(selectedRustc)) throw Error('RUSTC override selects a different compiler');
  if (process.env.CARGO && realpathSync(process.env.CARGO) !== realpathSync(selectedCargo)) throw Error('CARGO override selects a different Cargo executable');
  process.env.RUSTC = selectedRustc;
  process.env.CARGO = selectedCargo;
  return { profile, rustc: selectedRustc, cargo: selectedCargo, target, inventory: actualInventory };
}

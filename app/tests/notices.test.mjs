import { clientInventory } from '../scripts/notices/client-inventory.mjs';
import { test } from 'node:test';
import { spawnSync } from 'node:child_process';
import assert from 'node:assert/strict';
import { readFileSync, mkdtempSync, writeFileSync, mkdirSync, rmSync, copyFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { tmpdir } from 'node:os';
import { resolve } from 'node:path';
import { assertTarget, validateNative, satisfies, assertText, digest, reviewedException, evidence, escapeHtml, validateBundle, runtimeInventory, assertRuntimeInventory } from '../scripts/notices/policy.mjs';
import { assertProfileFacts, assertFedoraNoticeEvidence, assertNativeProfileEvidence, assertNoAlternativeSysroot, resolveReleaseTarget } from '../scripts/notices/toolchain-profile.mjs';
import { prepareTauriRelease, runTauriCommand } from '../scripts/tauri.mjs';

test('SPDX alternatives, conjunctions, nesting and exceptions keep their meaning', () => {
  assert.equal(satisfies('MIT OR Apache-2.0', ['MIT']), true);
  assert.equal(satisfies('Apache-2.0 AND ISC', ['Apache-2.0']), false);
  assert.equal(satisfies('Apache-2.0 AND ISC', ['Apache-2.0', 'ISC']), true);
  assert.equal(satisfies('(MIT OR Apache-2.0) AND BSD-3-Clause', ['MIT', 'BSD-3-Clause']), true);
  assert.equal(satisfies('MIT AND Apache-2.0 WITH LLVM-exception', ['MIT','Apache-2.0']), false);
  assert.equal(satisfies('MIT AND Apache-2.0 WITH LLVM-exception', ['MIT','Apache-2.0 WITH LLVM-exception']), true);
  assert.equal(satisfies('MIT/Apache-2.0', ['MIT']), true);
  assert.equal(satisfies('Apache-2.0 WITH LLVM-exception AND MIT AND NCSA', ['Apache-2.0 WITH LLVM-exception','MIT','NCSA']), true);
  for (const expr of ['', 'MIT OR', 'MIT unknown', 'MIT OR Unknown', '(MIT']) assert.throws(() => satisfies(expr, ['MIT']));
});
test('real upstream omissions are reviewed without invented attribution', () => {
  const entry = {name:'objc2',version:'0.6.5',sourceChecksum:'checksum',commit:'commit',reason:'Upstream omission reviewed',notices:[{}],noCopyrightSupplied:true};
  assert.equal(reviewedException(entry, entry, 'checksum','commit'), entry);
  for (const changed of [{version:'0.6.6'}, {name:'other'}]) assert.throws(() => reviewedException(entry,{...entry,...changed},'checksum','commit'));
  assert.throws(() => reviewedException(entry,entry,'changed','commit'));
  assert.throws(() => reviewedException(entry,entry,'checksum','changed'));
  assert.throws(() => reviewedException(undefined,entry,'checksum','commit'));
  assertText('Permission is hereby granted, free of charge. Actual upstream MIT terms without a holder.');
  assert.throws(() => assertText('Copyright (c) <year> <copyright holders>'));
  assert.throws(() => assertText(''));
});
function fixture(fn) {
  const dir = mkdtempSync(resolve(tmpdir(), 'mno-notices-test-'));
  try { fn(dir); } finally { rmSync(dir,{recursive:true}); }
}
test('evidence checksum and path confinement', () => fixture(dir => {
  writeFileSync(resolve(dir,'license.txt'),'Copyright Real Upstream\nMIT terms');
  const item={file:'license.txt',sha256:digest('Copyright Real Upstream\nMIT terms')};
  assert.match(evidence(dir,item),/Real Upstream/);
  assert.throws(() => evidence(dir,{...item,sha256:'wrong'}));
  assert.throws(() => evidence(dir,{...item,file:'../outside'}));
}));
test('offline bundle rejects missing/lost notices, sources and network resources', () => fixture(dir => {
  mkdirSync(resolve(dir,'sources'));
  const text='Copyright <upstream> & source terms';
  const component={name:'synthetic',version:'1',expression:'MPL-2.0',selected:['MPL-2.0'],texts:[text]};
  const saveInventory=() => writeFileSync(resolve(dir,'inventory.json'),JSON.stringify({components:[component]}));
  saveInventory();
  writeFileSync(resolve(dir,'sources/source.crate'),'synthetic source');
  const source={name:'synthetic',version:'1',file:'sources/source.crate',sha256:digest('synthetic source')};
  const saveSources=s => writeFileSync(resolve(dir,'source-checksums.json'),JSON.stringify(s));
  saveSources([source]);
  const html=`<pre>${escapeHtml(text)}</pre><a href="sources/source.crate">source</a>`;
  writeFileSync(resolve(dir,'THIRD-PARTY-NOTICES.html'),html);
  assert.doesNotThrow(() => validateBundle(dir));
  saveSources([]); assert.throws(() => validateBundle(dir),/Missing MPL/);
  saveSources([{...source,sha256:'wrong'}]); assert.throws(() => validateBundle(dir),/checksum/);
  saveSources([source]);
  writeFileSync(resolve(dir,'THIRD-PARTY-NOTICES.html'),html+'<script src="https://example.invalid"></script>');
  assert.throws(() => validateBundle(dir),/External/);
  writeFileSync(resolve(dir,'THIRD-PARTY-NOTICES.html'),'<p>notice lost</p>');
  assert.throws(() => validateBundle(dir),/Lost notice/);
  writeFileSync(resolve(dir,'THIRD-PARTY-NOTICES.html'),html+'<a href="sources/absent">missing</a>');
  assert.throws(() => validateBundle(dir),/offline reference/);
  component.selected=['MIT']; saveInventory(); assert.throws(() => validateBundle(dir),/Unsatisfied/);
}));

test('macOS evidence rejects unmatched hosts and cross targets', () => {
  assert.doesNotThrow(() => assertTarget('darwin', 'arm64', 'aarch64-apple-darwin'));
  for (const args of [['linux', 'arm64', 'aarch64-apple-darwin'], ['darwin', 'x64', 'aarch64-apple-darwin'], ['darwin', 'arm64', 'x86_64-apple-darwin']]) assert.throws(() => assertTarget(...args));
});

test('reviewed host/target selection keeps macOS and Windows inventories separate', () => {
  assert.equal(assertTarget('darwin', 'arm64', 'aarch64-apple-darwin'), 'native.json');
  assert.equal(assertTarget('win32', 'x64', 'x86_64-pc-windows-msvc'), 'native.windows.json');
  for (const args of [['win32','arm64','x86_64-pc-windows-msvc'], ['win32','x64','aarch64-apple-darwin'], ['darwin','arm64','x86_64-pc-windows-msvc'], ['win32','x64','x86_64-pc-windows-gnu']]) assert.throws(() => assertTarget(...args));
});
test('Windows native review rejects missing dependencies, provenance and terms', () => {
  const native = JSON.parse(readFileSync(new URL('../licensing/native.windows.json', import.meta.url)));
  assert.doesNotThrow(() => validateNative(native, native.target));
  for (const name of ['Microsoft WebView2 Loader', 'Microsoft Visual C++ runtime', 'NSIS installer stub and standard plugins', 'Tauri NSIS helper']) {
    assert.throws(() => validateNative({...native, components: native.components.filter(c => c.name !== name)}, native.target), /Missing reviewed Windows/);
  }
  for (const change of [{bundledFiles: []}, {installerTerms: null}, {tauriCliVersion: null}, {sourceLock: null}, {target: 'aarch64-apple-darwin'}]) assert.throws(() => validateNative({...native, ...change}, native.target));
  const registry = new URL('../licensing/', import.meta.url);
  const root = fileURLToPath(registry);
  for (const component of native.components) for (const item of component.notices) assertText(evidence(root, item));
  const mac = JSON.parse(readFileSync(new URL('../licensing/native.json', import.meta.url)));
  assert.doesNotThrow(() => validateNative(mac, 'aarch64-apple-darwin'));
});
test('internal NSIS config preserves identity and uses explicit current-user installation', () => {
  const base = JSON.parse(readFileSync(new URL('../src-tauri/tauri.conf.json', import.meta.url)));
  const windows = JSON.parse(readFileSync(new URL('../src-tauri/tauri.windows-test.conf.json', import.meta.url)));
  assert.equal(base.identifier, 'org.mynatureobservations.app');
  assert.equal(base.productName, 'My Nature Observations');
  const app = JSON.parse(readFileSync(new URL('../package.json', import.meta.url)));
  assert.equal(base.version, app.version);
  for (const key of ['identifier','productName','version','app','build']) assert.equal(windows[key], undefined);
  assert.equal(windows.bundle.windows.nsis.installMode, 'currentUser');
  assert.equal(windows.bundle.windows.nsis.compression, 'zlib');
  assert.equal(windows.bundle.licenseFile, 'notices/WINDOWS-INSTALLER-LICENSE.txt');
});

test('client inventory handles Windows separators and retains Paraglide runtime', () => fixture(root => {
  for (const [path, name] of [['node_modules/synthetic','synthetic'], ['node_modules/@inlang/paraglide-js','@inlang/paraglide-js']]) {
    mkdirSync(resolve(root,path), {recursive:true});
    writeFileSync(resolve(root,path,'package.json'), JSON.stringify({name,version:'1.0.0'}));
  }
  const plugin = clientInventory();
  const windows = path => path.replaceAll('/', '\\');
  plugin.configResolved({root: windows(root), build:{ssr:false}});
  plugin.generateBundle.call({getModuleIds: () => []}, {}, {chunk:{type:'chunk',modules:{[windows(resolve(root,'node_modules/synthetic/index.js'))]:{renderedLength:1}}}});
  const packages = JSON.parse(readFileSync(resolve(root,'.svelte-kit/notices-client.json')));
  assert.deepEqual(packages.map(p => p.name), ['@inlang/paraglide-js','synthetic']);
  assert.equal(packages.find(p=>p.name==='synthetic').path, 'node_modules/synthetic');
}));

test('Linux x64 uses the shared Rust evidence and rejects unreviewed targets', () => {
  const target = 'x86_64-unknown-linux-gnu';
  const registry = new URL('../licensing/', import.meta.url);
  const native = JSON.parse(readFileSync(new URL(assertTarget('linux', 'x64', target), registry)));
  validateNative(native, target);
  evidence(fileURLToPath(registry), native.sourceLock);
  for (const component of native.components) {
    for (const item of component.notices) evidence(fileURLToPath(registry), item);
  }
  for (const args of [['linux', 'arm64', target], ['darwin', 'arm64', target], ['linux', 'x64', 'x86_64-unknown-linux-musl']]) {
    assert.throws(() => assertTarget(...args));
  }
  assert.throws(() => validateNative(native, 'x86_64-unknown-linux-musl'));
});

test('Rust runtime inventory is canonical, complete and detects changes', () => fixture(root => {
  mkdirSync(resolve(root, 'nested'));
  writeFileSync(resolve(root, 'z.rlib'), 'z runtime');
  writeFileSync(resolve(root, 'nested/a.rmeta'), 'a metadata');
  const first = runtimeInventory(root), second = runtimeInventory(root);
  assert.deepEqual(first, second);
  assert.deepEqual(first.files.map(f => f.path), ['nested/a.rmeta', 'z.rlib']);
  assert.doesNotThrow(() => assertRuntimeInventory(first, second));
  writeFileSync(resolve(root, 'nested/a.rmeta'), 'modified metadata');
  assert.throws(() => assertRuntimeInventory(runtimeInventory(root), first), /Unreviewed Rust target runtime/);
  writeFileSync(resolve(root, 'nested/a.rmeta'), 'a metadata');
  writeFileSync(resolve(root, 'extra.so'), 'unexpected');
  assert.throws(() => assertRuntimeInventory(runtimeInventory(root), first), /Unreviewed Rust target runtime/);
  rmSync(resolve(root, 'extra.so'));
  rmSync(resolve(root, 'nested/a.rmeta'));
  assert.throws(() => assertRuntimeInventory(runtimeInventory(root), first), /Unreviewed Rust target runtime/);
}));

test('official and Fedora Rust 1.100 profiles require reviewed runtime and provenance', () => {
  const evidenceDir = new URL('../licensing/evidence/', import.meta.url);
  const official = JSON.parse(readFileSync(new URL('af4a49be5da26d2b38bb28159c31b58f75c5931a789381711da742ad9af0697a.json', evidenceDir)));
  const fedora = JSON.parse(readFileSync(new URL('4d000e16bf5089dc9c49174e2bee1517055b308c4dc81d37a48bd4a6b4590f33.json', evidenceDir)));
  const nativeOfficial = JSON.parse(readFileSync(new URL('../licensing/native.json', import.meta.url)));
  const rust = (target, release = '1.100.0', commit = '0ef1bc386059596dada8fb65b50425aab2ea637a', host = target) => `rustc 1.100.0\nbinary: rustc\ncommit-hash: ${commit}\nhost: ${host}\nrelease: ${release}\n`;
  const cargo = target => `cargo 1.100.0 (3acc79c0c841844675bc53a605922dbfc441e750 2026-10-28)\nrelease: 1.100.0\ncommit-hash: 3acc79c0c841844675bc53a605922dbfc441e750\nhost: ${target}\n`;
  const officialTarget = 'x86_64-unknown-linux-gnu';
  assert.doesNotThrow(() => assertNativeProfileEvidence(nativeOfficial, official, officialTarget));
  assert.throws(() => assertNativeProfileEvidence({...nativeOfficial,sourceLock:{...nativeOfficial.sourceLock,sha256:'0'.repeat(64)}}, official, officialTarget), /registry does not match/);
  assert.doesNotThrow(() => assertProfileFacts({ profile:'official-rustup', evidence:official, target:officialTarget, rustc:rust(officialTarget), cargo:cargo(officialTarget), inventory:official.targets[officialTarget].inventory, provenance:{activeToolchain:`1.100.0-${officialTarget}`,rustupRustc:true,rustupCargo:true} }));
  const fedoraProvenance = {distribution:'fedora:45:x86_64',rustPackage:fedora.rust.package,rustSourceRpm:fedora.rust.sourceRpm,cargoPackage:fedora.cargo.package,cargoSourceRpm:fedora.cargo.sourceRpm,stdPackage:fedora.rustStd.package,kojiBuildId:fedora.koji.rustBuildId,buildrootId:fedora.koji.buildrootId};
  assert.doesNotThrow(() => assertProfileFacts({ profile:'fedora-rpm', evidence:fedora, target:fedora.target, rustc:rust(fedora.target), cargo:cargo(fedora.target), inventory:fedora.runtimeInventory, provenance:fedoraProvenance }));
  assert.throws(() => assertProfileFacts({ profile:'unreviewed', evidence:official, target:officialTarget, rustc:rust(officialTarget), cargo:cargo(officialTarget), inventory:official.targets[officialTarget].inventory, provenance:{} }), /Unapproved/);
  for (const wrongRustc of [rust(officialTarget, '1.99.1'), rust(officialTarget, '1.100.0', 'changed'), rust(officialTarget, '1.100.0', '0ef1bc386059596dada8fb65b50425aab2ea637a', 'aarch64-apple-darwin')]) assert.throws(() => assertProfileFacts({ profile:'official-rustup', evidence:official, target:officialTarget, rustc:wrongRustc, cargo:cargo(officialTarget), inventory:official.targets[officialTarget].inventory, provenance:{activeToolchain:`1.100.0-${officialTarget}`,rustupRustc:true,rustupCargo:true} }));
  assert.throws(() => assertProfileFacts({ profile:'official-rustup', evidence:official, target:officialTarget, rustc:rust(officialTarget), cargo:cargo(officialTarget).replace('release: 1.100.0','release: 1.99.1'), inventory:official.targets[officialTarget].inventory, provenance:{activeToolchain:`1.100.0-${officialTarget}`,rustupRustc:true,rustupCargo:true} }));
  assert.throws(() => assertProfileFacts({ profile:'fedora-rpm', evidence:fedora, target:fedora.target, rustc:rust(fedora.target), cargo:cargo(fedora.target), inventory:fedora.runtimeInventory, provenance:{...fedoraProvenance,kojiBuildId:0} }), /provenance/);
  const changed = {...official.targets[officialTarget].inventory, sha256:'0'.repeat(64)};
  assert.throws(() => assertProfileFacts({ profile:'official-rustup', evidence:official, target:officialTarget, rustc:rust(officialTarget), cargo:cargo(officialTarget), inventory:changed, provenance:{activeToolchain:`1.100.0-${officialTarget}`,rustupRustc:true,rustupCargo:true} }), /Unreviewed Rust target runtime/);
});

test('Fedora compiler-rt profile requires exact source and both legal notices', () => {
  const native = JSON.parse(readFileSync(new URL('../licensing/native.fedora.json', import.meta.url)));
  const fedora = JSON.parse(readFileSync(new URL('../licensing/evidence/4d000e16bf5089dc9c49174e2bee1517055b308c4dc81d37a48bd4a6b4590f33.json', import.meta.url)));
  assert.equal(assertTarget('linux', 'x64', 'x86_64-unknown-linux-gnu', 'fedora-rpm'), 'native.fedora.json');
  assert.throws(() => assertTarget('darwin', 'arm64', 'aarch64-apple-darwin', 'fedora-rpm'));
  assert.doesNotThrow(() => validateNative(native, native.target));
  assert.doesNotThrow(() => assertFedoraNoticeEvidence(native, fedora));
  assert.throws(() => validateNative({...native,components:native.components.filter(c=>c.name!=='Rust standard library copyright inventory')},native.target), /mandatory Rust license evidence/);
  assert.throws(() => assertFedoraNoticeEvidence({...native,sourceLock:{...native.sourceLock,sha256:'0'.repeat(64)}}, fedora), /registry does not match/);
  const compilerRt = native.components.find(c => c.name === 'Fedora compiler-rt builtins source attribution');
  for (const notices of [compilerRt.notices.slice(0, 1), compilerRt.notices.map(n => ({...n, sha256:'0'.repeat(64)}))]) {
    const changed = {...native, components:native.components.map(c => c === compilerRt ? {...c, notices} : c)};
    assert.throws(() => assertFedoraNoticeEvidence(changed, fedora), /license or attribution/);
  }
  assert.throws(() => assertFedoraNoticeEvidence(native, {...fedora, compilerRt:{...fedora.compilerRt,sourceTag:'llvmorg-23.1.6'}}), /provenance/);
  assert.throws(() => assertFedoraNoticeEvidence(native, {...fedora, compilerBuiltinsRlib:{...fedora.compilerBuiltinsRlib,compilerRtCObjectCount:169}}), /attribution inventory/);
});

test('Tauri release preflight binds implicit and explicit targets to the verified toolchain', async () => {
  const hostTarget = ({darwin:'aarch64-apple-darwin',win32:'x86_64-pc-windows-msvc',linux:'x86_64-unknown-linux-gnu'})[process.platform];
  assert.ok(hostTarget, 'test host must have an approved native target');
  assert.equal(resolveReleaseTarget({args:['build'],env:{},cwd:process.cwd(),hostTarget}).target, hostTarget);
  assert.equal(resolveReleaseTarget({args:['build','--target',hostTarget],env:{},cwd:process.cwd(),hostTarget}).target, hostTarget);
  assert.equal(resolveReleaseTarget({args:['build','--','--target',hostTarget],env:{},cwd:process.cwd(),hostTarget}).target, hostTarget);
  assert.throws(() => resolveReleaseTarget({args:['build','--target',hostTarget,'--','--target=other-target'],env:{},cwd:process.cwd(),hostTarget}), /Conflicting release target/);
  assert.throws(() => resolveReleaseTarget({args:['build','--target=other-target'],env:{CARGO_BUILD_TARGET:hostTarget},cwd:process.cwd(),hostTarget}), /Conflicting release target/);
  assert.throws(() => resolveReleaseTarget({args:['build','--','--config',`build.target=other-target`],env:{},cwd:process.cwd(),hostTarget}), /Conflicting release target/);

  // Exercise the same preflight used by the executable wrapper. It performs
  // the real local Rust/Cargo/profile verification and never launches Tauri.
  const invoked = [], env = {...process.env};
  await runTauriCommand(['build','--target',hostTarget,'--','--locked'], {env, run:(...args) => invoked.push(args)});
  assert.equal(invoked.length,1);
  assert.equal(env.CARGO_BUILD_TARGET,hostTarget);
  assert.equal(env.TAURI_ENV_TARGET_TRIPLE,hostTarget);
  assert.ok(env.RUSTC && env.CARGO,'wrapper exports the rustc and Cargo binaries verified by the real profile check');
  assert.equal(env.PATH.split(process.platform === 'win32' ? ';' : ':')[0],resolve(env.CARGO,'..'));
});

test('Tauri release wrapper rejects conflicting Cargo targets before toolchain verification or build', async () => {
  const hostTarget = ({darwin:'aarch64-apple-darwin',win32:'x86_64-pc-windows-msvc',linux:'x86_64-unknown-linux-gnu'})[process.platform];
  let verified = false;
  const verify = () => { verified = true; return {profile:'test',rustc:'/reviewed/bin/rustc',cargo:'/reviewed/bin/cargo'}; };
  let launched = false;
  const run = () => { launched = true; };
  await assert.rejects(() => runTauriCommand(['build','--target',hostTarget,'--','--target=other'], {run,verify}), /Conflicting release target/);
  await assert.rejects(() => runTauriCommand(['build'], {env:{...process.env,CARGO_BUILD_TARGET:'other'},run,verify}), /Conflicting release target/);
  fixture(root => {
    mkdirSync(resolve(root,'.cargo'),{recursive:true});
    writeFileSync(resolve(root,'.cargo/config.toml'),'[build]\ntarget = "other"\n');
    return assert.rejects(() => runTauriCommand(['build'], {env:{...process.env,CARGO_HOME:resolve(root,'empty-cargo-home')},cwd:root,run,verify}), /Conflicting release target/);
  });
  fixture(root => {
    mkdirSync(resolve(root,'src-tauri'),{recursive:true});
    writeFileSync(resolve(root,'src-tauri/release-cargo.toml'),'[build]\ntarget = "other"\n');
    return assert.rejects(() => runTauriCommand(['build','--','--config','release-cargo.toml'], {env:{...process.env,CARGO_HOME:resolve(root,'empty-cargo-home')},cwd:root,run,verify}), /Conflicting release target/);
  });
  assert.equal(verified,false,'invalid target must stop before toolchain verification or Tauri launch');
  assert.equal(launched,false);
});

test('Tauri release wrapper rejects alternative sysroots but permits ordinary rustflags', async () => {
  const hostTarget = ({darwin:'aarch64-apple-darwin',win32:'x86_64-pc-windows-msvc',linux:'x86_64-unknown-linux-gnu'})[process.platform];
  let verified = false;
  let launched = false;
  const verify = () => { verified = true; return {profile:'test',rustc:'/reviewed/bin/rustc',cargo:'/reviewed/bin/cargo'}; };
  const run = () => { launched = true; };
  for (const env of [
    {RUSTFLAGS:'--sysroot=/tmp/other-rust'},
    {CARGO_ENCODED_RUSTFLAGS:'--sysroot\x1f/tmp/other-rust'},
    {[`CARGO_TARGET_${hostTarget.toUpperCase().replace(/-/g,'_')}_RUSTFLAGS`]:'--sysroot /tmp/other-rust'},
    {CARGO_BUILD_RUSTFLAGS:'--sysroot=/tmp/other-rust'},
  ]) {
    await assert.rejects(() => runTauriCommand(['build'], {env:{...process.env,...env},verify,run}), /may override the reviewed Rust sysroot/);
  }
  await assert.rejects(() => runTauriCommand(['build','--','--sysroot=/tmp/other-rust'], {verify,run}), /may not override the reviewed Rust sysroot/);
  await assert.rejects(() => runTauriCommand(['build','--','-Z','build-std'], {verify,run}), /replaces the verified standard library/);
  await assert.rejects(() => runTauriCommand(['build','--','--config','build.rustflags=["--sysroot=/tmp/other-rust"]'], {verify,run}), /may override the reviewed Rust sysroot/);
  assert.throws(() => prepareTauriRelease(['build','--','--config',`target.${hostTarget}.rustflags=["--sysroot=/tmp/other-rust"]`], {verify}), /may override the reviewed Rust sysroot/);
  assert.throws(() => prepareTauriRelease(['build','--','-C','link-arg=--sysroot=/tmp/other-linker-sysroot'], {verify}), /may not override the reviewed Rust sysroot/);
  assert.throws(() => prepareTauriRelease(['build','--','--config','unstable.build-std=true'], {verify}), /replaces the verified standard library/);
  fixture(root => {
    mkdirSync(resolve(root,'.cargo'),{recursive:true});
    writeFileSync(resolve(root,'.cargo/config.toml'),'[build]\nrustflags = ["--sysroot", "/tmp/other-rust"]\n');
    return assert.rejects(() => runTauriCommand(['build'], {env:{...process.env,CARGO_HOME:resolve(root,'empty-cargo-home')},cwd:root,verify,run}), /may override the reviewed Rust sysroot/);
  });
  fixture(root => {
    mkdirSync(resolve(root,'.cargo'),{recursive:true});
    writeFileSync(resolve(root,'.cargo/config.toml'),`[target.${hostTarget}]\nrustflags = ["--sysroot=/tmp/other-rust"]\n`);
    return assert.rejects(() => runTauriCommand(['build'], {env:{...process.env,CARGO_HOME:resolve(root,'empty-cargo-home')},cwd:root,verify,run}), /may override the reviewed Rust sysroot/);
  });
  fixture(root => {
    mkdirSync(resolve(root,'.cargo'),{recursive:true});
    writeFileSync(resolve(root,'.cargo/config.toml'),`[target.'cfg(target_os = "not-a-supported-os")']\nrustflags = ["--sysroot=/tmp/other-rust"]\n`);
    assert.doesNotThrow(() => assertNoAlternativeSysroot({env:{...process.env,CARGO_HOME:resolve(root,'empty-cargo-home')},cwd:root,target:hostTarget}));
  });
  fixture(root => {
    mkdirSync(resolve(root,'src-tauri'),{recursive:true});
    writeFileSync(resolve(root,'src-tauri/release-cargo.toml'),'[build]\nrustflags = ["--sysroot=/tmp/other-rust"]\n');
    assert.throws(() => prepareTauriRelease(['build','--','--config','release-cargo.toml'], {env:{...process.env,CARGO_HOME:resolve(root,'empty-cargo-home')},cwd:root,verify}), /may override the reviewed Rust sysroot/);
  });
  assert.equal(verified,false,'alternative sysroot must stop before toolchain verification or Tauri launch');
  assert.equal(launched,false);

  verified = false;
  const allowedEnv = {...process.env,RUSTFLAGS:'-C target-cpu=native'};
  await runTauriCommand(['build','--','--locked'], {env:allowedEnv,verify,run});
  assert.equal(allowedEnv.TAURI_ENV_TARGET_TRIPLE,hostTarget);
  assert.equal(verified,true);
  assert.equal(launched,true);
  assert.doesNotThrow(() => assertNoAlternativeSysroot({env:{...process.env,RUSTFLAGS:'-C target-cpu=native'},args:[],target:hostTarget}));
  assert.doesNotThrow(() => prepareTauriRelease(['build','--','--locked'], {env:{...process.env,RUSTFLAGS:'-C target-cpu=native'},verify}));
});

test('packaged validation supports explicit Linux and preserves Windows and macOS entry points', () => fixture(root => {
  const scripts = resolve(root, 'app/scripts/notices');
  mkdirSync(scripts, { recursive: true });
  for (const file of ['policy.mjs', 'validate.mjs']) {
    copyFileSync(new URL(`../scripts/notices/${file}`, import.meta.url), resolve(scripts, file));
  }
  const license = 'Synthetic MNO license';
  writeFileSync(resolve(root, 'LICENSE'), license);
  const generated = resolve(root, 'app/src-tauri/notices');
  const packaged = resolve(root, 'Extracted.app/Contents/Resources/notices');
  const component = { name: 'fixture', version: '1', expression: 'MIT', selected: ['MIT'], texts: ['Synthetic notice'] };
  function writeBundle(dir, target) {
    mkdirSync(dir, { recursive: true });
    writeFileSync(resolve(dir, 'inventory.json'), JSON.stringify({ target, components: [component] }));
    writeFileSync(resolve(dir, 'THIRD-PARTY-NOTICES.html'), '<pre>Synthetic notice</pre>');
    writeFileSync(resolve(dir, 'source-checksums.json'), '[]');
  }
  function check(expectedError, ...args) {
    const result = spawnSync(process.execPath, [resolve(scripts, 'validate.mjs'), ...args], { encoding: 'utf8' });
    if (expectedError) {
      assert.equal(result.status, 1, result.stderr);
      assert.match(result.stderr, expectedError);
    } else {
      assert.equal(result.status, 0, result.stderr);
    }
  }
  for (const target of ['aarch64-apple-darwin', 'x86_64-pc-windows-msvc', 'x86_64-unknown-linux-gnu']) {
    writeBundle(generated, target);
    writeBundle(packaged, target);
    if (target === 'aarch64-apple-darwin') {
      check(null, resolve(root, 'Extracted.app'));
    } else if (target === 'x86_64-pc-windows-msvc') {
      check(null, '--resources', packaged);
    } else {
      const args = ['--resources', packaged, target];
      check(/ENOENT.*LICENSE/, ...args);
      writeFileSync(resolve(generated, 'LICENSE'), license);
      writeFileSync(resolve(packaged, 'LICENSE'), 'Changed license');
      check(/Linux resource LICENSE differs/, ...args);
      writeFileSync(resolve(packaged, 'LICENSE'), license);
      check(null, ...args);
      check(/Expected generated and packaged target/, '--resources', packaged);
      writeBundle(packaged, 'x86_64-pc-windows-msvc');
      check(/Expected generated and packaged target/, ...args);
    }
  }
}));

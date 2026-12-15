# C11a Windows release candidate

For the current internal milestone, see [C11 Stage 4](#c11-stage-4). Earlier
plans and release decisions below describe their respective milestones.

Use source commit `7ae3313677e6c4b45b9742365bcf7567e5ceac67` on
`codex/cross-platform-ci`. The C11a documentation commit adds
instructions only. This review prepared the build procedure. No candidate
binary was built or inspected.

| Identity | Value |
| --- | --- |
| Candidate label | Windows RC1 |
| Recommended filename | `My-Nature-Observations-0.1.0-windows-x64-rc1-7ae3313-setup.exe` |
| Embedded identity | My Nature Observations, version `0.1.0`, ID `org.mynatureobservations.app` |
| Packaging | Unsigned current-user NSIS, `x86_64-pc-windows-msvc`, default features |

Keep the version and identifier in the package unchanged. The candidate
suffix belongs to the filename and build record. Windows still treats
this build as version `0.1.0` for installer maintenance. An older
Windows test installer with that same version does not establish a
distinct-version upgrade. The existing macOS artifact and release are
outside this candidate.

## Local build on Windows 11 x64

Use a short local checkout path and the reviewed x64 MSVC v143
`14.43.34808` environment with a Windows SDK. In a non-elevated
Command Prompt, initialize it using the installed Build Tools path:

```bat
call "<Build Tools installation path>\VC\Auxiliary\Build\vcvarsall.bat" x64 -vcvars_ver=14.43
echo %VCToolsVersion%
echo %WindowsSDKVersion%
where cl
where link
where rc
```

Verify Node.js `26.12.1` x64 with its npm, Rust `1.99.1` for the
MSVC x64 host and commit `58cf8f9c35b355199727627d07ae34a4e2846d67`,
and `cargo-about 0.9.3`. Run each command only after the preceding one
succeeds. Stop on a dirty checkout or toolchain mismatch.

```bat
cd /d C:\src\mno
git status --short
git fetch origin codex/cross-platform-ci
git switch --detach 7ae3313677e6c4b45b9742365bcf7567e5ceac67
git rev-parse HEAD
git status --short
set "RUSTUP_TOOLCHAIN=1.99.1-x86_64-pc-windows-msvc"
rustc -vV
node --version
node -p process.arch
npm.cmd --version
cargo about --version
```

This frozen RC1 source revision remains paired with Rust 1.99.1 and upstream
compiler commit `58cf8f9c35b355199727627d07ae34a4e2846d67`. The current CI
release baseline applies to current source. The `windows-rc1` job has its own
1.99.1 environment pin and checks both version and compiler commit before
building this older source.

If needed, install the pinned notice generator with
`cargo install cargo-about --version 0.9.3 --locked --features cli`.
From the checkout, build locally:

```bat
cd /d C:\src\mno\app
npm.cmd ci
npm.cmd run i18n:compile
npm.cmd run tauri build -- --ci --no-sign --target x86_64-pc-windows-msvc --bundles nsis --config src-tauri/tauri.windows-test.conf.json -- --locked
```

The pre-build hook builds the frontend and generates the Windows license
and notice resources. The npm lockfile pins Tauri CLI 2.12.2. The output
is under `app/src-tauri/target/x86_64-pc-windows-msvc/release/bundle/nsis/`.
Identify the newly generated setup executable and copy it to a local
candidate folder under the recommended name. Use the existing workflow
as the verification reference. Its upload step creates a downloadable
artifact on a public repository, so keep this preparation local.
[Windows configuration](../../app/src-tauri/tauri.windows-test.conf.json)
· [Packaging workflow](../../.github/workflows/ci.yml)

## Verify the exact candidate

1. Record the source commit, embedded version, bundle ID, target and
   actual toolchain versions. Check the generated
   `release/nsis/x64/installer.nsi` for the current-user install mode
   and bundle ID. Verify PE machine `0x8664` and the product name and
   version of the extracted `app.exe`, following the packaging workflow.
2. Extract the renamed candidate into an empty temporary directory
   with 7-Zip. From `app/`, run
   `node scripts/notices/validate.mjs --resources "<extracted notices directory>"`
   and
   `node scripts/verify-nsis-executable.mjs "<release app.exe>" "<extracted app.exe>"`.
   Inspect the generated NSIS license reference and
   `src-tauri/notices/WINDOWS-INSTALLER-LICENSE.txt` for the MIT text
   and reviewed runtime terms. During desktop acceptance, verify the
   installer license page and About MNO's offline notices.
3. Run `Get-FileHash -Algorithm SHA256 -LiteralPath "<candidate path>"`
   and `Get-AuthenticodeSignature -FilePath "<candidate path>"`.
   Record the hash alongside the exact filename and confirm
   `NotSigned` for this candidate. Use the same bytes for the next check.
4. Download the exact file through a browser from an approved test
   location. Verify the downloaded SHA-256. In an isolated standard-user
   Windows 11 x64 profile, capture any warning or policy block and the
   WebView2 state. Install for the current user and check startup, a
   synthetic journal save/reopen, and the presence of Backup and Restore.
   Reuse [C9h](MNO_C9_Windows_Quality_Readiness_Review.md#c9h-default-windows-restore)
   and [C10b](MNO_C10_Windows_Installation_Data_Preservation_Review.md#c10b-desktop-acceptance)
   evidence for the longer Restore and maintenance flows.
5. Track a genuine increasing-version upgrade separately once two
   approved versions exist. Require that test before claiming upgrade
   support. See the [C10 preservation plan](MNO_C10_Windows_Installation_Data_Preservation_Review.md#minimal-windows-desktop-acceptance-plan).

## Release decision

The reviewed package configuration, Windows notices pipeline and prior
desktop results support an unsigned preview for Windows 11 x64 if the
exact candidate passes package and browser-download acceptance on the
intended Windows security policy. No new packaging defect was found
in this review. A failed notices or identity check, unexpected
journal behavior, or a policy block on the intended installation path
must be resolved before distribution for that audience. A successful
local launch alone does not establish download or security-policy
behavior.

Use the [Windows installation guide](../MNO_Windows_Installation.md)
as the user-facing companion. No release, tag or installer is created
by this preparation.

## C11c browser-download acceptance

The local RC1 passed package verification and standard-user installation
in `MNO-Test`, preserved the synthetic journal, and passed save/reopen and
Backup, Export and Restore visibility checks. Its SHA-256 is
`4142C6A3C66DDE1E7E17A65BCAF5B0FDB34DF9A65015A57E2477F7232616A693`.
That hash identifies the local installer only.

The manual Windows RC1 job in the registered [CI workflow](../../.github/workflows/ci.yml)
always checks out `7ae3313677e6c4b45b9742365bcf7567e5ceac67`.
It builds the unsigned default-feature NSIS package, verifies its
identity, packaged executable, installer license and notices, and logs
the hash of the installer it built. It uploads
`mno-windows-x64-rc1-7ae3313` for three days with the installer,
`SHA256SUMS.txt` and `BUILD-INFO.json`. The repository is public and
repository readers can download the artifact.

Select **CI** in Actions, choose `codex/cross-platform-ci`, and run
with scope `windows-rc1-browser`. The workflow is already registered
on the default branch. The RC1 job is defined on the development
branch and runs only for this manual scope.

```sh
gh workflow run ci.yml --ref codex/cross-platform-ci -f scope=windows-rc1-browser
```

1. From the run's **Artifacts** section, download the ZIP through a normal
   browser and extract it. Record any browser download warning.
2. In PowerShell in the extracted directory, verify the workflow-built
   bytes and check the embedded metadata:

   ```powershell
   $installer = '.\My-Nature-Observations-0.1.0-windows-x64-rc1-7ae3313-setup.exe'
   $expected = ((Get-Content .\SHA256SUMS.txt -Raw).Trim() -split '\s+')[0]
   if ((Get-FileHash -LiteralPath $installer -Algorithm SHA256).Hash -ne $expected) {
       throw 'Installer checksum mismatch'
   }
   Get-Content .\BUILD-INFO.json
   (Get-Item -LiteralPath $installer).VersionInfo | Select-Object ProductName, ProductVersion
   Get-AuthenticodeSignature -FilePath $installer | Select-Object Status
   ```

   Expect My Nature Observations, version 0.1.0 and `NotSigned`.
   Check the manifest's pinned commit, x64 target and bundle identifier.
   Compare against the workflow manifest, even if the locally built RC1
   has a different hash. Byte-identical reproducibility is unverified.
3. Install as the standard user `MNO-Test` with only synthetic data.
   Record SmartScreen or policy warnings. If security policy blocks
   installation, stop and record it with protections left enabled.
4. Open the journal and verify Backup, Export and Restore are present.
   If needed, save and reopen one synthetic entry. Record the run,
   installer hash, Windows version and outcome.

A browser download of an Actions ZIP and subsequent extraction can
produce different security behavior from a standalone EXE downloaded
from GitHub Releases. Verify the final public download path separately
before treating its security behavior as established.

## C11d Windows 0.1.0 Preview release review

### C11c desktop acceptance — PASS

[Actions run 42515457927](https://github.com/MyNatureObservations/my-nature-observations/actions/runs/42515457927)
completed successfully. The tester downloaded the Actions ZIP through a
browser without browser warnings, extracted it, and verified the installer
against the workflow checksum. Windows SmartScreen displayed its blue
protection warning. The tester explicitly chose **Run anyway**. Installation
under the disposable standard-user `MNO-Test` account succeeded, MNO
launched normally, the existing synthetic journal remained available,
and Settings offered Backup, Export and Restore.

| Candidate identity | Verified value |
| --- | --- |
| File | `My-Nature-Observations-0.1.0-windows-x64-rc1-7ae3313-setup.exe` |
| Source | `7ae3313677e6c4b45b9742365bcf7567e5ceac67` |
| Package | My Nature Observations `0.1.0`, ID `org.mynatureobservations.app`, unsigned Windows x64 current-user NSIS |
| Workflow-built and browser-tested SHA-256 | `FFA81CB8AF9A83E66DA5924A65BC739987AD33033885444FB94B4952A2CD6856` |

This is the Actions-built installer. The earlier local RC1 has a
different checksum and remains separate evidence. The workflow verified
the packaged executable, staged and packaged installer license, and
extracted third-party notices. The browser test covered the Actions ZIP.
The standalone EXE download from GitHub Releases remains untested.

### Readiness decision

- **Verified.** [C9](MNO_C9_Windows_Quality_Readiness_Review.md) records
  default Windows Restore, restart admission, persistent edits and
  rejection of a malformed backup without losing access to the journal.
  [C10b](MNO_C10_Windows_Installation_Data_Preservation_Review.md#c10b-desktop-acceptance)
  records byte preservation across same-version reinstall and
  uninstall/reinstall with data deletion unchecked. Blocked-startup
  Recovery has separate scoped desktop evidence in the
  [C7 review](MNO_C7_Generation_Recovery_Review.md).
- **Acceptable preview limitations.** Scope the preview to Windows 11 x64.
  Open Import is unavailable. Setup may need internet access to obtain
  WebView2 when missing. The unsigned installer can trigger SmartScreen
  or be blocked by local policy. Disclose the observed warning and leave
  Windows protections enabled. The desktop tests did not cover data
  deletion, a distinct-version upgrade or crash and power-loss durability.
  Withhold upgrade support claims until two approved versions are tested.
- **Publication prerequisites.** Select and retain the exact accepted
  executable and manifest before the Actions artifact expires. Confirm
  the hash of the file selected for upload and obtain explicit approval.
  No implementation blocker is identified for a scoped unsigned preview.
  Verify the eventual standalone download separately. A policy block on
  that path for the intended audience requires a distribution decision.

### Publication checklist

- [x] Retain the browser-tested Actions executable and checksum manifest
  locally. Match the SHA-256 above before selecting it for publication.
  If the exact bytes are unavailable, treat any replacement as a new
  candidate and verify it.
- [x] Prepare Windows preview release notes covering Windows 11 x64,
  unsigned SmartScreen behavior, WebView2, Open Import unavailability
  and the unverified distinct-version upgrade path. Include the exact
  filename and full SHA-256, and link the
  [Windows installation guide](../MNO_Windows_Installation.md).
- [x] Verify that the Windows publication plan leaves the existing macOS
  v0.1.0 release, tag and assets untouched.
- [x] Obtain explicit user approval before any publication work.
- [x] At the approved publication step, verify the standalone browser
  download hash and record its security behavior on Windows 11. Reuse
  the existing functionality and preservation evidence.

The publication and standalone download results are recorded in C11h below.

## C11e publication preparation

At C11e preparation, GitHub listed one published pre-release, the macOS
`v0.1.0` at `1bf9bd150d3a187bd5002805b684d2ec989f96af`, with
`My.Nature.Observations_0.1.0_aarch64.dmg`. Use a separate Windows
pre-release titled **My Nature Observations 0.1.0 — Windows Preview**,
with a proposed tag `v0.1.0-windows-preview` at the accepted source
`7ae3313677e6c4b45b9742365bcf7567e5ceac67`. Separate tags keep GitHub's
source archives aligned with each platform's binary and preserve the
existing macOS release. The separate tag was later created in C11f.

The accepted executable, `SHA256SUMS.txt` and `BUILD-INFO.json` were
retained locally from Actions run `42515457927`, artifact
`mno-windows-x64-rc1-7ae3313`. The executable hash matched the checksum
manifest, build metadata and the C11d acceptance record. Keep those
exact bytes. No rebuild is needed.

- [x] Obtain explicit approval for publication and the separate Windows
  tag and pre-release.
- [x] Recheck the retained
  `My-Nature-Observations-0.1.0-windows-x64-rc1-7ae3313-setup.exe`
  against `FFA81CB8AF9A83E66DA5924A65BC739987AD33033885444FB94B4952A2CD6856`.
- [x] Use the existing workflow evidence for bundled installer license
  and offline third-party notices. Upload the exact installer and
  checksum manifest only to the approved Windows pre-release.
- [x] Use the [draft release notes](MNO_Windows_0.1.0_Preview_Release_Notes.md)
  and link the [Windows installation instructions](../MNO_Windows_Installation.md).
- [x] Confirm the existing macOS `v0.1.0` release, tag and DMG remain intact.
- [x] After approved publication, download the standalone EXE through
  a browser, match the accepted SHA-256 and record Windows security
  behavior. The Actions ZIP acceptance does not cover this download path.

## C11h publication closeout

**COMPLETE — C11g passed on the final public distribution path.**
[Windows 0.1.0 Preview](https://github.com/MyNatureObservations/my-nature-observations/releases/tag/v0.1.0-windows-preview)
is a separate public GitHub pre-release. Tag `v0.1.0-windows-preview`
points to `7ae3313677e6c4b45b9742365bcf7567e5ceac67`. The published
macOS `v0.1.0` release remains unchanged.

On Windows 11 the tester downloaded the standalone installer directly
from the release using Microsoft Edge. Edge displayed a SmartScreen
reputation warning for the uncommon, unsigned executable. The tester
chose **Keep anyway**, and the downloaded
`My-Nature-Observations-0.1.0-windows-x64-rc1-7ae3313-setup.exe` matched
the accepted SHA-256:

`FFA81CB8AF9A83E66DA5924A65BC739987AD33033885444FB94B4952A2CD6856`

Setup launched without additional warnings and installed successfully
under the disposable standard-user `MNO-Test` account. MNO launched
normally, the existing synthetic journal remained available, and
Settings offered Backup, Export and Restore.

The earlier Actions ZIP test showed no browser warning, but Windows
SmartScreen warned at launch and the tester chose **Run anyway**.
The standalone release test warned in Edge at download and showed no
additional warning at launch. These observations apply to the tested
environment. Reputation and local policy can produce different results.

The preview remains scoped to Windows 11 x64. The installer is unsigned
and local policy may block it. Open Import remains unavailable. Setup
may need internet access if WebView2 is missing. Distinct-version
upgrades, uninstall with app-data deletion selected, and exhaustive
crash and physical power-loss behavior remain outside acceptance.
See the [current Windows installation guide](../MNO_Windows_Installation.md).

## Windows 0.4.0 — Stage 1 closeout, 4 December 2026

**Stage 1 — Basic Windows upgrade: PASS.** The project owner accepted both
installation paths described below. This acceptance covers the core journal
on Windows 11 x64 under the local standard-user account `MNO-Test`.

### Initial package and blank window

The original internal Windows 0.4.0 x64 package was built from
`d9d02f8a71a41ce4324cd4b9426c139d0a7303cd`. The file was
`My-Nature-Observations-0.4.0-windows-x64-internal-d9d02f8-setup.exe`
(5,968,097 bytes, SHA-256
`660BFC5086A1CA99F3BDE28BAB81C469CE4F0EF3359D89E8ED264D75E5634D0C`).
After an upgrade from the official 0.1.0 Preview with application data
retained, 0.4.0 opened a window with the app background but no visible UI.
The symptom persisted after reopening. Journal condition remained
unverified at that point.

Paraglide reported a `PluginImportError` with `fetch failed` for the
Inlang message-format plugin at the jsDelivr `@latest` URL. It still
reported successful compilation and emitted an empty translation export
index. Vite warned that `database_checking` was undefined and continued
the build. The defective executable contained the generated module in
which the first view called `(void 0)(...)` while rendering its journal
status. That call throws before a database response is needed. A later
probe with the same Node version reproduced `ENOTFOUND` in the
network-restricted environment and returned HTTP 200 with network access.
The original log did not capture the underlying network error code.

### Build corrections and technical verification

- Locked the message-format plugin to the local npm package at `4.6.0`
  and retained Paraglide `2.27.0` and its SDK `4.0.3`. Language compilation
  now replaces the generated output. Validation checks matching English
  and Swedish keys, the generated function exports and both translations
  of `database_checking`. The shared build requires compilation,
  validation and `svelte-check` before Vite.
- Added LF checkout rules for `app/src/` and `app/tests/`, preserving the
  byte-for-byte rule for checksum-pinned license evidence. Updated the
  release-version test to use `\r?\n` between the package name and version
  in `Cargo.lock`.
- In the disposable Windows checkout with the system's
  `core.autocrlf=true`, all 176 frontend files covered by the rules had LF,
  `Cargo.lock` retained CRLF and all 42 license evidence files matched their
  Git blobs byte for byte. `npm ci`, language validation and the frontend
  build passed. The full frontend suite passed in one run with **726 passed
  and 0 failed**.
- [PR #39](https://github.com/MyNatureObservations/my-nature-observations/pull/39)
  contained the three fixes in separate commits. The
  [PR CI run](https://github.com/MyNatureObservations/my-nature-observations/actions/runs/47309101181)
  passed for head `c37245618d23cfdd8af94a5f1f5dece09aae7f2e`.
  The merge commit and corrected build source are
  `bb733da0ae417b58924ac4b65b0fdaa21ff1464a`.

### Corrected internal package

| Item | Verified value |
| --- | --- |
| File | `My-Nature-Observations-0.4.0-windows-x64-internal-bb733da-setup.exe` |
| Size | 6,017,147 bytes |
| SHA-256 | `544951E31CD4C8E3932B73AB2058361F6F1923BF2017A9E19A29F67A03F491B4` |
| Embedded identity | My Nature Observations `0.4.0`, app ID `org.mynatureobservations.app` |
| Installer and target | Unsigned NSIS, `currentUser`, `x86_64-pc-windows-msvc` |
| Build host | Windows 11 Home 26H2, build `26300.9974`, x64 |
| Toolchain | Node.js `26.12.1` x64, npm `11.20.0`, Rust and Cargo `1.99.1`, Visual Studio Build Tools 2026 `18.11.3`, MSVC v143 `14.43.34808`, Windows SDK `10.0.26100.0`, Tauri CLI `2.12.2`, `cargo-about 0.9.3` |
| Local evidence | `app/src-tauri/target/mno-bb733da-nsis-build.log` and `app/src-tauri/target/windows-internal/` |
| Shared test copy | `C:\Users\Public\Documents\MNO-Upgrade-Test`; its SHA-256 matched the original |

Commands from `app`, in Command Prompt initialized with
`vcvarsall.bat x64 -vcvars_ver=14.43` and
`RUSTUP_TOOLCHAIN=1.99.1-x86_64-pc-windows-msvc`:

```bat
npm.cmd ci
npm.cmd run tauri build -- --ci --no-sign --target x86_64-pc-windows-msvc --bundles nsis --config src-tauri/tauri.windows-test.conf.json -- --locked
```

The build validated 877 translation functions. `svelte-check` reported
zero errors and warnings. Vite, Tauri and NSIS completed without
`IMPORT_IS_UNDEFINED` warnings. Checks against the executable extracted
with 7-Zip `26.05` verified the x64 PE machine, product version and name,
the expected NSIS executable patch, the installer license and the
packaged third-party notices. All 112 frontend files and all 40 index
references were present in the executable. The packaged initial view
calls the generated `database_checking` function with both locales
available. The earlier installer and build log were retained with their
original checksums. The corrected package remains internal.

### Owner-reported manual acceptance

Both tests below were performed by the project owner on **4 December 2026**
on **Windows 11 x64**, as the local standard user **`MNO-Test`**. These
results are manual observations, separate from the CI, build and package
checks above.

**Test A — PASS.** The owner reinstalled the corrected 0.4.0 over the
defective 0.4.0 with application data retained. The app opened normally.
Journal text, title, date, photo, caption, saved place and place register
were preserved. Editing and saving worked, the changes persisted after
restart, and the owner created a backup after the test.

**Test B — PASS.** The owner isolated Test A's app data by renaming it,
uninstalled the app and installed the
[official 0.1.0 Preview](https://github.com/MyNatureObservations/my-nature-observations/releases/tag/v0.1.0-windows-preview).
The clean install opened an empty journal. The owner created the synthetic
entry `C11 – Windows Upgrade Test B` with a photo, caption and the saved
place `C11 – Testplats B`. Saving and reopening in 0.1.0 worked, and the
owner created a backup before upgrading directly to the corrected 0.4.0
using the recommended installer flow, with application-data deletion
left unchecked. The app opened normally. Journal text, title, date, photo,
image placement, caption, saved place and place register were preserved.
Editing and saving in 0.4.0 worked, and the changes persisted after restart.

### Remaining work on Windows and Linux

The goal is functional parity with macOS 0.4.0. Stages 2–4 now cover
Windows and Linux in parallel. Preserve macOS functionality and data
protection, and include macOS in relevant regression tests at every
remaining stage. Follow the
[cross-platform development principle](MNO_Development_Production_Environments.md#cross-platform-development-principle).

| Stage | Status and scope |
| --- | --- |
| 1 — Basic Windows upgrade | **PASS.** Same-version replacement and the direct upgrade from the published 0.1.0 Preview passed the core-journal checks above. |
| 2 — Shared protected schema upgrade | **COMPLETE / PASS.** Stage 2E closed in [Step 199B](#step-199b-formal-milestone-closure). The agreed scope was to adapt and verify the shared protected transition from schema 4 to 13 on Windows and Linux. The bird module stayed disabled on both platforms throughout this stage. |
| 3 — Bird module and eBird | **Next, subject to owner review.** Adapt the platform gates and verify the existing bird and eBird functionality on Windows and Linux. The module remains optional and off by default. |
| 4 — Full functional parity and release preparation | Adapt Open Import for Windows and Linux, verify the remaining features against macOS 0.4.0, review security and packaging, and prepare public releases for both platforms. |

The bird module and Open Import are intentionally unavailable in this
Windows build, as expected under the existing platform gates. The
bird module is gated by target platform as well as schema readiness and
user activation. Open Import has its own macOS platform gate. Stage 1
acceptance covers the existing Windows schema 4 path. Reuse existing
storage, migration, archive and UI logic where possible, and keep each
stage proportionate to its scope.

Carry forward the release review of npm's three reported vulnerabilities
(one low, one moderate and one high), Vite's large-chunk warning, the 28
Rust warnings including an unreachable statement, and Tauri's
macOS-related warning about the app ID ending in `.app`. The internal
package was intentionally unsigned. Review signing, SmartScreen and the
intended public download path before publication.

### Stage 2 — Schema 13 implementation decisions

Schema 13 is the common active journal schema for macOS, Windows and
Linux. All three share the schema 4–12 upgrade steps, SQLite copy, content
proofs and independent source retention. macOS retains its existing
publication order and Linux uses the same publication path with its native
sync barriers. Windows retains its local NTFS constraints and uses its
verified generation selection protocol. The selected journal is the source
when a selection exists. A schema-4 Restore generation must complete its
existing verification and acknowledgement before its schema upgrade.

Windows Restore accepts backup format 5/schema 4 and format 14/schema 13.
Linux verification initially covers local filesystems in the existing
Fedora and Ubuntu environments. Full Linux Restore remains in Stage 4.
Birds, eBird and Open Import retain their existing gates on Windows and
Linux. Physical power-loss durability is outside the evidence from
process-interruption tests.

#### Protected recovery and rollback

Quit all MNO processes. Keep the entire current journal directory, generation
records, pre-upgrade backup and retained source files. For an interrupted
operation, let the current application check those files through ordinary
startup or its supported Recovery path before considering manual recovery.
Keep a blocked directory intact for inspection.

For Linux manual recovery, use the completed independent source at
`backups/bird-schema-upgrade/<operation>/schema<N>.sqlite` under the journal
root, or a separately verified compatible pre-upgrade backup. For a Windows
generation upgrade, the same relative path is under the source generation.
Identify the source by the operation, source schema and recorded checksum
where available. On a working copy, open SQLite read-only and check that
`PRAGMA user_version` matches the expected source schema and
`PRAGMA integrity_check` returns `ok`. Put the copied source under
the name `mno.sqlite` in a separate, otherwise empty journal directory. Use
an isolated user account or the documented DEV profile mechanism to keep the
original profile separate, and verify the journal in a compatible MNO version
before use. If the retained copy is missing, incomplete or
ambiguous, stop and preserve the evidence for review.

To return to an older application version, use a backup or retained source
whose schema that exact version supports. Verify it in isolation before using
it as the journal. Keep the upgraded journal separately. There is no
automatic schema downgrade, and edits made after the upgrade do not
automatically carry over to the older copy.

### Stage 2D — Fedora automated verification, 8 December 2026 — PASS

Fedora Linux 45 KDE Plasma x86_64 exposed a compiler-probe compatibility
failure with Rust and Cargo 1.100.0. Cargo moved intermediate artifacts into
per-build-unit directories. The journal-content test had searched beside its
test executable for dependency `.rlib` files, selecting among candidates by
modification time. It failed before reaching its compiler assertions.

[PR #41](https://github.com/MyNatureObservations/my-nature-observations/pull/41)
migrated twelve test files to a shared test-only helper. The helper uses
`cargo check --locked --message-format=json` with a temporary manifest and
a copy of the project lockfile, leaving direct and transitive artifact
selection to Cargo. Each case has a unique probe source and Cargo target
identity to prevent reuse of a previous result. The actual API extracts,
stubs, positive controls, negative cases and platform gates were preserved.
All 235 negative cases now require the expected diagnostic and a primary
span at the intended operation in the correct probe file. Review also
added an explicit test for the right diagnostic at the wrong operation,
checked and documented manifest projection preconditions, and documented
that inherited rustc path remapping can prevent verification of probe file
identity. Production behavior, permanent manifests, lockfiles, external
dependencies and CI configuration were unchanged.

The initial PR run found one Windows-only failure in the synthetic manifest
test. Windows had already passed the real manifest projection used by the
journal and diagnostic probes. The test converted LF to CRLF directly on an
embedded manifest that could already contain CRLF, producing CRCRLF. The
correction normalizes the synthetic input to LF first and derives CRLF from
that version. Both projections are compared with the projection of the
original embedded manifest. The projection implementation was unchanged.

#### Verification evidence

- Local Fedora with isolated synthetic fixtures on writable Btrfs passed
  all four targeted C11 schema-13 cases, 726 frontend tests and 35 selected
  Rust integration tests. The full revised library suite passed with
  495 passed, 0 failed and 2 intentionally ignored. The final CRLF-only
  correction passed the targeted helper and journal tests, including the
  manifest test with separately embedded LF and CRLF originals. The
  applicable locked all-targets, Rust formatting and diff checks passed.
- The [final ordinary PR CI run](https://github.com/MyNatureObservations/my-nature-observations/actions/runs/48125686281)
  passed all four ordinary jobs. Windows passed the manifest projection,
  journal and diagnostic tests. All twelve macOS-gated compiler test
  functions passed in their native CI job. The shared frontend job passed
  726 tests with zero failures or skips. The macOS arm64 package and
  offline notices checks passed. The three manual Windows jobs were
  skipped by their workflow conditions.

| CI platform | Rust library passed / failed / ignored | Selected integration passed / failed / ignored | Library suite |
| --- | ---: | ---: | ---: |
| macOS | 1077 / 0 / 2 | 45 / 0 / 0 | 441.54 s |
| Windows 2022 | 412 / 0 / 2 | 37 / 0 / 0 | 142.49 s |
| Ubuntu 24.04 | 495 / 0 / 2 | 35 / 0 / 0 | 32.70 s |

The initial implementation was committed as
[`3d65810`](https://github.com/MyNatureObservations/my-nature-observations/commit/3d658106d916259d6e29dea543a1858fbbc16045).
The CRLF correction and final CI head were
[`16158a7`](https://github.com/MyNatureObservations/my-nature-observations/commit/16158a7eb3176784edc9bf90a14bc3dc47497a0f).
PR #41 was merged in
[`4cba633`](https://github.com/MyNatureObservations/my-nature-observations/commit/4cba633233926b3eb55f926bedc4c8abd942f865).

| macOS CI run | Rust library suite | Whole Tests and checks job |
| --- | ---: | ---: |
| [PR #40](https://github.com/MyNatureObservations/my-nature-observations/actions/runs/47359145596) | 258.95 s | 7:14 |
| [PR #41, first run](https://github.com/MyNatureObservations/my-nature-observations/actions/runs/48118016416) | 490.29 s | 11:55 |
| [PR #41, final run](https://github.com/MyNatureObservations/my-nature-observations/actions/runs/48125686281) | 441.54 s | 10:56 |

The final library suite took 182.59 s longer than PR #40. The job
finished within its 30-minute limit and showed no resource failure.
The logs do not isolate the cost of each probe. A separate follow-up can
measure whether sharing a compatible dependency cache across probes
reduces repeated cold builds while keeping probe sources and Cargo
targets isolated. This work introduced no further cache optimization.

Fedora automated verification is complete. Fedora KDE manual acceptance and
the internal Fedora RPM verification are recorded below. Stage 2 remains
open for macOS regression verification. Ubuntu verification is recorded below.

### Stage 2E — Windows manual acceptance, 8 December 2026 — PASS

The owner completed manual acceptance on Windows 11 x64 under the local
standard account `MNO-Test`, using the synthetic schema-4 journal from
Stage 1, Test B. The results and technical evidence below are based on
the owner's observations and reported PowerShell output.

| Item | Accepted value |
| --- | --- |
| Application | MNO 0.4.0 |
| Build commit | `de8f0276e3d3bd0d4cab3f5b7de2681315361cd7` |
| Internal installer | `My-Nature-Observations-0.4.0-windows-x64-internal-de8f027-setup.exe` |
| Installer SHA-256 | `5AB1623D72EAC8B5DFC0235D2B46C90C6075B53347DEEA05A997096451F4916D` |

#### Acceptance checklist

All 16 checks passed. The owner reported no deviations or blockers.

1. Build and verify the internal installer.
2. Check the existing synthetic journal.
3. Confirm schema 4 and create a backup before upgrade.
4. Install over the previous internal Windows 0.4.0.
5. Complete the protected upgrade from schema 4 to 13.
6. Confirm preservation of existing journal data.
7. Verify the selected generation and independent protected source copy.
8. Edit journal text.
9. Edit photograph size, placement and caption, the saved place and weather.
10. Restart and confirm the edits persist.
11. Verify the database and generation selection after editing and restart.
12. Create a backup from schema 13.
13. Create an Open Export from schema 13.
14. Restore a schema-4 backup and complete the protected upgrade.
15. Restore a schema-13 backup without another migration.
16. Complete final Windows acceptance and confirm the feature gates below.

#### Reported technical evidence

| Database or state | Generation or migration operation | SHA-256 |
| --- | --- | --- |
| Original schema-4 database and independent protected source copy | Migration `2a866dc7-d7e2-495c-bc8a-e061ffe506e3` | `635D607AB4533994281C22C63B6221BB77B6F3194BDEA7B0EB73A08CA19FECE7` |
| First schema-13 generation at publication | `6a781814-3c14-4418-96e6-7fdb8230d709` | `30BA0EB6435B23F55D10E18ED0005337EFB6493C84729E6F4C88AE7ABBC49DB5` |
| First schema-13 generation after editing and restart | `6a781814-3c14-4418-96e6-7fdb8230d709` | `1447496B4E76DCF3A912FA1FA3DBC46C05A221EDA9C4A815FA8A527A3BFE1C30` |
| Restored schema-4 database and its byte-identical protected source copy | `f9dfc924-a234-4380-bf8b-9fee623b701c` | `3ED07FD7599A12EBBB40434F88B356876B2B96D97054D401380D5760F39F1375` |
| Schema-13 generation published after schema-4 Restore | `dc8f69e1-f77a-42fc-b6f0-e75148937b09` | `30BA0EB6435B23F55D10E18ED0005337EFB6493C84729E6F4C88AE7ABBC49DB5` |
| New generation published by schema-13 Restore | `08221b9b-3656-441b-9f47-9faf4c30e8ef` | `2A22BE0EF5950061AC85BDFDBC1252523FAA820081DD2B05D6ECFD850C4C4A6E` |

The original schema-4 database and its independent copy retained their
pre-upgrade SHA-256 throughout the test. The first schema-13 selection
remained unchanged after editing and restart, with no new migration.

Schema-4 Restore triggered migration
`e7e904f0-a59e-4659-a018-c2a89ee85a8f`. Earlier generations and protected
source copies remained unchanged. After schema-13 Restore, the selection
pointed to the newly published generation in phase `admitted` with a
matching `candidate_sha256`. No additional migration ran, and all eight
prior SQLite files retained their checksums.

#### Scope and remaining work

The Birds module, eBird import and Open Import were confirmed to remain
intentionally unavailable on Windows in this stage. Only synthetic data
was used. Physical power loss was outside the test scope. The previously
recorded build warnings and dependency vulnerabilities remain public
release review items. The accepted installer remains internal.

Windows manual acceptance for the 8 December package is complete. The later
macOS regression verification and targeted Windows Rust 1.100.0 acceptance
are recorded below, with the formal Stage 2E decision in Step 199B.

### Stage 2E — Fedora 45 KDE manual acceptance, 9 December 2026 — PASS

The owner completed manual acceptance on Fedora 45 KDE Plasma x86_64 with a
local Btrfs filesystem, using the dedicated standard account `mno-test`.
The results and private test-database evidence below are based on the
owner's reported observations; Codex did not inspect the test user's
private journal files.

| Item | Accepted value |
| --- | --- |
| Application | MNO 0.4.0, installed as `my-nature-observations-0.4.0-1.x86_64` |
| Rust toolchain | Fedora native RPM Rust and Cargo 1.100.0 |
| Build commit | `d0270145a9cbd33b473f3914162992e8530d683a` |
| Internal RPM | `My-Nature-Observations-0.4.0-fedora45-x86_64-internal-d027014.rpm` |
| RPM size / SHA-256 | 7,434,336 bytes / `5ccda775122f53c053a55ac1996a4bc203744264a9cbd40e0009d70fa3fe7154` |
| Official starting package | Fedora 0.1.0 Preview; SHA-256 `5a34415a0f9588b8dc67a34c846b461bdace7cda7b020d5ad0b772b9054df3cb` |

#### Fedora RPM build and package verification

R4A built the RPM from the verified Fedora Rust 1.100.0 profile and checked
the extracted package without installing it as part of package inspection.
RPM metadata, architecture, application executable, desktop integration,
icon, runtime requirements and packaged notice resources were verified.
Offline notice validation passed against the extracted package. The Fedora
compiler-rt 23.1.5 `LICENSE` and `CREDITS` resources were present in the
Fedora-specific notices. The generated RPM and named internal artifact had
identical SHA-256 checksums. Existing build warnings and deferred dependency
security findings remain tracked review items; they were not new manual
acceptance failures.

#### Acceptance checklist

All practical checks passed, with no reported deviations.

1. Installed and started the official Fedora 0.1.0 Preview on Fedora 45.
2. Created a synthetic journal with text, photograph, caption and saved place A.
3. Confirmed the journal persisted after restart and created an ordinary
   backup before upgrade.
4. Verified the original schema-4 database and upgraded the application to
   internal MNO 0.4.0 by RPM.
5. Confirmed normal startup without Recovery or error screens; all eight
   journal preservation checks passed.
6. Confirmed protected migration from schema 4 to schema 13.
7. Continued editing journal text, photograph size and placement, caption,
   saved place and weather; created and selected saved place B while
   retaining place A.
8. Confirmed all eight restart-persistence checks passed.
9. Created an ordinary schema-13 backup without overwriting the earlier
   backup and passed all eight Open Export checks.
10. Recovered the original schema-4 journal using the installed
    production-mode application in an isolated profile; all eleven visual
    recovery checks passed.
11. Passed all ten final ordinary-profile checks.

#### Database and isolated recovery evidence

| Database or state | Migration operation | SHA-256 |
| --- | --- | --- |
| Original schema-4 database and protected source | `6a8cd7ce-8b8b-405b-bd7f-ff452823d092` | `e95fbe411eac7ec18571d812ae1083e60ba22e80d457c8f16e1da90a391e9924` |
| Active schema-13 database immediately after migration | Original migration | `345d06e2708b44ba22812c1759bd9eb9f89956f3957a5584ef9faa862095571a` |
| Active schema-13 database after edits and restart | Original migration | `01b61d93336eaefd6e2e8c3efa46416c94ee679e14082514d48ea01be8caf962` |
| Isolated recovered schema-13 database | `c143d322-15aa-4c67-b309-60853fb4bfc9` | `345d06e2708b44ba22812c1759bd9eb9f89956f3957a5584ef9faa862095571a` |

The original protected source at
`backups/bird-schema-upgrade/6a8cd7ce-8b8b-405b-bd7f-ff452823d092/schema4.sqlite`
remained byte-identical to the original schema-4 database throughout later
testing. The active database changed as expected after editing; the
protected source and original migration operation remained unchanged.

For isolated recovery, all MNO processes were closed first. Under the same
standard account, a fresh XDG data, configuration and cache environment was
used with profile root
`/home/mno-test/.local/share/mno-c11-step124`. The protected schema-4 source
was copied into an otherwise empty private data directory with directory
permissions `0700` and database permissions `0600`; source integrity and
byte identity were checked before startup. No debug-only overrides,
manually created initialization markers or lock files were used. The
installed production executable `/usr/bin/app` was launched with the
isolated XDG environment. The original journal, photograph, caption,
placement and saved place A were recovered; subsequent edits and saved
place B were absent.

The isolated schema-4 source had the same SHA-256 as the original. Both
isolated databases passed SQLite integrity checks, and no SQLite WAL, SHM
or journal sidecars were found beside them during final technical
verification. The two independent migrations produced byte-identical
schema-13 databases in this test case; this is not a general determinism
claim. Immediately after isolated recovery, the ordinary active database
and original protected source were independently verified unchanged. A
normal KDE application-menu startup then confirmed the ordinary edited
journal remained available.

#### Scope and remaining work

The Birds module, eBird import and Open Import remain intentionally
unavailable on Linux at this stage. Full Linux Restore UI remains deferred
to C11 Stage 4. Physical power-loss durability was not tested. These results
apply to the tested Fedora 45 environment and local Btrfs filesystem.
Preserve the test profiles, backups, exports, build artifacts and logs.

Fedora Stage 2E manual acceptance and R4A Fedora RPM build and package
verification are complete. Ubuntu verification and the consolidated Step 199B
closure are recorded below.

### Stage 2E — Ubuntu 26.04.1 GNOME manual acceptance, 9 December 2026 — PASS

The owner completed manual acceptance on Ubuntu Desktop 26.04.1 LTS amd64
with GNOME 50.1 on Wayland and a local ext4 filesystem. The owner used the
dedicated standard local account `mno-test`, synthetic journal data and a
synthetic JPEG photograph. The manual results and database evidence below
come from the owner. Codex verified the package and build evidence separately.

| Item | Accepted value |
| --- | --- |
| Package identity | `my-nature-observations`, version `0.4.0`, architecture `amd64` |
| Application identifier | `org.mynatureobservations.app` |
| Build commit | `a69b72f3ac9014d7b4f385cefd2b88f4999fa546` |
| Internal DEB | `My-Nature-Observations-0.4.0-ubuntu26.04-amd64-internal-a69b72f.deb` |
| DEB size / SHA-256 | 7,374,510 bytes / `4348a4b1c2a219b2207b99dcfdbb7288506f72549cd03906e7ab113a808a735d` |
| Official starting package | `My.Nature.Observations_0.1.0_amd64.deb` from `v0.1.0-ubuntu-preview` |
| Preview SHA-256 | `eef7637c6f3fdb4a6a2deb2012c568e0f83a683c07a07e1ebbdc2f4baaf8b3e7` |

#### R4B Ubuntu DEB build and package verification — PASS

The locked release build used official Rustup Rust and Cargo 1.100.0 for
`x86_64-unknown-linux-gnu`, Node.js 26.15.0, npm 11.21.3, cargo-about 0.9.3
and Tauri CLI 2.12.2. The release gate verified the compiler and Cargo
identities and all 63 Rust runtime files against the pinned inventory.
Translation validation covered 877 functions in English and Swedish.
Svelte reported zero errors and zero warnings. The frontend build, notice
generation, optimized Rust build and unsigned internal DEB build passed
in 14 minutes 13 seconds overall.

The extracted DEB passed all 17 payload checksum checks. It contained
`/usr/bin/app`, a validated desktop entry, five PNG icons and the offline
notice resources, including a zero-byte `.gitkeep` placeholder. Inspection
found no journal data, application test fixtures or development caches.
The packaged MIT license matched the repository license. The notice
inventory and resources matched the generated files byte-for-byte, with
416 components, 274 distinct notices and five verified MPL source archives.
Packaged Rust runtime notices matched the pinned official Rustup evidence.

The build host provided WebKitGTK and JavaScriptCoreGTK 4.1 at 2.52.6,
GTK 3 at 3.24.52, libsoup 3 at 3.6.6, D-Bus at 1.16.2 and X11 at 1.8.13.
The DEB declares `libwebkit2gtk-4.1-0` and `libgtk-3-0`. Both were
available, with `libgtk-3-0t64` providing the GTK dependency. The ELF64
x86-64 executable resolved its shared libraries in loader list mode on
the build host. The highest required glibc symbol version observed was
`GLIBC_2.39`. Older Ubuntu releases remain unverified.

The original and archived DEBs were byte-identical. Local logs, package
inspection, hashes and toolchain provenance are retained under
`$HOME/.local/state/mno-build/evidence/r4b-a69b72f/`. The build logged 26
Rust warnings, a Vite warning for minified chunks over 500 kB and Tauri's
macOS-oriented warning about the identifier's `.app` suffix. The existing
npm findings (one low, one moderate and one high) remain deferred release
review items.

#### Acceptance checklist

All owner-performed checks passed without reported functional deviations.
The published Preview checksum was verified before installation. Both DEBs
use the same package name, architecture and application identifier, and
`dpkg` orders version 0.4.0 above 0.1.0.
[Official Ubuntu Preview release](https://github.com/MyNatureObservations/my-nature-observations/releases/tag/v0.1.0-ubuntu-preview)

1. Installed the official 0.1.0 Preview and launched it from the desktop.
2. Created a synthetic entry with a photograph, caption and saved place.
   Confirmed persistence after restart, created an ordinary pre-upgrade
   backup and verified the original schema-4 database.
3. Installed the internal 0.4.0 DEB over the Preview. Confirmed normal
   startup, protected migration to schema 13, and preservation of journal
   content, photograph, caption, saved place and weather.
4. Edited journal text, photograph size and placement, caption, saved place
   and weather. Confirmed all changes persisted after restart and the
   protected schema-4 source remained byte-identical.
5. Created an ordinary schema-13 backup and completed Open Export. Inspected
   the manifest, JSONL, Markdown, README and updated journal content.
6. Recovered the original journal from the protected schema-4 database in
   an isolated profile. Closed the isolated app and confirmed a final
   normal desktop launch preserved all post-upgrade edits.

#### Database and isolated recovery evidence

| Database or state | Migration operation | SHA-256 |
| --- | --- | --- |
| Original schema-4 database and normal protected source | `7ac79421-be81-4b1c-89e2-a9df92a7d62e` | `af0a354fcdc45409e483e96230d08fbd07ec18acf020b8601c9cca2552893b27` |
| Active schema-13 database immediately after migration | Original migration | `0498758310be807fb588f31b171e29cc95eeaf67343877b0d284af5df88156ac` |
| Active schema-13 database after edits and restart | Original migration | `06d3e31f186aee2d5841dab54a9e757cb9555c9cd20537ad5eaf729a45efd634` |
| Isolated protected schema-4 source | `82a01e20-99ad-419f-aa4c-91a05a564cbe` | `af0a354fcdc45409e483e96230d08fbd07ec18acf020b8601c9cca2552893b27` |
| Isolated migrated schema-13 database | Isolated migration | `0498758310be807fb588f31b171e29cc95eeaf67343877b0d284af5df88156ac` |

The normal protected source at
`backups/bird-schema-upgrade/7ac79421-be81-4b1c-89e2-a9df92a7d62e/schema4.sqlite`
remained byte-identical throughout acceptance.

The owner used a profile under `$HOME/.local/share/mno-c11-step162/` with
separate `XDG_DATA_HOME`, `XDG_CONFIG_HOME` and `XDG_CACHE_HOME`
directories. The owner copied the protected schema-4 database into that
profile and verified byte identity before launching the installed release
binary. The isolated application migrated the recovered database to schema
13 and displayed the original journal state without subsequent edits.
The isolated and initial schema-13 databases matched byte-for-byte in
this specific test. Reproducibility across other inputs or environments
remains unverified.

After the isolated app closed, the normal active database and its protected
source still matched their pre-recovery checksums. All four databases
passed SQLite integrity checks, and none had WAL or SHM sidecars. The
isolated initialization marker and data lock file were created
automatically. The final normal desktop launch preserved the edited journal.

#### Scope and remaining work

The Birds module, eBird import and Open Import remain intentionally
unavailable on Linux at this stage. Recovery from the protected schema-4
source passed through the isolated profile. Full Linux Restore UI support
remains deferred to Stage 4. Physical power-loss durability remains untested.

Ubuntu R4B package verification and Ubuntu Stage 2E manual acceptance are
complete. The subsequent official Rustup 1.100.0 Windows x64 NSIS verification
and the formal Stage 2E and R5 decisions are recorded below.

### Stage 2E — Historical macOS arm64 acceptance baseline, 9 December 2026

The owner performed the manual checks below in the isolated standard account
`MNOTEST`, using synthetic journal data and installing both app versions in
`/Users/MNOTEST/Applications`. The Restore admission-order issue observed on
this baseline was resolved and retested on the corrected package documented
below.

| Item | Baseline |
| --- | --- |
| Official Preview | [macOS Apple Silicon 0.1.0, tag `v0.1.0`](https://github.com/MyNatureObservations/my-nature-observations/releases/tag/v0.1.0), source `1bf9bd150d3a187bd5002805b684d2ec989f96af` |
| Preview DMG | `My.Nature.Observations_0.1.0_aarch64.dmg`, 10,220,683 bytes, SHA-256 `21ca8874a7512cb2ac65ad2fc4f33476b01428797547a4f41fde972ae90883d3` |
| Internal build commit | `73583f355cf20e01cf6bd37b0e634874cbd1395b` |
| Internal DMG | `My-Nature-Observations-0.4.0-macos-arm64-internal-73583f3.dmg`, 11,684,296 bytes, SHA-256 `e02056288ec2a993edb2099a9d7041e2b1aabdd8926fdd9c587c89ca51a76a99` |

#### Owner-reported manual checks

| Check | Result |
| --- | --- |
| Official Preview installation and synthetic journal | Passed. Created formatted journal text with a photograph, caption, saved place and weather. Restart persistence and ordinary Preview backup passed. |
| Upgrade to internal 0.4.0 | Passed. Schema 4 migrated to schema 13, with a byte-identical protected source. Journal content, photograph, caption, saved place and weather were preserved. |
| Post-migration editing and restart | Passed. Edits persisted, and ordinary schema-13 Backup and Open Export passed. |
| Restore format 5/schema 4 | Content verification passed 9/9. Technical verification found initial schema-4 admission and successful protected migration on an additional native launch. See the blocker below. |
| Restore format 14/schema 13 | Manual checks passed 8/8. Technical checks passed. |
| Open Import preview and cancellation with Birds disabled | Passed 8/8. |
| Birds activation and navigation | Passed 7/7. |
| eBird activation and file picker | Passed 7/7. |
| Synthetic eBird preview and cancellation | Passed 8/8. |
| Final restart with Birds and eBird disabled | Passed 10/10. |

No actual Open Import or eBird import was performed. The database results
below are owner-reported manual and technical evidence. In a separate
automated check, `node --test app/tests/ebird-preview.test.mjs` passed 18 tests,
including parsing the synthetic fixture used in the manual preview. The R4
package technical verification is recorded separately in
`.r4-evidence/package-technical-verification.log` in the isolated worktree.

#### Reported database evidence

| Database or state | SHA-256 |
| --- | --- |
| Original protected schema-4 source from the Preview upgrade | `cc47ae663527b45c49e4ce3deb24411cc65ef2bcaebbf3922c810b15f199e59b` |
| Restored schema-4 database and its byte-identical protected copy created on the additional native launch | `fe69c86b6b2c8f5d5b9ba572a9f18ed65480fd22c917147efd285c098d14dd51` |
| Active schema-13 database after the additional native launch | `d125d8ac14f6909b1dfef6cb34d5a9b0a4379338eba04c7a1d765822619aa748` |
| Active schema-13 database after schema-13 Restore | `903e82d2ae407516b770dc41bd8416c1b6bb37d14a0df9927366cf9b3e2fef4c` |

All reported SQLite integrity checks passed. Both protected copies and all
three backup and export files remained unchanged during the subsequent
schema-13 Restore. No data loss or corruption was observed.

#### Historical blocker — macOS Restore admission order

On the baseline package, restoring format 5/schema 4 activated the archive
on disk and blocked journal operations in the running process. Quit MNO exited
the native process. The first manual reopen entered Restore Recovery. Finishing
Recovery verified and admitted the restored schema-4 database as Ready in that
process. The frontend refreshed database mode and navigated to the restored
journal. The next ordinary native launch ran the shared migration and reached
schema 13.

Source inspection established that normal journal writes can be admitted in
the schema-4 interval. The manual exercise did not attempt a write in that
interval. The intended guarantee is that a restored older database reaches
the current schema before normal journal writes are admitted.

- [Restore activation and native quit](../../app/src-tauri/src/restore_app.rs#L103-L125) and [manual reopen flow](../../app/src-tauri/src/restore_app.rs#L385-L413).
- [Startup Recovery gate](../../app/src-tauri/src/startup.rs#L539-L554), [Recovery verification and admission](../../app/src-tauri/src/backup/restore_context/activation/startup.rs#L413-L456) and [database mode publication](../../app/src-tauri/src/recovery.rs#L78-L95).
- [Ready transition](../../app/src-tauri/src/database_state.rs#L645-L665), [journal save gate](../../app/src-tauri/src/journal.rs#L81-L96) and [read/write database opener](../../app/src-tauri/src/database.rs#L26-L43).
- [Frontend journal navigation](../../app/src/routes/+layout.svelte#L29-L35), [ordinary macOS and Linux startup migration](../../app/src-tauri/src/startup.rs#L455-L473) and [protected source retention](../../app/src-tauri/src/backup/restore_context/bird_upgrade.rs#L284-L319).

The follow-up was scoped to admission order, with the existing Restore protocol
and manual quit/reopen flow preserved. Windows verifies and acknowledges the
restored generation before running the shared migration and returning Ready.
Linux shares the ordinary-startup migration path. Its Restore UI remains
deferred. [Windows startup ordering](../../app/src-tauri/src/startup.rs#L415-L452)

#### Historical evidence archive

The six shared test inputs were copied to
`~/Projects/mno-c11-macos-r4-73583f3/.r4-evidence/upgrade-test-evidence/`.
The archive contains both DMGs and their checksum manifests,
`Synthetic-Fern-1200x800.jpg` and `C11-Synthetic-eBird.csv`. Source and
destination SHA-256, byte sizes and file modes matched for all six files.
Both DMG manifests verified in both locations. The archive directory is
`0755` and all six files are `0644`.

The baseline led to a targeted regression for first admission after schema-4
Restore, a corrected internal package and a repeat of targeted manual
acceptance. The results are recorded below.

### Stage 2E — Corrected macOS arm64 package and targeted acceptance — PASS

#### PR #43 — Restore admission before normal writes

[PR #43](https://github.com/MyNatureObservations/my-nature-observations/pull/43)
was reviewed at `30a18e5b9341fd56e80485b5d18f8f5cdd62d31c` and merged as
`c1ed34baa0240ae61a8ec838a11ccaf3b9b63ab7`. The reviewed and merged source
trees are identical.

Restore Recovery durably retires the verified activation record, then runs the
shared migration under the existing startup lease before admitting the database
as Ready. A restored schema-4 database reaches schema 13 and retains its
byte-identical protected source during the first completed Recovery. If migration
fails, the process remains blocked and a subsequent ordinary startup can
validate or retry. The admission decision positively identifies a verified
`mno-database-activation` record by its format. The existing Import display
classifier is independent of that decision. Its version allowlist omits accepted
Import marker versions, which can mislabel Recovery as Restore. That classifier
finding remains deferred. Regression coverage checks the first Ready admission
after a schema-4 Restore and the schema-13 Restore path.

All four ordinary jobs passed in
[CI run 48371827773](https://github.com/MyNatureObservations/my-nature-observations/actions/runs/48371827773).
The macOS arm64 package and offline notice job passed, including packaged
notice equality and the macOS 13.0 plist and Mach-O minimum checks.

| CI platform | Frontend passed | Rust library passed | Integration passed |
| --- | ---: | ---: | ---: |
| macOS | 732 | 1,079 | 45 |
| Windows | — | 412 | 37 |
| Ubuntu | — | 495 | 35 |
| Total | 732 | 1,986 | 117 |

The run recorded **2,835 passed, zero failed and six intentionally ignored**
tests.

#### Steps 196 and 197A — Codex build, technical verification and staging

| Item | Result |
| --- | --- |
| Source and isolated worktree | `c1ed34baa0240ae61a8ec838a11ccaf3b9b63ab7`, detached at `~/Projects/mno-c11-macos-restore-fix-c1ed34b` |
| Internal DMG | `My-Nature-Observations-0.4.0-macos-arm64-internal-c1ed34b.dmg` |
| Size | 11,684,529 bytes |
| SHA-256 | `3c946527e3d48f84f2d4056c5e146791ae4d90dcd70206d14d72218b2b38c4b7` |
| Build | Both .app and DMG produced in 161 seconds, exit status 0 |
| Environment | Native Apple Silicon, macOS 27.2.1, SDK 27.2, official Rustup Rust and Cargo 1.100.0 for `aarch64-apple-darwin`, rustfmt 1.11.0-stable, cargo-about 0.9.3, Node 26.14.0, npm 11.21.3 and lockfile Tauri CLI 2.12.2 |
| Staging | Shared `/Users/Shared/MNO-C11-Upgrade-Test`, with a separate `.dmg.sha256` manifest and readable mode `0644` on both files |

The isolated build reused the R4 procedure with locked Node and Cargo
dependencies, the validated 59-file Rust runtime profile, and the unchanged
macOS 13.0 deployment setting. The built and mounted apps reported version
0.4.0 and identifier `org.mynatureobservations.app`. Both passed strict ad-hoc
signature verification, and the native arm64 executable's 14 system library
dependencies matched R4. The bundle file inventory matched R4 and the exact
repository MIT license was recovered from the embedded frontend assets.

The packaged offline notice bundle matched generated output byte for byte and
the R4 resource digests. It covered 345 components, 249 distinct notices and
five MPL source archives. All five archive digests matched their packaged
checksum manifest and `Cargo.lock`. CI reported the same notice counts.
The DMG passed integrity verification, mounted read-only and contained the
expected Applications shortcut. All 19 mounted app entries matched the built
app, detachment succeeded, and the DMG checksum was unchanged.

The staged DMG was byte-identical to the archived package. Both manifests
verified. The staged package and manifest matched the existing test files
at `stefanantonsson:wheel` with mode `0644`. All six previously staged files
retained their contents and metadata. The previous R4 package, manifests,
fixtures and archived evidence passed checksum re-verification. Codex stopped
after staging and verification. The local records are under
`~/Projects/mno-c11-macos-restore-fix-c1ed34b/.restore-fix-evidence/`, including
`artifacts/SHA256SUMS`, `build.log`, `build-result.txt`,
`package-technical-verification.log` and `step-197a-staging-verification.json`.

#### Mach-O debug-map correction and deferred public packaging work

Direct symbol-table inspection supersedes the earlier zero-STABS finding for
the R4 package. R4 contains 38,047 STABS debug-map records and the corrected
package contains 38,051. The records contain build paths. Neither executable
contained DWARF sections. Both builds reported `rust-objcopy` failures involving
missing `libLLVM.dylib`. The cause of the retained records was not established.
Historical build logs and verification evidence were preserved as recorded.
Investigation and remediation of unnecessary debug-map records and build paths
are deferred public packaging tasks.

#### Steps 197B–197H — Owner-reported manual acceptance, 9 December 2026

All steps in the 197A–197H acceptance sequence passed. Step 197A was Codex
staging and verification, documented above. The project owner performed and
reported the following manual and database checks in the `MNOTEST` account.

| Step | Owner-reported result |
| --- | --- |
| 197B — Baseline | Eight visual checks passed. Both existing protected copies retained their expected checksums and integrity. The active database checksum differed from the previously documented state after subsequent application use. The precise reason was not investigated. |
| 197C — Installation | Five checks passed. The corrected package replaced only the MNOTEST-local application. Normal startup and preservation of existing journal content were confirmed. |
| 197D — Preview Restore and first Recovery | Restore from the original Preview 0.1.0 backup completed. Both previous protected copies were unchanged before reopen. The owner reopened MNO, completed Recovery, passed all ten visual checks of the restored journal, then quit without editing and without another application launch. |
| 197E — First Recovery technical checks | All nine criteria passed. The active database was already schema 13 immediately after first completed Recovery, with no additional native launch. The new protected schema-4 copy matched the source checksum captured before Recovery. Both previous protected copies were unchanged. This verifies the admission-order correction in the packaged app. |
| 197F — Edit and restart | Eight checks passed. The owner saved a new passage documenting successful Restore migration, quit and reopened MNO. The passage persisted, and existing text, formatting, photograph, caption, saved place and weather remained intact. |
| 197G — Schema-13 Restore | Ten visual and nine technical checks passed. The existing schema-13 backup restored the earlier edited journal state, and the temporary 197F passage was absent as expected. The three protected schema-4 copies retained their checksums and integrity. No additional migration copy was created. |
| 197H — Final startup and Open Import preview | Ten checks passed. MNO started normally without Recovery, Birds remained disabled, and Open Import remained available. The owner previewed the existing export and cancelled without duplicate entries or observed journal changes. No actual import or Import activation was performed. |

All active database snapshots below reported SQLite integrity check `ok` and
had no WAL or SHM files.

| Step and snapshot | Schema | Size | SHA-256 |
| --- | ---: | ---: | --- |
| 197B baseline | 13 | 552 KiB | `cdcae327aedba649d382434f2755401f51fd8800e0b8ff92a9f309278f1bfe54` |
| 197D restored Preview database before reopen | 4 | 448 KiB | `fe69c86b6b2c8f5d5b9ba572a9f18ed65480fd22c917147efd285c098d14dd51` |
| 197E first completed Recovery | 13 | 552 KiB | `d125d8ac14f6909b1dfef6cb34d5a9b0a4379338eba04c7a1d765822619aa748` |
| 197G restored schema-13 backup | 13 | 552 KiB | `903e82d2ae407516b770dc41bd8416c1b6bb37d14a0df9927366cf9b3e2fef4c` |

Exactly three protected copies existed at 197E. All reported schema 4 and
integrity check `ok`. The same three copies passed the checks again at 197G.

| Protected copy | SHA-256 |
| --- | --- |
| Existing `cefca1ac-d7d3-4ae6-84f3-cf6b0629fe44/schema4.sqlite` | `cc47ae663527b45c49e4ce3deb24411cc65ef2bcaebbf3922c810b15f199e59b` |
| Existing `7b349dc2-e7a2-44b7-8044-b8579cf3b6df/schema4.sqlite` | `fe69c86b6b2c8f5d5b9ba572a9f18ed65480fd22c917147efd285c098d14dd51` |
| New `1687026b-d75d-4711-ab38-ee797d02f2af/schema4.sqlite` | `fe69c86b6b2c8f5d5b9ba572a9f18ed65480fd22c917147efd285c098d14dd51` |

The owner reported unchanged checksums for all three existing archives through
197E and 197G.

| Archive | SHA-256 |
| --- | --- |
| `C11-macOS-Preview-0.1.0-Backup.mno-backup` | `1955390d306235b38e6e552bb0ca01d4a0c86a70260c97853f1488531e102bb7` |
| `C11-macOS-0.4.0-Schema13-Backup.mno-backup` | `b39637aa93ab73864d2a835c6ffdb42260b7e009a11cbe7685378a2e883962b1` |
| `C11-macOS-0.4.0-Open-Export.mno-export` | `a9106a5d1501007083a0c094c16fb3013ca6ade5e701d867fe9d7490339f10f8` |

#### Closure and remaining limitations

The corrected macOS internal package and targeted manual acceptance passed.
The subsequent official Rustup 1.100.0 Windows x64 NSIS verification is
recorded below, with the formal Stage 2E and R5 decisions in Step 199B.
Full Linux Restore UI remains deferred to Stage 4. Physical power-loss
durability and practical macOS 13 compatibility remain untested. The macOS app is ad-hoc signed, and public
signing and notarization remain outside this acceptance. The three existing
npm advisories (one low, one moderate and one high) and the Import Recovery
classifier finding remain open.

### Stage 2 — R3 Rust 1.100.0 implementation and CI verification — COMPLETE

The verified official Rustup profile uses Rust and Cargo **1.100.0**
at Rust source commit `0ef1bc386059596dada8fb65b50425aab2ea637a`.
The separately reviewed Fedora 45 x86_64 GNU profile pins the Rust, Cargo
and `rust-std-static` RPMs and their source RPM provenance to Koji build
3141651/buildroot 72487474. It checks RPM file digests, the Fedora-built
compiler-builtins archive and compiler-rt 23.1.5-2.fc45 provenance and terms.
The Homebrew Rust runtime profile remains unapproved. The frozen Windows
RC1 source continues to use Rust 1.99.1.

Release preflight checks compiler and Cargo identities and hashes the
canonical target runtime file inventory. It reconciles Tauri and Cargo
targets with the reviewed native target, rejects compiler wrappers,
alternate sysroots and `-Z build-std`, and uses the verified compiler for
packaging. Notice generation uses pinned `cargo-about` 0.9.3 and locked
target-specific Cargo resolution. It checks upstream source and license
evidence, mandatory notices and MPL source checksums. Packaged resources
are compared with the generated output. See the [notice policy and runtime
evidence](MNO_Third_Party_Notices.md#rust-runtime-and-native-components).

[PR #42](https://github.com/MyNatureObservations/my-nature-observations/pull/42)
was merged in
[`7e045436bf8153145fef87469bf7783f2cb5e843`](https://github.com/MyNatureObservations/my-nature-observations/commit/7e045436bf8153145fef87469bf7783f2cb5e843).
In [the initial CI run](https://github.com/MyNatureObservations/my-nature-observations/actions/runs/48260664685),
the macOS application built and notices were generated, but validation
looked under `app/src-tauri/target/release/bundle/macos/`. The correction
passes `--target aarch64-apple-darwin` explicitly and derives one exact
bundle path for both verification steps, without a fallback.

[Final CI run 48269828908](https://github.com/MyNatureObservations/my-nature-observations/actions/runs/48269828908)
passed all four ordinary jobs at
`e03152869cd1ffb6430ded8f79f802b92321bed8`. The three manually dispatched
Windows jobs were skipped as expected.

| CI platform | Frontend passed / failed / skipped | Rust library passed / failed / ignored | Selected integration passed / failed / ignored |
| --- | ---: | ---: | ---: |
| macOS | 732 / 0 / 0 | 1077 / 0 / 2 | 45 / 0 / 0 |
| Ubuntu 24.04 | Not scheduled | 495 / 0 / 2 | 35 / 0 / 0 |
| Windows 2022 | Not scheduled | 412 / 0 / 2 | 37 / 0 / 0 |

CI verified `app/src-tauri/target/aarch64-apple-darwin/release/bundle/macos/My Nature Observations.app`.
Its packaged notices matched the generated resources, covering 345
components, 249 distinct notices and 5 MPL source archives. Both Info.plist
and the Mach-O deployment target confirmed macOS 13.0. The Mach-O executable
was arm64. npm reported three existing vulnerabilities (one low, one
moderate and one high), and Vite warned about minified chunks over 500 kB.
These warnings did not fail CI.

R4A Fedora x86_64 RPM, R4B Ubuntu amd64 DEB and both internal macOS arm64
DMGs passed package verification. The corrected macOS package also passed
targeted manual acceptance. Official Rustup 1.100.0 Windows x64 NSIS package
verification and targeted acceptance passed in Step 198, as recorded below.
The consolidated review and formal closure decisions are recorded under
Step 199B below.

### Stage 2E — Windows x64 Rust 1.100.0 build and targeted acceptance — PASS

#### Steps 198A–198C — Codex synchronization, build and package verification

The primary Windows checkout was fast-forwarded to
`ee6ed9cdfb597d3c0568eda3675ed3df72169cd4`. Preparation and packaging
used a clean detached worktree at the same commit,
`C:\src\mno-c11-win-rust1100-ee6ed9c`. Both dependency lockfiles and
the application source and configuration were unchanged.

| Item | Verified environment |
| --- | --- |
| Windows and hardware | Windows 11 Home 26H2 build 26300.9974, x64, Intel Celeron N4500, two logical processors, 4 GiB installed RAM |
| Tooling | Git 2.56.0.windows.4, Node.js 26.12.1, npm 11.20.0, Tauri CLI 2.12.2, cargo-about 0.9.3, NSIS 3.11, 7-Zip 26.05 |
| Developer environment | Visual Studio Build Tools 2026 18.11.3, native x64 host and target, MSVC 14.43.34808, Windows SDK 10.0.26100.0 |
| WebView2 | 158.0.4370.61, a patch update from the earlier Windows baseline |
| Rustup | 1.29.3, official `1.100.0-x86_64-pc-windows-msvc` with rustfmt 1.11.0-stable |
| Rust and Cargo commits | Rust `0ef1bc386059596dada8fb65b50425aab2ea637a`, Cargo `3acc79c0c841844675bc53a605922dbfc441e750`, both 1.100.0 |
| Resources | Two Cargo build jobs, 16.03 GiB NTFS free at build preflight and 19.87 GiB at final check. The system-managed pagefile was about 8.5 GiB. Free virtual memory reached about 4.18 GiB in build samples; the build completed without resource failure. |

The approved toolchain was installed side by side and selected through
process-scoped `RUSTUP_TOOLCHAIN`. The stable default still resolved to
Rust 1.99.1, and the separate pinned 1.99.1 installation and existing
Rustup configuration were preserved. The approved validator checked the
native host, executable provenance and all 45 runtime files against
canonical SHA-256
`541a446ed57955b0c283cb2aabf5b5fe6b08cfe64780b72aa96ff50b6d1b8bab`.
All 48 hash-named licensing inputs matched their recorded hashes.

Step 198B2 completed locked `npm.cmd ci` in 6 min 25 s, with 139 packages
installed and 140 audited. The i18n check validated 877 translation
functions in English and Swedish. Svelte reported zero errors and zero
warnings. Rust formatting passed, the offline locked Windows Cargo fetch
passed, and the existing cargo-about 0.9.3 resolved 292 crates with the
lockfile enforced. The installed Tauri CLI matched the npm lockfile.

The first package attempt exited 1 when cargo-about rejected captured
stdout because PowerShell was an ancestor of the developer command
process. The same locked command succeeded from a directly launched
native `cmd.exe` developer shell, with a fresh `CARGO_TARGET_DIR` and
the existing NSIS cache. The successful run took 53 min 37 s, including
45 min 54 s of release compilation.

```cmd
npm.cmd run tauri build -- --ci --no-sign --target x86_64-pc-windows-msvc --bundles nsis --config src-tauri/tauri.windows-test.conf.json -- --locked
```

| Accepted installer | Value |
| --- | --- |
| Filename | `My-Nature-Observations-0.4.0-windows-x64-internal-ee6ed9c-setup.exe` |
| Size | 6,113,958 bytes |
| SHA-256 | `0C8BE4CB6D43D9F14BA0AFA60CDCA5A76DD48FAB8A7DA2EB9E8E8A50E2C91330` |
| Package | Unsigned internal NSIS, `currentUser`, zlib, x64 application, `org.mynatureobservations.app` |

Static extraction confirmed 18 payload paths matching the accepted
`de8f027` package and found no unexpected payload files. The unsigned
x86 NSIS stub and x64 application PE matched the baseline architecture
and import sets. The packaged application matched the release executable
after the expected Tauri NSIS marker patch and contained all 108 expected
frontend JS and CSS asset names. The installer grew by 86,625 bytes.
Only the application executable and the notice HTML and inventory
changed in the extracted payload.

The packaged notices matched fresh output byte-for-byte, including
Windows native notices, the application MIT license, and all five MPL
source archives. The archives could be listed offline and matched the
locked source checksums. The package contained 353 distinct component
name/version pairs and 254 distinct notice texts, matching the baseline
counts. The source manifest SHA-256 remained
`24953d9a8393e3abb949e55ba105a01724a9ff4d9be86e5f24ebcb038aa5cebb`.
The compiler emitted the same 28 warning messages as the baseline.
Vite reported the existing large-chunk warning and plugin timings.
The npm advisories remain open: one low, one moderate and one high.

The original installer and byte-identical archive were retained.
The three earlier internal installers and recorded build and verification
evidence passed post-build checksum checks. In Step 198D1, Codex staged
the archived bytes and `SHA256SUMS-ee6ed9c.txt` in the shared Windows
upgrade-test directory, verified interactive read permissions without
changing the ACL, and confirmed the six previous shared files were
unchanged. The worktree retains `c11-198b-evidence`,
`c11-198c-evidence` and `c11-198d1-evidence` under
`app/src-tauri/target/`, including both build logs, the package and
notices verification, the archive manifest, and staging inventories.

#### Steps 198D2–198D6C — Owner-performed manual acceptance, 10 December 2026

All nine targeted acceptance moments passed on the isolated standard
Windows account `MNO-Test`. Codex performed the build, static package
verification and staging. The owner performed the manual checks and
provided PowerShell evidence reviewed during the acceptance session.
The technical database results below are from that evidence.

**Before installation (198D1–198D2B).** The staged installer and manifest
were verified. Existing content and previous edits were present and all
eight visual baseline checks passed. All nine existing SQLite files matched
their documented SHA-256 values, with no sidecars. Generation
`08221b9b-3656-441b-9f47-9faf4c30e8ef` was active in phase `admitted`,
with database SHA-256
`2A22BE0EF5950061AC85BDFDBC1252523FAA820081DD2B05D6ECFD850C4C4A6E`.

**Installation and licensing (198D3–198D3B).** All nine installation and
startup checks passed. Version 0.4.0 started normally without Recovery.
Journal text, formatting, photograph, caption, saved places and weather
were preserved. The Bird module remained unavailable on Windows as
intended. All four functional licensing UI checks passed. Offline
inspectability was verified during static package inspection.

**Restore from schema 4 (198D4–198D5B).** All ten visual Restore checks
passed. The owner exited MNO without editing or starting it again.
All nine previous SQLite files were unchanged, and exactly four new
SQLite files brought the total to 13.

| Evidence | Verified result |
| --- | --- |
| Restored source | Generation `8ac813d5-a8d0-4d0b-ba3e-a9f47f6a3647`, schema 4, 110,592 bytes, SHA-256 `3ED07FD7599A12EBBB40434F88B356876B2B96D97054D401380D5760F39F1375` |
| Protected source | Migration operation `b66b6389-010c-46dd-a646-2a01928f31f6`. Protected `schema4.sqlite` matched the source by SHA-256 |
| Migrated database | Generation `359a7501-4228-46fc-9377-00729e017e0a`, schema 13, 217,088 bytes, SHA-256 `30BA0EB6435B23F55D10E18ED0005337EFB6493C84729E6F4C88AE7ABBC49DB5` |
| Admission | Migration candidate matched the admitted database. Generation selection named the migrated generation in phase `admitted`. No SQLite sidecars were present and MNO was stopped |

Schema 13 was confirmed after the first startup following Restore.
The migrated checksum matched the corresponding Windows migration from
8 December for this fixture. This observation is specific to the tested
input and execution.

**Restore from schema 13 (198D6–198D6C).** All ten visual checks passed,
including normal startup before Restore and restoration of the latest
journal edits. All 13 prior SQLite files remained unchanged. Exactly one
SQLite file was added, for a total of 14, with no additional protected
migration copies. The candidate matched active generation
`60afd882-3633-4d79-b4ce-c897d6eb8198`, schema 13, 217,088 bytes,
SHA-256 `2A22BE0EF5950061AC85BDFDBC1252523FAA820081DD2B05D6ECFD850C4C4A6E`.
Selection was `admitted`. The checksum matched the previous restoration
of this same schema 13 backup. The evidence confirmed the correct test
account, no SQLite sidecars and no running MNO process.

#### Scope and remaining work

PR #43 corrected the macOS Restore admission sequence. The production
diff changes the shared activation handler in
`backup/restore_context/activation/startup.rs`. For a verified
`mno-database-activation` Restore record it invokes the migration after
durable record retirement and before normal admission. The Windows
checks above exercised the existing generation-based Restore and
protected migration path. They confirmed Windows behavior on the
package containing PR #43. The macOS defect was recorded on macOS only.

The final Windows database checks used read-only SQLite header inspection
and SHA-256 comparisons. No new full `integrity_check` or
`foreign_key_check` was performed. The licensing UI result covers
functional checks during manual acceptance. Offline resource validation
belongs to the separate package verification.

Step 198 is complete. The consolidated Stage 2E and R5 decisions follow.
Historical failures, platform limitations, the deferred Import Recovery classifier finding,
and the outstanding public packaging work remain recorded above.

### Step 199B formal milestone closure

On **10 December 2026**, the owner approved formal closure following the
consolidated Step 199A review. The review found no remaining blockers under
the documented internal acceptance criteria.

- **R5 — Rust 1.100.0 transition: COMPLETE / PASS.** R3 CI and the four
  internal package verifications established the reviewed Rust and Cargo
  provenance, target runtime inventories, and packaged notices and sources.
- **C11 Stage 2E — Practical cross-platform acceptance: COMPLETE / PASS.**
  The platform records cover the agreed Preview upgrade, protected
  schema 4-to-13 migration, journal persistence, Backup and Open Export,
  and platform-specific Restore or isolated recovery.

The four accepted internal MNO 0.4.0 packages were built from different
source revisions. The linked platform records contain the exact filenames,
SHA-256 checksums, technical verification and owner acceptance evidence.

| Platform | Accepted source revision | Verified Rust profile | Evidence |
| --- | --- | --- | --- |
| macOS Apple Silicon | `c1ed34baa0240ae61a8ec838a11ccaf3b9b63ab7` | Official Rustup 1.100.0 | [Corrected DMG and Steps 196–197H](#stage-2e--corrected-macos-arm64-package-and-targeted-acceptance--pass) |
| Windows 11 x64 | `ee6ed9cdfb597d3c0568eda3675ed3df72169cd4` | Official Rustup 1.100.0 | [NSIS and Steps 198A–198E](#stage-2e--windows-x64-rust-11000-build-and-targeted-acceptance--pass) |
| Fedora 45 x86_64 | `d0270145a9cbd33b473f3914162992e8530d683a` | Reviewed Fedora Rust 1.100.0 RPM profile | [R4A RPM and Fedora acceptance](#stage-2e--fedora-45-kde-manual-acceptance-9-december-2026--pass) |
| Ubuntu 26.04.1 LTS amd64 | `a69b72f3ac9014d7b4f385cefd2b88f4999fa546` | Official Rustup 1.100.0 | [R4B DEB and Ubuntu acceptance](#stage-2e--ubuntu-26041-gnome-manual-acceptance-9-december-2026--pass) |

Step 199A directly compared the retained Windows installer hashes and
manifest. It relied on the historical technical records for macOS and Linux
package verification and on the documented owner-performed manual checks
for all four platforms. The historical Windows full checklist and macOS
baseline supplement the targeted checks on the final Windows and corrected
macOS packages. The historical macOS schema-4 Restore failure remains in
the record. First-Recovery admission passed on the corrected package.

Public signing, notarization and downloaded-artifact verification remain
release work, along with npm advisory disposition and the macOS STABS and
build-path findings. Older OS compatibility, local filesystem coverage and
physical power-loss evidence retain their documented limits. Full Linux
Restore UI, the Import Recovery classifier finding and platform feature gates
remain tracked. The macOS Open Import and eBird evidence covers the agreed
manual preview and cancellation boundary. The final Windows database
evidence covers read-only SQLite headers and SHA-256 comparisons. These
milestones approve the recorded internal packages. Public distribution
requires its own review.

### Stage 3 — Automated cross-platform acceptance, 10 December 2026 — PASS

The owner approved formal closure of Steps 201–204 and the Step 204C review
on 10 December 2026. The implementation and agreed automated acceptance are
complete. Step 205 covers shared PR integration and CI. This acceptance
record predates PR creation and carries no PR CI result or merge approval.
At this milestone installed-package acceptance remained outstanding under
Stage 3E, and C11 Stage 3 and C11 remained open.

| Step | Owner-approved disposition | Reviewed implementation |
| --- | --- | --- |
| 201 — Shared photo metadata portability | COMPLETE / PASS | `8df5491e5623922a44b26d8adda534ea95c666c0` |
| 202 — Shared Birds module enablement | COMPLETE / PASS | `0e29329c2c290ede3dc4a509134b8a0fcd3ba597` |
| 203 — Shared eBird import enablement | COMPLETE / PASS | `576d190e0459cf806d34cea73998bce208f05ba3` |
| 204 — Consolidated automated verification | COMPLETE / PASS | All four environments |
| 204C — Consolidated verification review | COMPLETE / PASS | Execution evidence and source reconciliation |

All four environments verified `576d190e0459cf806d34cea73998bce208f05ba3`
on `codex/c11-stage3-birds`. The diff from the approved main baseline
`d4510675741036374d2dd728215dc5c1e7f75ef4` contains 20 changed files,
762 insertions and 225 deletions. Consolidated verification needed no
changes to production code, tests, dependencies, lockfiles, schemas or
migrations. Step 204C directly inspected the implementation, test source
and Ubuntu execution logs. The macOS, Windows and Fedora results come
from the owner-accepted platform reports.

| Verification | macOS | Windows | Fedora | Ubuntu |
| --- | ---: | ---: | ---: | ---: |
| Frontend tests passed | 733 | 733 | 733 | 733 |
| Svelte errors | 0 | 0 | 0 | 0 |
| Svelte warnings | 0 | 0 | 0 | 0 |
| Translation functions | 877 | 877 | 877 | 877 |
| Stored original path tests | 2 | 2 | 2 | 2 |
| Native photo preparation | 1 | 1 | 1 | 1 |
| `bird_ -- --skip ebird` | 97 | 26 | 24 | 24 |
| `ebird_` | 26 | 20 | 19 | 19 |
| `species_registry` | 6 | 6 | 6 | 6 |
| `database_state::tests` | 4 | 4 | 4 | 4 |
| Rust formatting | PASS | PASS | PASS | PASS |
| Final clean checkout | PASS | PASS | PASS | PASS |

All prescribed successful runs reported zero failures. All six Rust
filters reported zero ignored tests. macOS also passed one
observation-journal regression and two serial rendered Chrome harnesses.
Windows passed `schema13_manual_birds_use_windows_selected_generation`
and `ebird_import_uses_windows_selected_generation`. The Windows tests
are included in the corresponding filter counts.

Source inspection reconciled the Birds filter as 24 shared cases,
plus two on Windows for selected-generation Birds and two-format schema 13
restore, and 73 on macOS. The macOS additions comprise 49 historical bird
upgrade cases, nine command, overview and photo contract cases, 12
visit-weather persistence cases, two photo lifecycle cases and one
protected weather review, save and archive fixture. The eBird filter
contains 19 shared cases, plus one selected-generation case on Windows
and seven historical startup, recovery, upgrade and archive-activation
cases on macOS. The review found no required shared coverage gap.
Acceptance uses the agreed shared and platform-specific regressions.
Port historical fixtures when a concrete regression or coverage
requirement justifies the work.

#### Implementation and data safety

- Stored photo metadata accepts Unix and Windows absolute paths
  independently of the host. Exact paths and previews survive with
  missing originals. Native file preparation keeps its file-access
  safeguards. Stored metadata triggers no automatic path translation,
  search, relinking or external-original modification.
- Birds uses shared desktop commands and persistence, with default-off
  activation, persistent per-application preferences, and the existing
  database admission and transaction safeguards. The Windows regression
  verified writes to the admitted generation, restart persistence and
  rejection of stale operations while preserving inactive data and selection
  metadata.
- eBird uses one desktop importer and a separate default-off preference.
  CSV intake is bounded and read-only. Confirmation uses a guarded
  transaction. Identical reimports avoid duplication, and changed
  reimports preserve stable identities, local additions, inactive rows
  and journal links. The Windows selected-generation regression verified
  review, import, identical reimport and persistence in the admitted
  generation.
- Schema 13, migration chains, database admission and publication,
  Windows managed-generation safeguards, and Backup and Open Export
  formats are unchanged. Populated archive candidates retained schema 13
  content proofs, source and local records, photo metadata and previews.
  The implementation adds no separate Windows or Linux Birds or eBird
  implementation, network dependency, credential requirement or
  automatic reporting.

Use shared functionality by default across macOS, Windows and Linux.
Platform-specific implementation requires a concrete platform need.
Keep changes and verification proportionate under the project's
rimlighetsprincipen.

#### Verification environment and release follow-ups

- **Windows.** Git initially reported a clean checkout with incorrect
  CRLF bytes despite LF attributes. A fresh checkout with repository-local
  `core.autocrlf=false` set before checkout passed. The original checkout
  was preserved. The historical cause remains unknown.
- **Fedora.** Temporary artifacts were relocated intact outside the
  repository. The approved native RPM Rust profile and compiler
  provenance passed. Scoped execution approval resolved a confirmed
  Node subprocess permission failure in the sandbox.
- **Ubuntu.** Actual working-tree LF bytes and the approved official
  Rustup profile passed. Scoped approvals resolved Git metadata write
  restrictions and the confirmed Node subprocess restriction.
- **macOS.** Rendered Chrome harnesses passed serially. The cause of
  earlier concurrent failures remains unknown.

Check actual working-tree line endings, keep temporary test and packaging
artifacts outside the repository, preserve approved toolchains, use
narrow execution approvals for confirmed sandbox restrictions, and keep
the established rendered harnesses serial.

Windows reported 29 Rust warnings. Fedora and Ubuntu reported 23 each.
Ubuntu's directly inspected diagnostics comprised eight unused-import
and 15 dead-code warnings in existing source outside the implementation
diff. Step 204C did not recompile the baseline to establish identical
warning counts. Individual Windows and macOS warning details were not
directly inspected. Vite reported chunk-size and plugin-timing warnings.
Windows dependency installation reported one low, one moderate and one
high npm audit finding. The reviewed evidence identified no integration
blocker. Assess the npm findings before public release based on affected
dependencies and their use in MNO. Severity alone cannot establish
exploitability.

#### Stage 3E — Installed-package acceptance plan

Use installed packages and disposable test profiles on macOS Apple
Silicon, Windows 11 x64, Fedora 45 KDE x86_64, and Ubuntu 26.04.1 LTS
amd64. Apply the following common checklist.

1. Check default-off Birds and eBird preferences, activation and
   restart persistence, and English and Swedish UI behavior. Create,
   edit and delete manual observations, exercise species lookup and
   paste matching, and verify journal links.
2. Select and cancel a native photograph, attach a disposable photo
   and check that its preview survives removal of the external original.
   Exercise manual and fetched visit weather, including weather review
   and cancellation.
3. Exercise the native eBird CSV picker and cancellation. Cancel an import
   review and verify zero writes. Confirm a synthetic import using two
   submission IDs, multiple species, positive and X counts, Swedish
   characters, quoted comments, UTF-8 BOM and CRLF line endings. Verify
   the original CSV bytes.
4. Link imported observations and verify persistence after restart.
   Check identical reimport without duplication, changed reimport and
   omitted-checklist preservation, and disable and re-enable without
   data loss.
5. Produce populated Backup and Open Export artifacts. On Windows,
   verify the installed workflow uses the admitted generation and
   preserves the inactive database and selection metadata.

Retain the completed Stage 2E migration and publication acceptance.
Full Linux Restore UI and MNO Open Import remain assigned to Stage 4.

#### Step 207A — Ubuntu Stage 3E practical acceptance, 12 December 2026 — PASS

The owner accepted Step 207A-J3 and formally closed Ubuntu practical
acceptance as COMPLETE / PASS on 12 December 2026. The installed internal
MNO 0.4.0 DEB was built for Ubuntu 26.04.1 LTS amd64 from integrated PR #44
at `b9c1a85b751e63b9812931e0815e959a2f3a42c5`. This remains the fixed
package-building revision for every Stage 3E target. Acceptance documentation
after that revision records results without advancing the build baseline.

| Artifact | SHA-256 |
| --- | --- |
| Internal Ubuntu amd64 DEB | `7c583d4af858b2c56caf11afb7cd948f7154a4bce11e862fcf6fa7732d28e84a` |
| Shared Stage 3E acceptance kit v1 | `26273ecd750e756f4b242ac68bb836b978ec3912c36156f7bb5fe39de55d7664` |
| Preserved original incident database | `8537ee571bf1ebed038a12203f8fc0535145975c17ddabf0a9139053e2059d85` |
| Controlled database at R6-changed through R8 and at R8-i4 | `c13dc6eb35fcc870df2ba4f03a9d1863dfb26288ba328d87067d45f690771373` |
| Populated Backup | `8480dda2b89d27f43e156af4e93f858e05bdfb4467a58499a8a07bc62eb10d5e` |
| Populated Open Export | `b6f12264e6177ea186c2e0af64bfdb2fb6bb5da1cd83a4f2a226497b2069a4d1` |

The accepted owner-observed Groups A–H covered installation and fresh
startup, preferences and both locales, manual Birds, native photograph
selection and previews, manual and fetched weather, journal links, and
eBird selection, review, import and reimport. The original I1 restart
result remains **FAIL** in the historical record.

Investigation D1–D6 found that the preserved incident database contained
the edited manual list and fetched weather. It lacked the bird photo,
manual weather, journal entry and links, and imported visits and rows.
SQLite integrity and foreign-key checks passed. The causal sequence and
root cause remain unresolved. The separate installed R0–R8 retest in a
fresh disposable account was **COMPLETE / PASS — ISSUE NOT REPRODUCED**.
Independent checks confirmed the saved transitions and byte-identical
database state through normal exit and restart. No corrective source
changes were made. The evidence leaves an intermittent failure possible.
Further speculative investigation was considered disproportionate. On
recurrence, stop at the first mismatch and capture process identity,
admitted database identity and persisted state around the operation.

The owner then passed I2–I4 and created populated Backup and Open Export
through the installed UI. Independent J3 verification confirmed that
R8-i4 matched R8 byte for byte and that both format 14 archives preserved
the expected schema 13 journal content within their contracts. This
included stable IDs, both links, inactive source rows, both weather
records and exact stored preview bytes and path metadata. The Backup
snapshot was logically equivalent to the reference, with a different
physical SQLite representation. The Open Export payload checksums and
portable records matched. The canonical kit files were byte-identical
to the original kit.

Private evidence is retained outside the repository in the D4 incident,
D6 reproduction, and J3 module and archive collections, alongside the
Step 207A package and kit evidence. Database captures were stable
filesystem copies rather than atomic SQLite snapshots. Preference
interactions were owner-observed. Practical local eBird additions were
conditional and were not exercised. Existing automated coverage remains
applicable. J3 independently inspected the archives offline without
executing the full application content-proof validator. Installed Restore
and MNO Open Import were outside this acceptance. Full Linux Restore and
MNO Open Import remain Stage 4 work. These limitations did not block
Ubuntu closure.

#### Step 207B — Fedora Stage 3E practical acceptance, 12 December 2026 — COMPLETE / PASS

On 12 December 2026 the owner formally accepted and closed Step 207B
as **COMPLETE / PASS** on Fedora 45 KDE x86_64. The owner reported PASS
for A–J. No mandatory acceptance gaps remain. All remaining Stage 3E
packages must use the same fixed implementation revision below.

The unsigned internal MNO 0.4.0 RPM was built from the fixed integrated
revision `b9c1a85b751e63b9812931e0815e959a2f3a42c5` with the approved
native Fedora RPM Rust and Cargo 1.100.0 profile. Documentation commits
leave that baseline unchanged. The package
`My-Nature-Observations-0.4.0-fedora45-x86_64-internal-b9c1a85.rpm`
is 7,892,785 bytes.

| Artifact | SHA-256 |
| --- | --- |
| Internal Fedora x86_64 RPM | `9e51016b331e9379662e468d6233eed93738d4a578b92deecce56eea1aefdbd5` |
| P1-offline | `2bd81eebef332923e4bf8aa759b53e7168d889de57503c34bb4bcc1ba0a27f88` |
| P2-initial | `c497ab53645811b902a355eca11198647ba1db577ee5496e7a84b7c5cfcfb0e8` |
| P2-offline, P4-offline and P4-i4 | `ac9ee0e3b75fb1c0e227fe42ad5381590ab5a2c7835bbc6824aa7613fa75ad67` |
| Populated Backup | `e8b1954b903339a82362e85f65eeb30b1e6d176bc2b3e73b5035f2bf653db4cc` |
| Populated Open Export | `3886ad5ca5a0e79a306ceb1857fdc52cce0253597ea333e7b98796347c7d3527` |

**Build and installation.** Earlier attempts encountered sandbox subprocess
restrictions and an interrupted build. The first RPM inherited umask 0077
and was rejected. After correcting the cached executable mode and resetting
bundle staging, the locked build ran with umask 022. All 17 payload file
digests and packaged notices matched. The executable and directory were
0755 and the other 16 files were 0644. Host verification passed for header
and payload digests. The installed `my-nature-observations-0.4.0-1.x86_64`
header matched the candidate and host `rpm -V` exited cleanly. Sandbox UID
mapping explained the earlier ownership warnings.

**Owner-observed A–J.** The owner passed installation and startup, separate
default-off preferences, both languages and preference persistence, manual
lookup, paste, editing and deletion, photo selection and cancellation,
preview retention after removing the working copy, manual and fetched
weather including cancellation, and journal linking, unlinking and
relinking. The owner also passed CSV picker and review cancellation,
confirmed import, read-only source checks, linking, identical and changed
reimport, restart, disabling and reactivating both modules, and populated
Backup and Open Export creation.

**Independent checks.** All five schema 13 copies passed integrity and
foreign-key checks. P1 retained one manual list, three rows, two completed
creation receipts, one place and one linked journal entry. Manual list,
row and journal IDs, text, link, both non-stale weather records, photo
path and exact 90,192-byte 768 × 512 JPEG preview persisted throughout.
The fetch concerned a past visit. Provider metadata recorded
`forecast-daily` and data kind `forecast`. Historical archive data was
not specifically verified.

P2-initial and P2-offline retained the same two visit and three source
row IDs without duplication. S990207001 retained its journal link. Great
Tit changed from 6 to 9 with the CSV B comment, Blue Tit X became inactive
and omitted S990207002 retained Magpie 2 unchanged. Both links and all
manual data survived. P2-offline, P4-offline and P4-i4 were logically
and physically identical across restart, module changes and archive creation.

Both format 14 archives passed member, manifest, size and digest checks
against P4-i4. The Backup database was logically equivalent with different
physical bytes. Open Export row counts, authoritative records and reading
view matched. It contained no SQLite database. Both preserved the inactive
row, links, preview and original path without external originals. All six
kit payloads and their manifest matched the original v1 ZIP recorded in
Step 207A, including both CSVs with UTF-8 BOM and CRLF and the original JPEG.

**Review history and accepted deviation.** All executed technical checks
passed, but Step 207B-J3B recorded **BLOCKED** pending owner review of the manual
fixture difference. Direct comparison with the test account also remained
outstanding. On 12 December 2026 the owner accepted the following variant
as functionally equivalent for C and E. This decision applies to Fedora
only. The original common kit and acceptance criteria remain unchanged.

| Field | Original common fixture | Actual Fedora acceptance |
| --- | --- | --- |
| Place | Syntetiska Ängssjön | Testplats |
| Coordinates | 59.33, 18.07 | 60.8034, 16.38786 |
| Visit date | 2026-11-12 | 2026-12-10 |
| Great Tit after editing | 4 | 5 |
| Eurasian Blue Tit | 1 | 2 |
| Third species | Eurasian Magpie 3 | Common Blackbird 1 |

**Step 207B-J3C — PASS.** The owner used privileged read-only access to
compare all 40 original offline files with the transfer.

**Step 207B-J3D — COMPLETE / PASS.** The supplementary review matched the
two inventories, all 40 transferred files and both J3B inventories. It
verified all 30 J3B report entries and resolved both findings without
changing the original BLOCKED report.

**Limits.** Stable offline filesystem copies were non-atomic. P2-offline
also served as the P3 post-exit reference. No independent pre-exit copy
or checkpoint between identical and changed reimport exists. Process
and XDG records were incomplete. Local eBird additions have automated
coverage only. The unresolved Ubuntu I1 failure did not recur on Fedora.
Restore, MNO Open Import and full production content-proof validation
were outside this practical acceptance.

**Step 207B-F — COMPLETE / PASS.** Closure preparation preserved the
evidence and prepared the Windows handoff. The private local collection at
`~/Projects/MNO-acceptance/C11-Stage3E/` on Fedora includes the common
materials, transfer ZIP, RPM, build logs, offline evidence and original
J3B–J3D records. The root `SHA256SUMS.txt` covers all 109 other files,
including the proposed Windows handoff. Independent checksum verification
passed. This local copy provides no independent disaster recovery.

#### Step 207C — Windows Stage 3E practical acceptance, 12 December 2026 — COMPLETE / PASS

The owner reviewed the full J3 report and formally closed Windows acceptance
on 12 December. The integrated revision was
`b9c1a85b751e63b9812931e0815e959a2f3a42c5`. The internal unsigned
MNO 0.4.0 x64 NSIS currentUser installer
`My-Nature-Observations-0.4.0-windows-x64-internal-b9c1a85-setup.exe`
was 6,561,781 bytes, SHA-256
`29d1f2371291f6af763bf071b9ad3fbad727df3dc70cc5932cc31b885952f635`.

**Preparation.** Windows 11 Home x64 build 26300, WebView2 158.0.4370.61,
Rust and Cargo 1.100.0 on `x86_64-pc-windows-msvc`, native MSVC
14.43.34808, SDK 10.0.26100.0, Node 26.12.1, npm 11.20.0 and Tauri CLI
2.12.2. The locked build initially stopped on cargo-about 0.9.3
PowerShell ancestor detection. Approved native process launch succeeded.
The wrapper left no numeric exit result. Tauri completion and independent
package validation established the outcome. The first helper rejected a
legitimate fresh managed-generation layout before A0. Synthetic validation
of corrected v2 preceded capture after an extra normal close and restart.
Both helpers and the original staging manifest survive unchanged.

**Owner UI evidence — A–J PASS.** In a fresh standard account the owner
confirmed installation, normal startup, independent default-off modules,
language switching and preference persistence. Manual lookup, paste, edit
and deletion of a second list succeeded. The owner cancelled the picker,
attached a Desktop working copy in place of the prepared copy and saw the
preview after removing that external copy. Manual weather, cancelled and
confirmed fetch, reopening, journal linking, unlinking and relinking passed.
The owner confirmed eBird picker and review cancellation, import, read-only
source fields, linking, identical and changed reimport, restart, module
deactivation and reactivation and populated Backup and Open Export creation.
The Work forms remained blank templates. UI findings come from the owner,
including preference behaviour, which database equality cannot establish.

**Independent J3 and subsequent disposition.** The original J3 **FAIL**
correctly identified manual `Syntetiska Ängsjön` instead of the required
`Syntetiska Ängssjön`. The owner subsequently approved J3 as **COMPLETE /
PASS with an accepted fixture deviation**. The one-character difference is
functionally equivalent for this scenario. Coordinates (59.33, 18.07),
2026-11-12, 08:15–08:35, observations and associations match. The actual
name persists across populated checkpoints, both weather records and both
archives. Imported eBird source retains the fixture spelling. Cause unknown.
No product defect established, database correction or rerun. The original
FAIL report and fixture remain unchanged.

All seven transferred offline databases passed schema 13 integrity and
foreign-key checks. Source-before, source-after and destination hashes
matched. The helper checked identities, exit, exclusive access and absence
of sidecars. These stable offline copies provide no atomic live snapshot.

| Checkpoint | Database SHA-256 |
| --- | --- |
| A0 | `321b6bfb1d6716fac5489355c145094d4d19495823599a5ff4800a7b814ee26e` |
| B03 | `321b6bfb1d6716fac5489355c145094d4d19495823599a5ff4800a7b814ee26e` |
| P1 | `f9248da92c39ad61421d88e5d1d5f5c25bed2045083385e669df97affb64a5f0` |
| P2-initial | `685451fa94a02a20d4c15153a792a0b27eac6388579916d4b777a4b8be984135` |
| P2 | `1f54f3b2675750e6dbd139bff7970c86cc48e7d5c47b1813105dae3bcdbf240d` |
| P4 | `1f54f3b2675750e6dbd139bff7970c86cc48e7d5c47b1813105dae3bcdbf240d` |
| P4-i4 | `1f54f3b2675750e6dbd139bff7970c86cc48e7d5c47b1813105dae3bcdbf240d` |

A0 and B03 were empty. P1 retained one list (Great Tit 4, Eurasian Blue
Tit 1, Eurasian Magpie 3), two durable creation receipts, manual and fetched
weather and the manual journal link. The Great Tit JPEG decoded at 768 × 512,
90,192 bytes, SHA-256
`db4be886e662e4539f705b9fae0c10d046e5c5672163a285a58f63c89cc1ace1`.
The entry “Fågelobservationer – acceptanstest 3E” retained “Test av
kopplingen mellan journalen och fågelmodulen.” Weather association and
persistence were verified without evaluating meteorological accuracy.

P2-initial added only two visits, three active rows and the S990207001
journal link. P2 preserved all manual identities and content, both links,
both visit IDs and all three imported row IDs. Only the expected rows
changed. Great Tit 6 became 9 with fixture B's comment, Blue Tit X stayed
stored inactive and omitted S990207002 retained active Magpie 2. Two active,
one inactive, no duplicates or local additions. Local additions were not
exercised. No capture separates identical and changed reimports. P2 also
served as post-exit P3 with only UI evidence immediately before exit.
P2, P4 and P4-i4 matched physically and logically. Windows did not reproduce
the historically unresolved Ubuntu I-01 failure.

**W-01 and W-02 PASS.** Manual and imported changes correlated with
managed-admitted generation `7bf64aa1-bfa6-45f4-a5ad-df83181b8d8b`,
file ID `C60E92BD:001800000002463C`, across fresh processes. Checkpoint
metadata showed unchanged selection and initialization records, inactive
57,344-byte root database including identity and digest, and upgrade
operation `cbc79802-4d2e-4c19-be7d-1f77066332cd`. No fallback, publication
or recovery observed. Protected digests came from helper records. Migration
backup checks covered structure only.

**W-03 NOT RUN — accepted conditional omission.** No safe disposable
stale-operation setup was agreed as required by the original checklist.
The owner approved closure without that practical test. Step 204B2B passed
`schema13_manual_birds_use_windows_selected_generation` and
`ebird_import_uses_windows_selected_generation`. Automated stale-operation
rejection coverage is separate from practical UI verification.

**Archives PASS.** Scoped shared verification against P4-i4 passed member,
manifest, size, checksum and logical record checks for format 14, schema 13.
Backup SHA-256
`773a60a289bd50d5efa348e254f492e8ec4fd3bc1544ee1d659e9ac8c8abd764`
contained a logically equivalent, physically different SQLite database.
Open Export SHA-256
`f366745db6430d0cf21fa9493dbb4f95b45918426f9f086baa0a48c34b848b1d`
preserved portable records including inactive data, links, weather and
preview, with the expected reading view and no SQLite or external original.
The kit, BOM/CRLF CSVs and JPEG matched their checksums. No full production
content proof, Restore or Open Import was performed.

**Step 207C-F — COMPLETE / PASS.** The private Windows collection at
`~/MNO-acceptance/C11-Stage3E/` preserves the installer, common materials,
transfer, preparation and validation evidence, original J3 records,
separate owner disposition and macOS handoff. The synthetic junction is
recorded as metadata only. Independent verification passed for all 462 files
listed in root `SHA256SUMS.txt`, manifest SHA-256
`eb0cccd9f92131fb8ac76885b9845b7cdabcd0dea83af4c613a9ef02e43a577d`.
This local copy provides no independent disaster recovery.

#### Step 207D — macOS Stage 3E practical acceptance, 13 December 2026 — COMPLETE / PASS

On 13 December 2026 the owner accepted Step 207D-4 and formally closed
macOS acceptance. Package build and validation, environment preparation,
owner practical acceptance A–J and independent technical verification all
passed. The integrated revision was
`b9c1a85b751e63b9812931e0815e959a2f3a42c5`.

| Accepted evidence | Value |
| --- | --- |
| Internal package | `My-Nature-Observations-0.4.0-macos-arm64-internal-b9c1a85.dmg`, 11,684,532 bytes |
| DMG SHA-256 | `8d95036f7e5267aa8742ed6923a3e458dc9d645274abe31b57c1ec0d0da76bd0` |
| Build and tested platform | Apple Silicon arm64, macOS 27.2.1 (26B131), macOS SDK 27.2 |
| Deployment minimum | macOS 13.0 in the app plist and Mach-O metadata |
| Toolchain | Official Rustup Rust and Cargo 1.100.0 on `aarch64-apple-darwin`, rustfmt 1.11.0-stable, cargo-about 0.9.3 |
| Frontend and packaging | Node 26.15.0, npm 11.21.3, Tauri CLI 2.12.2, locked npm and Cargo dependencies |

**Build and package validation.** Initial sandboxed dependency fetches failed
DNS resolution. The approved locked retry succeeded. The first build inherited
umask 077 for bundle staging and produced owner-only permissions. It was
excluded from the handoff. A fresh target build under umask 022 reproduced the
accepted package modes. After normal notice generation and before bundling, the
five generated MPL source copies inherited mode 0600 from the Cargo cache.
Their modes were corrected to 0644 and their digests remained unchanged.
Source and the final signed bundle needed no edits.

The normal i18n, Svelte, frontend build and third-party notice steps passed.
Stage 2E used Node 26.14.0. The installed 26.15.0 version passed with the same
dependency locks. npm reported three advisories (low, moderate and high), an
fsevents install-script policy warning and an npm upgrade notice. The build
recorded the bundle-identifier suffix and Vite chunk-size warnings. The
previously observed `rust-objcopy` warning for unavailable `libLLVM.dylib`
recurred and STABS records remain in the binary. Retain the advisory and
debug-map observations for public-release assessment.

DMG integrity, read-only mount inspection, arm64 identity, bundle modes,
third-party notices and strict ad hoc signature checks passed. The internal
app is ad hoc signed, and the DMG is unsigned and non-notarized. Inspection
establishes the deployment minimum. Runtime acceptance covers the tested
macOS version.

**Owner-observed A–J — PASS.** The owner used an account-local installation
in a fresh standard account and verified empty startup, independent default-off
preferences, Swedish and English interfaces and preference persistence. Manual
lookup, paste, count editing, second-list deletion, picker cancellation,
attachment and preview survival after removal of the working JPEG passed.
The owner verified manual weather, fetch review cancellation and confirmation,
journal linking, unlinking and relinking. eBird picker and preview
cancellation, confirmed import, read-only source fields, linking, identical
and changed reimport, restart, module deactivation and reactivation, and
populated Backup and Open Export passed. Preference behaviour and UI actions
are owner evidence.

**Independent offline verification — PASS.** All five transferred databases
passed integrity and foreign-key checks at schema 13. P1 retained
`Syntetiska Ängssjön` (59.33, 18.07), 2026-11-12, 08:15–08:35, with
Great Tit 4, Eurasian Blue Tit 1 and Eurasian Magpie 3. The manual and fetched
weather, journal text, manual link and stored 768 × 512 JPEG preview matched
the accepted fixture and recorded state. The original photograph fixture
and both CSVs remained unchanged.

| Checkpoint or artifact | SHA-256 |
| --- | --- |
| P1-offline | `ae91e3c09142a2e5f2b0b3dcf011a63128b67e74ad431ff2d1604e0d8f6b7b34` |
| P2-initial | `6324a72cebc528603c5ab68c07e52f7bed4c90910692f36a9dac50138b4a652d` |
| P2/P3, P4 and P4-i4 | `ec77fa85a062e1a803f0b84db864e8eed220229375c665af656a1138c90ed533` |
| Stored photograph preview | `db4be886e662e4539f705b9fae0c10d046e5c5672163a285a58f63c89cc1ace1` |
| Backup | `5e4772add1a93e0306cdbf47b586df6cdc081309bb620769641c81ab486f6e3a` |
| Open Export | `c7ec172f1776fe8138e440fc7aa350b725d49c8b0d066eec5b98c78052d9fa3d` |

P2-initial matched both CSV A visits and all three active rows. P2 preserved
visit and row identities, both journal links, both weather records and the
manual data. Great Tit changed from 6 to 9 with the CSV B comment. Blue Tit
X remained stored as inactive, and the omitted S990207002 checklist and
active Magpie 2 were unchanged. P2/P3, P4 and P4-i4 were physically and
logically identical.

**Archives — PASS.** Both format-14 archives matched the final P4-i4 logical
state, including inactive data, relationships, photo metadata and preview.
The export's portable records and reading view passed. External original
photograph content was excluded under the existing contract. The original
Open Export filename was retained. Its repeated extension resulted from
pasting a filename while the save dialog's extension remained outside the
selection. An extra supplemental assertion of physical Backup database
identity failed. The embedded Backup database differed only at zero-based
SQLite header offsets 27, 43 and 95, and full logical equivalence passed the
unchanged verifier on its first run.

**Transfer and limits.** Owner-authorized administrative authentication
allowed read-only inventory and transfer as the disposable user without
permission changes. An initial refusal detected an unlisted Finder
`.DS_Store`. The retry verified its Finder metadata signature and preserved
it with the original inventory. Source and transferred evidence were
unchanged after review. A Zsh wrapper assigned to the reserved variable
`status` after verification. The command trace and completed verifier
outputs independently confirmed success.

The checkpoints were offline captures after normal termination, with
additional close/reopen cycles. P2-offline served as the P3 post-close
reference. No separate populated pre-close database copy, P2/P3
pre-termination PID transcript, initial empty snapshot or immediate
post-identical-reimport snapshot was available. Local eBird additions were
outside practical coverage. Archive comparison establishes the recorded
logical state. Full Restore and Open Import proof remains outside scope.
Ubuntu's original I1 failure remains historically unresolved. The
controlled Ubuntu retest and subsequent successful platforms establish
their own results.

**Step 207D-5 — COMPLETE / PASS.** The private macOS Step 207D collection
under the local C11 Stage 3E acceptance evidence root preserves the accepted
DMG, original reports and common materials, preparation and transfer
records, the offline evidence, both archives and verification logs. The
finalized collection is independently verified against its root
`SHA256SUMS.txt`. It is durable local evidence.

#### Stage 3E — Platform acceptances complete

The Ubuntu, Fedora, Windows and macOS platform-specific acceptances
(Steps 207A–D) are formally complete. The accepted builds used ordinary
package modes in private staging and verified packaging inputs before
bundling. Step 207E consolidates these results below, and Step 208 records
formal Stage 3 closure.

#### Step 207E — Consolidated Stage 3E assessment and decisions — COMPLETE / PASS

The owner accepted all four platform closures and confirmed green GitHub CI
for the macOS closure commit `fe0c5a3207e7de216c41118ed49b2b507fd228db`.
All installed-package acceptances used integrated implementation
`b9c1a85b751e63b9812931e0815e959a2f3a42c5` and internal MNO 0.4.0.
The platform sections retain the detailed evidence, exceptions and provenance.

| Step | Verified reference environment | Accepted internal package | Closure |
| --- | --- | --- | --- |
| 207A | Ubuntu 26.04.1 LTS amd64 | DEB, SHA-256 `7c583d4af858b2c56caf11afb7cd948f7154a4bce11e862fcf6fa7732d28e84a` | COMPLETE / PASS after controlled retest, 12 December 2026 |
| 207B | Fedora 45 KDE x86-64 | `My-Nature-Observations-0.4.0-fedora45-x86_64-internal-b9c1a85.rpm`, 7,892,785 bytes, SHA-256 `9e51016b331e9379662e468d6233eed93738d4a578b92deecce56eea1aefdbd5` | COMPLETE / PASS, 12 December 2026 |
| 207C | Windows 11 26H2 x64, accepted build 26300 | `My-Nature-Observations-0.4.0-windows-x64-internal-b9c1a85-setup.exe`, 6,561,781 bytes, SHA-256 `29d1f2371291f6af763bf071b9ad3fbad727df3dc70cc5932cc31b885952f635` | COMPLETE / PASS, 12 December 2026 |
| 207D | macOS 27.2.1 (26B131), Apple Silicon arm64 | `My-Nature-Observations-0.4.0-macos-arm64-internal-b9c1a85.dmg`, 11,684,532 bytes, SHA-256 `8d95036f7e5267aa8742ed6923a3e458dc9d645274abe31b57c1ec0d0da76bd0` | COMPLETE / PASS, 13 December 2026 |

Fedora used the accepted native RPM Rust and Cargo 1.100.0 profile. Windows
used Rust and Cargo 1.100.0, native MSVC 14.43.34808, SDK 10.0.26100.0,
WebView2 158.0.4370.61, Node 26.12.1, npm 11.20.0 and Tauri CLI 2.12.2.
macOS used official Rustup Rust and Cargo 1.100.0, macOS SDK 27.2, Node 26.15.0,
npm 11.21.3 and Tauri CLI 2.12.2. The macOS app was ad hoc signed and the
internal DMG was unsigned and non-notarized. The accessible Ubuntu Stage 3E
record identifies the installed DEB by target, revision and digest. Its
exact filename, byte count and full build log were unavailable for this
consolidation. Stage 2E package metadata refers to a different revision.

**Automated verification.** The accepted Steps 201–204 and 204C records
cover shared photo path handling, Birds, eBird, species registry and database
state regressions across the four targets. They also cover the
platform-specific Windows managed-generation safeguards, including
selected-generation creation and import and automated stale-operation
rejection. The accepted test counts and evidence boundaries remain in the
automated acceptance section. Step 207E reviewed the records.

**Owner practical acceptance.** Accepted A–J outcomes cover shared manual
Birds and species lookup/paste, saved places, manual and fetched visit
weather, native photo attachment and stored preview after removal of the
working original, and journal relationships. They also cover shared eBird
review, import and reimport, restart persistence, separate default-off
preferences and module disable/re-enable, and populated Backup and Open
Export. Preference behavior and UI actions are owner observations. Windows
W01/W02 established admission and publication into the selected generation
and preservation of inactive database and selection metadata. W03 remains
**NOT RUN** under the agreed conditional procedure. The Step 204B2B
selected-generation regressions and automated stale-operation coverage
remain distinct from practical W03.

**Independent technical evidence.** The accepted platform records establish
portable external-original path metadata and retained previews without
embedding the originals, preservation of manual data and both links,
stable imported visit and row identities, Great Tit 6 to 9, stored inactive
Blue Tit and unchanged omitted Magpie checklist. Populated restart
checkpoints and the format-14 Backup and Open Export results support
schema-13 persistence and archive equivalence within each contract.
Platform-specific publication participates in the same data-safety and
user-facing contract. This consolidation used the accepted Ubuntu, Fedora
and Windows closure records, and available local macOS reports. It did not
reverify raw evidence on the other machines.

**Accepted fixture differences and limits.** The owner-accepted Ubuntu
manual fixture differences remain specific to that acceptance. The exact
substituted values are unavailable in the accessible closure record and
are not reconstructed here. Fedora used Testplats (60.8034, 16.38786),
2026-12-10, Great Tit 5, Eurasian Blue Tit 2 and Common Blackbird 1. Windows
used `Syntetiska Ängsjön` for the manual saved place. Its original independent
FAIL and subsequent approved deviation remain in Step 207C. The common
fixture remains authoritative for future use. Existing checkpoint and
transcript gaps remain as recorded. Offline copies are non-atomic, local
eBird additions were not exercised practically, and archive equivalence
does not establish Restore or Open Import behavior. Full Linux Restore
acceptance and Open Import remain Stage 4 work. Older operating systems,
other Linux distributions and Windows ARM were outside practical acceptance.

**Unresolved Ubuntu I1.** The original restart showed missing previously
reported saved content. The original database was investigated and no
cause was established. The controlled retest passed without corrective
source changes, followed by successful Fedora, Windows and macOS results.
The original failure remains unresolved and does not block the agreed
work. Reopen the investigation only with new relevant evidence. On
recurrence, stop at the first discrepancy, preserve the available evidence
and process and admitted database identity, and investigate before
continuing the affected work. Avoid destructive or speculative corrections.

#### Step 207E — Owner-approved development and release decisions

1. **One shared application.** Use the platform-independent default,
   equivalent user-facing behavior and safeguards across targets, and
   proportionality. Keep these principles in the existing
   [development and production guide](MNO_Development_Production_Environments.md#cross-platform-development-principle).
2. **Build and packaging.** Use the guide's locked, native and verified build
   process. Review actual LF/CRLF bytes and checkout consistency on Windows,
   cargo-about's Windows execution context, Linux sandbox child-process
   restrictions, recorded tool versions and reproducible dependency
   installation. Fedora and macOS demonstrated that private staging can
   coexist with standard payload modes, including when cache permissions
   propagate into build inputs. These are build or environment lessons.
   The owner authorized no separate build-infrastructure work or speculative
   permission framework.
3. **Risk-based verification.** Use the guide's three levels for routine,
   milestone and high-risk work, with the established collaborative workflow,
   proportionate documentation, and owner-monitored CI. Reuse shared
   verification where useful. The C11 exercise creates no standing
   requirement for a permanent acceptance framework.
4. **Risks and public-release review.** Preserve Ubuntu I1 and the accepted
   limitations above. Treat permissions and line endings as build lessons
   and sandbox restrictions as environment observations. Assess npm advisory
   impact and remediate as warranted no later than public release preparation.
   Review debug information and embedded build paths, signing and
   notarization for distribution. Vite bundle-size warnings are non-blocking
   absent a demonstrated performance problem. No separate stabilization or
   risk-remediation work package was authorized. User-data safety remains
   fundamental.
5. **Complete C11 within scope.** Complete 207E, formally close Stage 3 in
   Step 208, assess and complete Stage 4 Restore and Open Import, formally
   close C11, then prepare the public release. Review existing functionality
   and concrete remaining gaps before implementation. Preserve working
   functionality and apply shared code, data safety and risk-based verification
   from the outset.
6. **Next public release and feature freeze.** Base the release on completed
   C11 including Stage 4. After C11 closure, freeze features and allow only
   necessary corrections, security work and release preparation. Defer
   additional species groups, Birds, journal and photo features, new themes
   or unrelated visuals, additional package formats such as Flatpak and
   extensive unneeded build automation. Preserve the existing roadmap for
   review after release. These examples assign no new work or priority.
   Release preparation covers security, packaging and distribution, signing
   and notarization, install and upgrade checks, supported environments,
   licenses and notices, user documentation and release notes, and
   proportionate final acceptance. The public version and date are open.
   Version 0.4.0 identifies the internal packages.
7. **Official operating-system support.** Follow the guide's limited,
   release-verified support policy. The four reference environments above
   describe Stage 3E coverage, and the final public support matrix will come
   from the public release verification. The current DMG’s technical
   deployment minimum is macOS 13.0; its only practically verified macOS
   version in this acceptance is 27.2.1. Keep data migration, upgrade and
   archive commitments distinct from operating-system support.

**Readiness.** The owner accepted the consolidated results and decisions
without amendment and authorized formal Stage 3 closure in Step 208.

#### Step 208 — Formal C11 Stage 3 closure, 13 December 2026 — COMPLETE / PASS

The owner formally closed C11 Stage 3 on 13 December 2026, following
acceptance of Step 207E and confirmation of green GitHub CI for
`22288428926e3bea193febfeff8d70ccd513975e`. The accepted integrated
implementation is `b9c1a85b751e63b9812931e0815e959a2f3a42c5`, internal
MNO 0.4.0. Shared Birds and eBird implementation and the agreed automated
and practical cross-platform verification are complete. No Stage 3 blockers
remain within the accepted scope.

The automated acceptance record, Steps 207A (Ubuntu), 207B (Fedora),
207C (Windows), 207D (macOS), and the Step 207E consolidated assessment
above retain the evidence, accepted deviations and limitations. The original
Ubuntu I1 incident remains unresolved with its accepted disposition. Windows
W03 remains NOT RUN. Practical Stage 3E did not exercise local eBird
additions. Archive equivalence does not establish full Restore or Open Import
behavior. Official support remains limited to current, actually verified
environments under the agreed support policy.

#### Transition after Stage 3

1. **Step 208 — Formal Stage 3 closure.** COMPLETE / PASS.
2. **Step 209A — Cleanup inventory and proposal.** Identify temporary Mac
   Stage 3 worktrees, build and transfer directories, duplicate reports,
   temporary scripts, installation packages and other working material.
   Compare with the durable acceptance collection and propose what to retain
   and what can safely be removed. Submit the proposal for owner review.
   Step 209A authorizes inventory only.
3. **Step 209B — Owner-approved cleanup.** Remove only what the owner
   explicitly approves after Step 209A. Preserve durable acceptance evidence,
   reusable fixtures and verification tools, the ordinary development
   environment, repository integrity and all ordinary MNO user data.
   Verify retained material and repository state afterward. Consider the
   temporary macOS acceptance account for Stage 4 reuse. Its deletion or
   modification is outside this authorization. Separate work orders will
   define the cleanup boundaries.
4. **Stage 4 — Restore and Open Import.** Assess existing behavior and
   implement the concrete remaining gaps within the previously agreed scope.
5. **Formal C11 closure.** COMPLETE / PASS, 15 December 2026, recorded below.
6. **Separate public-release preparation.** Owner-approved transition is recorded below. This is planning direction, not authorization to begin implementation.
7. **Next public MNO release.** Include completed C11 functionality through
   Stage 4. The public version, release date and final supported-environment
   matrix remain undecided.
8. **Resume ordinary product development.**

Step 208 closed Stage 3 only. Subsequent owner approval formally closed C11
after Stage 4. Public-release authorization remains separate.

#### Step 209D — Post-Stage 3 cleanup and CI closure (COMPLETE / PASS)

**Step 209A — COMPLETE / PASS.** The owner approved ten removal candidates.
**Step 209B — BLOCKED.** Sandbox restrictions stopped cleanup after five
removals. **Step 209B-1 — COMPLETE / PASS.** The remaining five were removed,
bringing the total to ten and approximately 5.76 GiB of allocated material.
No increase in filesystem free space was confirmed.

All 141 original acceptance manifest entries passed verification. All twelve
unique npm debug logs were preserved and verified separately. The ordinary
development environment, both earlier C11 worktrees, isolated acceptance
account and reusable Stage 4 evidence were retained.

**Step 209C — COMPLETE / PASS.** The project adopted [lightweight documentation-only CI](testing.md#documentation-only-ci)
while retaining full application verification for all other changes. The
owner confirmed green full hosted CI for implementation
`29f21738e6d360b66ed038d17cc5ce8a3246656f`. PR #45 integrated it into
`main` in merge commit `1b7d4097e0a573aca0b22db0d9ff20f10bb056a2`.

**Step 209C-1 — COMPLETE / PASS.** Codex verified the documentation-only
classification locally for `636f63c2e80b5d77ce2f30fcde3d1da16cdd953c`.
The owner confirmed that the hosted classifier returned `documentation-pass`,
all four existing named checks succeeded on Ubuntu and application tests,
builds and packaging were skipped.

The owner accepted both hosted paths. Only changes confined to the explicit
documentation allowlist qualify for lightweight checks. Other changes and
uncertain classifications receive full verification. Manual full runs remain
available. Application test coverage and ordinary check names are unchanged.
No CI implementation blocker remains.

## C11 Stage 4

**15 December 2026 — Internal technical acceptance PASS.** The owner accepted
Step 214C for MNO 0.4.0 at `62815a54b325f58c11c1880ff141381abc74f3f7`
(tree `d54fc62fd8975181491c44bfd103b854845c735f`). Implementation is complete.
Automated verification (212C-1), native package verification (213E) and
installed acceptance on all four environments passed within the agreed scope.
No material safety blocker remains in that scope.

**Step 215 — Documentation and integration.** This record completes the
documentation. Integrated Stage 4 closure requires successful applicable
checks and integration of the implementation and documentation into `main`.
The combined PR requires [full CI](testing.md#documentation-only-ci).
The owner confirmed successful applicable PR and main CI. Formal C11 closure
and public release authorization remain separate decisions.

## Formal C11 closure — COMPLETE / PASS

**15 December 2026 — Owner-approved closure.** The owner accepted Step 216
with its reported limitations and formally accepted the complete C11
initiative as **COMPLETE / PASS within its documented and owner-approved
scope**. All four implementation stages are accepted. No further
implementation or technical verification is required to close C11. Stage 1
Windows upgrade, Stage 2 shared schema and upgrade (including Step 199B),
Stage 3 Birds and eBird (formally closed in Step 208), and Stage 4 Backup
Restore and Open Import are accepted. This closure references their existing
implementation, automated verification, practical acceptance and closure
records rather than replacing them.

C11 began with Windows-focused upgrade, data preservation, installation and
build/localization objectives. Owner-approved scope expanded it to shared
cross-platform schema, Birds/eBird, portable photo metadata and Backup Restore
and Open Import. Implementation, automated verification, installed practical
acceptance and formal owner approval are distinct evidence categories. This
formal closure records owner approval within the accepted scope; it does not
claim every possible platform/archive combination or power-loss scenario was
tested.

Step 216 is accepted as a completed assessment assignment with its original
status **PARTIAL**. The owner accepts its limitations: live remote verification
was unavailable because of DNS resolution failure; remote main freshness and
live CI were not independently reverified during that assessment; some private
historical evidence artifacts were unavailable in the checkout; and the
delivered report text omitted its absolute report path and SHA-256 checksum.
The local baseline matched the accepted Stage 4 integration, and the owner had
confirmed successful PR and main CI. Step 216's status is not retroactively
changed.

Previously accepted limitations and verification boundaries remain in force.
Ubuntu I1 remains unresolved, accepted as non-blocking and subject to
monitoring. Windows W03 was not run under its accepted conditional procedure.
Practical Stage 3 acceptance did not cover local eBird additions. Physical
power-loss durability was not demonstrated, and exhaustive archive/platform
combinations were not required. Accepted Stage 4 evidence reuse and practical
verification boundaries remain valid. External original photographs remain
untouched, and original photo path metadata is preserved independently of
local accessibility. Accepted work is not reopened without new material
evidence.

Internal acceptance of MNO 0.4.0 does not authorize or establish public
distribution readiness. Outstanding public-release requirements and deferred
improvements transfer to subsequent release preparation or later development.
The owner approved transition to a separate release-preparation phase with
this planning structure:

1. **Release preparation — Part 1, scope and distribution strategy.** Decide
   public scope, supported operating systems and architectures, signing and
   notarization strategy, distribution channels and installation trust, costs
   and sustainable maintenance, published upgrade baselines, and public
   acceptance criteria.
2. **Release preparation — Part 2, stabilization and user experience.** Plan
   clearer selected Backup/Open Export identification, Swedish singular/plural
   correction, release build configuration and artifact hygiene, embedded
   build paths and debug information, proportionate warning triage, and user
   documentation.
3. **Release preparation — Part 3, Release Candidate and acceptance.** Plan
   final native packages, representative published-version upgrades, clean
   installation/startup, relevant uninstall and data-retention behavior,
   distribution integrity/trust verification, impact-based reuse of accepted
   C11 evidence, and final owner acceptance.
4. **Public release.** Requires separate explicit owner authorization.

This planning direction is not a detailed implementation roadmap or authority
to begin release work. Public version, date, exact scope, supported OS versions
and architectures, signing services/budget, distribution channels, detailed
assignments and feature-freeze boundary remain undecided for owner-led
discussion. Existing outstanding items remain recorded under Deferred
improvements and public release, Stage 2 limitations, Stage 3 acceptance
boundaries, and `docs/development/testing.md` (including the historical
`managed_target_probe` consideration). Additional package formats and update
infrastructure remain possible later improvements. Do not duplicate those
backlogs or treat this closure as public release authorization.

### Replacement and recovery

Backup Restore and MNO Open Import replace the entire journal after explicit
confirmation. Entries and places absent from the incoming journal disappear
from the active view. No merge occurs. The platforms share archive parsing,
version and document checks, candidate preparation and logical verification.
Verification covers identifiers, timestamps, document versions, saved places,
weather, manual and imported bird records (including inactive records), links,
preview bytes and nullable captions. Preserve original photo paths as metadata
even when the receiving OS uses different path syntax. Replacement does not
resolve, open or modify external originals. Language, Birds enablement and
other local preferences remain outside the journal.

Protect the journal actually admitted for editing before replacement. Open
Import creates and verifies a separate protective Backup. Failure to establish
required protection prevents publication. macOS and Linux share file
activation, retained protection and recovery through persisted operation
state. Windows uses a separate publication boundary because NTFS sharing,
open-handle and durability requirements differ. It retains the original root
and earlier generations, publishes a pending generation selection and
verifies the selected candidate on startup before recording admission.
An uncertain publication must block unsafe editing or fallback to an
inactive journal. When restart is required the editor is unavailable.
The user closes MNO normally and starts it manually for verification.

The accepted Open Import range is Open Export formats 5–14 with corresponding
schemas 4–13, subject to version and document validation. Ordinary Windows
Restore accepts Backup format 5/schema 4 and format 14/schema 13. Intermediate
Backup formats 6–13 remain unsupported by that Windows path. The installed
exercises focused on format 14/schema 13. No exhaustive historical combination
claim or change to schemas or archive formats follows from this record.

### Internal acceptance matrix

Steps 210–211 established the design and implementation. Steps 212–214
combined frontend and native Rust checks, internal package inspection,
installation, startup and practical portability. The four accepted package
types were macOS DMG, Windows NSIS, Ubuntu DEB and Fedora RPM.
Reused results depend on
the accepted revision impact assessments. Earlier test totals belong to
their original revisions. The table summarizes the approved 214C assessment.
The Ubuntu and Fedora details also use the owner's confirmations from the
previously accepted 214B3 and 214B4-1 reports, which were unavailable for
direct local review in 214C.

| Environment | Installed application evidence | Automated or representative coverage and limits |
| --- | --- | --- |
| macOS | Internal DMG, installation, startup and agreed practical visit accepted in 214B2. Ubuntu exercised both incoming macOS archive types. | Accepted native checks and impact-based reuse. Shared activation and recovery with Linux. No additional per-case claims from the handoff alone. |
| Windows | NSIS installation and archive pair in 214B1. Eight P8 controls in 214B5. Four sequential replacements in 214B5-1, all with verified restart and persistent edits. | Automation covered both established root and selected generation, protection failures, interrupted publication and uncertain acknowledgement. |
| Ubuntu | Primary Linux reference. 214B3 accepted local Backup Restore, local Open Import, Backup Restore from macOS and Open Import from macOS. | Explicit installed editing-lock observation remained limited. Automated barriers and other installed observations support the safety assessment. |
| Fedora | Complementary RPM acceptance in 214B4-1. One Windows Backup Restore. The owner confirmed the editor was inaccessible. Birds stayed disabled through replacement and restart. | Native automation and Ubuntu represent additional import and negative cases. Manual and imported birds survived. Reactivating Birds required no reimport. Links, photo preview, caption and a new edit after restart were verified. |

The Windows sequence was Fedora Backup Restore, Ubuntu Open Import, local
Backup Restore and local Open Import. Both local archives represented the
same frozen source. Before each replacement the owner confirmed the selected
filename and whole-journal warning. In all four cases the restart screen
blocked access to the editor. Each new generation matched its intended
source after manual restart. Previous target markers disappeared from the
active journal. New markers survived restart. The inactive root and four
previous generations remained intact. Both import protections matched the
immediately preceding selected journal, including its marker. No unexpected
initialization or fallback was identified.

Windows comparisons used an independent Fedora producer reference and a
Backup-derived Ubuntu reference supported by cross-format equivalence and
accepted producer verification. Windows observations covered language and
Birds without individually inventorying every preference. P8 covered picker
and confirmation cancellation, wrong type and damaged input in both flows.
The picker blocked wrong types. MNO rejected damaged copies. Offline state
was unchanged through restart.

### Decisions and deviations

- The owner retained equal safety and automation requirements for both Linux
  distributions. Ubuntu supplied representative workflow coverage. Fedora
  omitted additional practical Open Import and negative cases to avoid
  repeating that work. Practical P9 was omitted based on accepted automated
  historical migration evidence. Fault injection does not establish physical
  power-loss durability.
- Windows 212B2 and 212B2A were blocked by environment restrictions. The
  native toolchain resolved a notices check. 212B2B and 212B2D recorded
  failures in test setup and source inspection. Corrections used read-only
  export sources, isolated the Unix test launcher and established actual
  admission layouts and private protection directories. After local branch
  alignment resolved the 212B2E block, 212B2E-1 passed. The final implementation
  also enabled retained installation marker checks during Linux recovery.
- Two wrong Backup selections were operator errors. Fedora 214B4 was
  BLOCKED after incorrect selection and completed successfully in 214B4-1.
  Windows 214B5 was BLOCKED for lack of two qualified natural schema-13
  roots without selection. Fresh startup already selected a generation.
  The owner retained automated first-selection coverage and approved the
  successful 214B5-1 sequence instead of constructing artificial profiles.
  Additional Fedora Open Import and Ubuntu Backup Restore on Windows were
  intentionally omitted.
- Evidence collection retained the original stops. Hash letter case,
  a protective filename assumption, export placement and an empty shutdown
  response were resolved in the verification procedure without repeating
  replacements. Accepted compiler, test and build warnings remain deferred,
  including incomplete attribution of some historical Windows test warnings.
  Stage 3 Ubuntu I1 remains unresolved with its accepted nonblocking disposition.

### Deferred improvements and public release

- Reduce wrong-archive selection by showing the selected Backup or Open
  Export filename prominently at confirmation. Consider recorded archive
  creation time where available, source characteristics, entry count and
  date range. Filesystem modification time cannot establish archive creation.
- Correct the Swedish singular observed on Ubuntu from `1 platser` to `1 plats`.
- Evaluate common build settings first for embedded build paths and debug
  information, including macOS debug maps, Windows CodeView references and
  Linux build paths. Internal acceptance establishes no public distribution
  readiness. Public signing, macOS notarization and distribution validation
  require separate decisions and verification.

## Historical Linux handoff from the Windows 0.1.0 Preview

The original handoff identified the Linux desktop feasibility and packaging
assessment below. Carry these checks into the shared stages above.

Start by mapping the production platform gates and the Linux application-data
path, then compare that inventory with Ubuntu CI coverage. Identify
which actions are usable and which are restricted across Backup,
Export, Restore and Recovery, including path handling and isolation
of synthetic test journals.

Review WebKitGTK and other Tauri system dependencies, compare AppImage
and Debian packaging, and identify the minimum native desktop and CI
acceptance checks. Review target-specific license and third-party
notice packaging, distribution limits and user-facing instructions.
Keep the distribution and package format open until the assessment
is complete.

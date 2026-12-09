import { fileURLToPath } from "node:url";
import { basename, delimiter, dirname, resolve } from "node:path";
import { readFileSync } from "node:fs";
import { assertNoAlternativeSysroot, resolveReleaseTarget, verifyReleaseToolchain } from "./notices/toolchain-profile.mjs";

export const developmentConfig = fileURLToPath(new URL("../src-tauri/tauri.dev.conf.json", import.meta.url));

export function tauriArguments(args) {
  const boundary = args.indexOf("--");
  const cli = boundary < 0 ? args : args.slice(0, boundary);
  const development = cli[0] === "dev" || (cli[0] === "build" && cli.includes("--debug"));
  // Apply our identity last, before any arguments forwarded to the application.
  return development
    ? [...cli, "--config", developmentConfig, ...(boundary < 0 ? [] : args.slice(boundary))]
    : args;
}

export function prepareTauriRelease(args, { env = process.env, cwd = process.cwd(), verify = verifyReleaseToolchain } = {}) {
  const hostTarget = ({ darwin: "aarch64-apple-darwin", win32: "x86_64-pc-windows-msvc", linux: "x86_64-unknown-linux-gnu" })[process.platform];
  const cargoCwd = basename(cwd) === "src-tauri" ? cwd : resolve(cwd, "src-tauri");
  const { target, cargoArgs } = resolveReleaseTarget({ args, env, cwd: cargoCwd, hostTarget });
  assertNoAlternativeSysroot({ env, args: cargoArgs, cwd: cargoCwd, target });
  const app = resolve(fileURLToPath(new URL("..", import.meta.url)));
  const root = resolve(app, "licensing");
  const official = JSON.parse(readFileSync(resolve(root, "evidence/af4a49be5da26d2b38bb28159c31b58f75c5931a789381711da742ad9af0697a.json"), "utf8"));
  const fedora = JSON.parse(readFileSync(resolve(root, "evidence/4d000e16bf5089dc9c49174e2bee1517055b308c4dc81d37a48bd4a6b4590f33.json"), "utf8"));
  const toolchain = verify({ target, profileData: official, fedoraProfileData: fedora, cargoArgs, cwd: cargoCwd });
  return { target, cargoArgs, toolchain };
}

export async function runTauriCommand(args, { run, env = process.env, cwd = process.cwd(), verify = verifyReleaseToolchain } = {}) {
  const boundary = args.indexOf("--");
  const cli = boundary < 0 ? args : args.slice(0, boundary);
  if (cli.some(arg => arg === "build" || arg === "bundle")) {
    const { target, toolchain } = prepareTauriRelease(args, { env, cwd, verify });
    env.RUSTC = toolchain.rustc;
    env.CARGO = toolchain.cargo;
    env.CARGO_BUILD_TARGET = target;
    env.TAURI_ENV_TARGET_TRIPLE = target;
    const toolchainBins = [...new Set([dirname(toolchain.cargo), dirname(toolchain.rustc)])];
    env.PATH = [...toolchainBins, env.PATH || ''].filter(Boolean).join(delimiter);
  }
  return run(tauriArguments(args), "npm run tauri");
}

if (resolve(process.argv[1] ?? "") === fileURLToPath(import.meta.url)) {
  const { run, logError } = await import("@tauri-apps/cli");
  try {
    const args = process.argv.slice(2);
    await runTauriCommand(args, { run });
  }
  catch (error) { logError(String(error)); process.exitCode = 1; }
}

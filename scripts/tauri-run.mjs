import { spawnSync } from "node:child_process";
import { existsSync } from "node:fs";
import { homedir, platform } from "node:os";
import { join } from "node:path";

const cargoBin = join(homedir(), ".cargo", "bin");
const cargoExe = join(cargoBin, platform() === "win32" ? "cargo.exe" : "cargo");

if (!existsSync(cargoExe)) {
  console.error(
    "Rust (cargo) not found. Install: https://rustup.rs\n" +
      "Then restart the terminal / IDE.",
  );
  process.exit(1);
}

const pathKey = platform() === "win32" ? "Path" : "PATH";
const sep = platform() === "win32" ? ";" : ":";
const env = {
  ...process.env,
  [pathKey]: `${cargoBin}${sep}${process.env[pathKey] ?? process.env.Path ?? ""}`,
};

const args = process.argv.slice(2);
if (args.length === 0) {
  console.error("Usage: node scripts/tauri-run.mjs <dev|build|...>");
  process.exit(1);
}

const result = spawnSync("npx", ["tauri", ...args], {
  env,
  stdio: "inherit",
  shell: true,
});

process.exit(result.status ?? 1);

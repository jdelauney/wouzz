#!/usr/bin/env node
// Construit l'installeur à publier sans laisser de chemin personnel dans le programme, puis le vérifie.
// Les compilateurs y écrivent sinon le chemin des sources :
//  - Rust, celui de ses bibliothèques (C:\Users\<session>\.cargo\…) ; à remplacer par
//    `trim-paths = "object"` (profil release de Cargo.toml) à partir de Rust 1.101 ;
//  - le compilateur C++ de Microsoft, celui de whisper.cpp, copié dans le dossier du projet.
//
//   npm run installeur                  installeur signé
//   npm run installeur -- --no-sign     sans le certificat du projet
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { homedir } from "node:os";
import path from "node:path";
import process from "node:process";

const root = path.resolve(import.meta.dirname, "..");
const home = homedir();

// Séparateur \x1f de Cargo : un nom de session avec une espace reste un seul argument.
const inherited = process.env.RUSTFLAGS?.split(/\s+/).filter(Boolean) ?? [];
const rustFlags = [...inherited, `--remap-path-prefix=${home}=~`];

// CL : options que cl.exe ajoute à chaque appel. /d1trimfile n'est pas documentée par Microsoft,
// d'où la vérification du programme plus bas. Barre finale doublée : `\"` serait lu comme un guillemet.
const clFlags = [process.env.CL, `/d1trimfile:"${root}\\\\"`]
  .filter(Boolean)
  .join(" ");

// Les licences des composants embarqués, jointes à l'installeur, suivent les versions construites.
const licenses = spawnSync(
  process.execPath,
  [path.join(import.meta.dirname, "licences.js")],
  { cwd: root, stdio: "inherit" },
);
if (licenses.status !== 0) process.exit(licenses.status ?? 1);

const build = spawnSync(
  process.execPath,
  [
    path.join(root, "node_modules/@tauri-apps/cli/tauri.js"),
    "build",
    ...process.argv.slice(2),
  ],
  {
    cwd: root,
    stdio: "inherit",
    env: {
      ...process.env,
      CARGO_ENCODED_RUSTFLAGS: rustFlags.join("\x1f"),
      CL: clFlags,
    },
  },
);
if (build.status !== 0) process.exit(build.status ?? 1);

const program = readFileSync(
  path.join(root, "src-tauri/target/release/wouzz.exe"),
);
const found = [home, root].filter((folder) =>
  [folder, folder.replaceAll("\\", "/")].some(
    (text) =>
      program.includes(Buffer.from(text, "utf8")) ||
      program.includes(Buffer.from(text, "utf16le")),
  ),
);
if (found.length > 0) {
  console.error(
    `Le programme contient encore ${found.join(" et ")} : ne publiez pas cet installeur.\n` +
      "Si whisper a été compilé sans ce script, effacez sa compilation puis recommencez :\n" +
      "cargo clean --release -p whisper-rs-sys --manifest-path src-tauri/Cargo.toml",
  );
  process.exit(1);
}
console.log("Aucun chemin personnel dans le programme.");

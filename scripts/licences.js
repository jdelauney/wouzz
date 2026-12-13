#!/usr/bin/env node
// Écrit LICENCES-TIERCES.txt : les composants embarqués dans Wouzz et leurs textes de licence. Le fichier
// est joint à l'installeur (`bundle.resources` de tauri.conf.json).
//  - Rust : les bibliothèques liées au programme, d'après `cargo tree` (sans les outils de compilation) ;
//  - interface : les paquets npm que Vite met vraiment dans les pages, plus les styles et les polices ;
//  - code tiers copié dans ces composants : whisper.cpp, chargeur WebView2.
// Un composant sans texte de licence utilisable arrête le script : rien ne manque en silence.
//
//   node scripts/licences.js     (lancé aussi par npm run installeur)
import { execFileSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import path from "node:path";
import process from "node:process";
import { build } from "vite";

const root = path.resolve(import.meta.dirname, "..");
const MANIFEST = path.join(root, "src-tauri/Cargo.toml");
const TARGET = "x86_64-pc-windows-msvc";
const OUTPUT = path.join(root, "LICENCES-TIERCES.txt");
const LICENSE_FILE = /^(un)?licen[sc]e|^copying|^copyright|^notice/i;
// Lus par Tailwind et non par Vite : ils n'apparaissent pas parmi les modules des pages.
const STYLE_PACKAGES = ["tailwindcss", "tw-animate-css"];
// Paquets publiés sans leur texte : celui du paquet voisin, de même auteur et de même licence.
const SAME_LICENSE_AS = {
  "alloc-stdlib": "alloc-no-stdlib",
  "react-remove-scroll-bar": "react-remove-scroll",
  "whisper-rs-sys": "whisper-rs",
};

const run = (command, args) =>
  execFileSync(command, args, {
    cwd: root,
    encoding: "utf8",
    maxBuffer: 256 * 1024 * 1024,
  });

const readText = (file) =>
  readFileSync(file, "utf8")
    .replace(/^﻿/, "")
    .replaceAll("\r\n", "\n")
    .split("\n")
    .map((line) => line.trimEnd())
    .join("\n")
    .trim();

/** Les textes de licence posés à la racine d'un paquet. */
const licenseTexts = (folder) =>
  readdirSync(folder, { withFileTypes: true })
    .filter((entry) => entry.isFile() && LICENSE_FILE.test(entry.name))
    .map((entry) => readText(path.join(folder, entry.name)))
    .filter(Boolean);

const sysroot = run("rustc", ["--print", "sysroot"]).trim();

/** Paquet sans fichier de licence : le texte standard de la licence qu'il déclare, livré avec Rust. */
function standardTexts(license, authors) {
  const id = ["MIT", "Apache-2.0", "Unicode-3.0"].find((known) =>
    license.split(/ OR | AND |\/|[()]/).includes(known),
  );
  const file = path.join(sysroot, `share/doc/rust/licenses/${id}.txt`);
  if (!id || !existsSync(file)) return [];
  const holders = authors.length > 0 ? authors.join(", ") : "ses auteurs";
  return [`Copyright : ${holders}\n\n${readText(file)}`];
}

function rustComponents() {
  const args = ["--manifest-path", MANIFEST, "--locked"];
  const tree = run("cargo", [
    "tree",
    ...args,
    "--target",
    TARGET,
    "-e",
    "normal,no-proc-macro",
    "--prefix",
    "none",
    "--format",
    "{p}",
  ]);
  const linked = new Set(
    tree.split(/\r?\n/).map((line) => line.split(" ").slice(0, 2).join(" ")),
  );
  const metadata = JSON.parse(
    run("cargo", [
      "metadata",
      ...args,
      "--format-version",
      "1",
      "--filter-platform",
      TARGET,
    ]),
  );
  return metadata.packages
    .filter((crate) => crate.name !== "wouzz")
    .filter((crate) => linked.has(`${crate.name} v${crate.version}`))
    .map((crate) => {
      const folder = path.dirname(crate.manifest_path);
      const license = crate.license ?? "voir le texte";
      const found = licenseTexts(folder);
      // Les adresses e-mail des auteurs ne sont pas utiles ici.
      const authors = crate.authors.map((a) => a.replace(/\s*<.*>/, ""));
      return {
        name: crate.name,
        version: crate.version,
        license,
        source: `https://crates.io/crates/${crate.name}/${crate.version}`,
        folder,
        texts: found.length > 0 ? found : standardTexts(license, authors),
      };
    });
}

/** Le dossier du paquet npm qui contient ce module, ou `undefined` pour le code de Wouzz. */
function packageFolder(moduleId) {
  const file = moduleId.replace(/^\0/, "").split("?")[0].replaceAll("\\", "/");
  return file.match(/^.*\/node_modules\/(?:@[^/]+\/)?[^/]+/)?.[0];
}

async function interfaceComponents() {
  const folders = new Set(
    STYLE_PACKAGES.map((name) =>
      path.join(root, "node_modules", name).replaceAll("\\", "/"),
    ),
  );
  await build({
    root,
    logLevel: "error",
    build: { write: false },
    plugins: [
      {
        name: "wouzz-licences",
        generateBundle(_options, bundle) {
          const modules = Object.values(bundle).flatMap((chunk) =>
            chunk.type === "chunk" ? Object.keys(chunk.modules) : [],
          );
          for (const folder of modules.map(packageFolder))
            if (folder) folders.add(folder);
        },
      },
    ],
  });
  // Les polices passent par les feuilles de style.
  const theme = readFileSync(path.join(root, "src/styles/theme.css"), "utf8");
  for (const [, name] of theme.matchAll(/@import "(@fontsource\/[^/"]+)/g))
    folders.add(path.join(root, "node_modules", name).replaceAll("\\", "/"));

  return [...folders].map((folder) => {
    const manifest = JSON.parse(
      readFileSync(path.join(folder, "package.json"), "utf8"),
    );
    return {
      name: manifest.name,
      version: manifest.version,
      license: manifest.license ?? "voir le texte",
      source: `https://www.npmjs.com/package/${manifest.name}/v/${manifest.version}`,
      texts: licenseTexts(folder),
    };
  });
}

/** Le code tiers copié dans une bibliothèque Rust, qui ne figure pas parmi les paquets. */
function copiedComponents(crates) {
  const whisper = crates.find((crate) => crate.name === "whisper-rs-sys");
  const folder = path.join(whisper.folder, "whisper.cpp");
  const header = readText(
    path.join(folder, "ggml/src/ggml-cpu/llamafile/sgemm.cpp"),
  ).split("\n\n")[0];
  return [
    {
      name: "whisper.cpp et ggml",
      version: `(copie de whisper-rs-sys ${whisper.version})`,
      license: "MIT",
      source: "https://github.com/ggml-org/whisper.cpp",
      texts: [readText(path.join(folder, "LICENSE"))],
    },
    {
      name: "llamafile (tinyBLAS)",
      version: "(copie de whisper.cpp)",
      license: "MIT",
      source: "https://github.com/mozilla-ai/llamafile",
      texts: [header.replace(/^\/\/ ?/gm, "")],
    },
    {
      name: "Microsoft Edge WebView2 (chargeur)",
      version: "(copie de webview2-com-sys)",
      license: "BSD-3-Clause",
      source: "https://www.nuget.org/packages/Microsoft.Web.WebView2",
      texts: [readText(path.join(import.meta.dirname, "licence-webview2.txt"))],
    },
    {
      name: "Bibliothèque standard de Rust",
      version: run("rustc", ["--version"]).split(" ")[1],
      license: "MIT OR Apache-2.0",
      source: "https://github.com/rust-lang/rust",
      texts: standardTexts("MIT", ["The Rust Project Developers"]),
    },
  ];
}

const byName = (a, b) =>
  a.name < b.name ? -1 : a.name > b.name ? 1 : a.version < b.version ? -1 : 1;

const crates = rustComponents();
const components = [
  ...crates,
  ...(await interfaceComponents()),
  ...copiedComponents(crates),
].sort(byName);

for (const component of components) {
  const sibling = components.find(
    ({ name }) => name === SAME_LICENSE_AS[component.name],
  );
  if (component.texts.length === 0 && sibling?.license === component.license)
    component.texts = sibling.texts;
}

const incomplete = components.filter(({ texts }) => texts.length === 0);
if (incomplete.length > 0) {
  console.error("Composants sans texte de licence :");
  for (const { name, version, license } of incomplete)
    console.error(`- ${name} ${version} (${license})`);
  process.exit(1);
}

// Un même texte n'est écrit qu'une fois, avec tous les composants qu'il couvre.
const coveredBy = new Map();
for (const { name, version, texts } of components)
  for (const text of new Set(texts))
    coveredBy.set(text, [...(coveredBy.get(text) ?? []), `${name} ${version}`]);

const rule = "=".repeat(80);
const content = [
  "LICENCES DES COMPOSANTS TIERS DE WOUZZ",
  "",
  "Wouzz est distribué sous licence MIT (voir LICENSE). Il embarque les composants ci-dessous, chacun",
  "sous sa propre licence. Le code source de chacun, sans modification, est à l'adresse indiquée.",
  "Fichier écrit par scripts/licences.js : ne pas le modifier à la main.",
  "",
  rule,
  `COMPOSANTS (${components.length})`,
  rule,
  "",
  ...components.map(
    ({ name, version, license, source }) =>
      `${name} ${version} – ${license}\n    ${source}`,
  ),
  "",
  ...[...coveredBy].flatMap(([text, names]) => [
    rule,
    `S'applique à : ${names.join(", ")}`,
    rule,
    "",
    text,
    "",
  ]),
].join("\n");

writeFileSync(OUTPUT, content);
console.log(
  `LICENCES-TIERCES.txt : ${components.length} composants, ${coveredBy.size} textes.`,
);

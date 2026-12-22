import type { ExportWeight } from "@/shared/lib/export-api";

// La même unité que la limite de poids d'un profil et les téléchargements annoncés : 1 Mo vaut
// 1 000 000 octets (l'Explorateur de Windows, lui, compte par 1 024).
const KILOBYTE = 1000;
const MEGABYTE = 1000 * KILOBYTE;
const GIGABYTE = 1000 * MEGABYTE;

function withUnit(value: number, decimals: number, unit: string): string {
  const number = new Intl.NumberFormat("fr-FR", {
    maximumFractionDigits: decimals,
  }).format(value);
  // Espace insécable : le nombre ne se sépare jamais de son unité.
  return `${number}\u00a0${unit}`;
}

/** « 850 Ko », « 4,5 Mo », « 95 Mo », « 1,4 Go ». */
export function formatWeight(bytes: number): string {
  if (bytes >= GIGABYTE) return withUnit(bytes / GIGABYTE, 1, "Go");
  if (bytes >= 10 * MEGABYTE) return withUnit(bytes / MEGABYTE, 0, "Mo");
  if (bytes >= MEGABYTE) return withUnit(bytes / MEGABYTE, 1, "Mo");
  return withUnit(Math.max(1, bytes / KILOBYTE), 0, "Ko");
}

/** « 95 Mo au lieu de 310 Mo » ; vrai aussi quand l'export pèse plus lourd (« Archive »). */
export function weightComparison({
  exportedBytes,
  sourceBytes,
}: ExportWeight): string {
  return `${formatWeight(exportedBytes)} au lieu de ${formatWeight(sourceBytes)}`;
}

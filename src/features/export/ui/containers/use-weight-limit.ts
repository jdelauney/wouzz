// La limite de poids saisie : celle de « Taille maximale », préremplie avec la dernière utilisée, ou
// celle d'un profil personnel qui en porte une. Le cœur la recontrôle.

import { useState } from "react";
import {
  type ExportProfile,
  MAX_SIZE_PROFILE_ID,
  type ProfileSettings,
} from "@/shared/lib/export-api";
import type { WeightLimitField } from "../composites/weight-limit-input";

const INVALID_LIMIT = "Saisissez un nombre entier de Mo, 1 au moins.";
/** Le plus grand nombre que le cœur sait lire. */
const LARGEST_MEGABYTES = 4_294_967_295;

function parseMegabytes(text: string): number | undefined {
  if (!/^\d+$/.test(text.trim())) return undefined;
  const megabytes = Number(text);
  const isValid = megabytes >= 1 && megabytes <= LARGEST_MEGABYTES;
  return isValid ? megabytes : undefined;
}

// Deux saisies : celle de « Taille maximale » reste d'un profil à l'autre, celle d'un profil
// personnel repart de ce qu'il a enregistré.
function useTypedLimits(
  profile: ExportProfile | undefined,
  lastLimit: number | undefined,
) {
  const [maximum, setMaximum] = useState<string>();
  const [personal, setPersonal] = useState<string>();
  const isMaximum = profile?.id === MAX_SIZE_PROFILE_ID;
  const saved = profile?.settings.max_megabytes;
  const maximumText = maximum ?? String(lastLimit ?? "");

  return {
    isMaximum,
    isLimited: isMaximum || saved !== undefined,
    maximumText,
    text: isMaximum ? maximumText : (personal ?? String(saved ?? "")),
    type: isMaximum ? setMaximum : setPersonal,
    typeMaximum: setMaximum,
    forget: () => setPersonal(undefined),
  };
}

export function useWeightLimit(
  profile: ExportProfile | undefined,
  lastLimit: number | undefined,
) {
  const typed = useTypedLimits(profile, lastLimit);
  const [isChecked, setIsChecked] = useState(false);
  // Le refus du cœur pour la saisie envoyée : effacé dès qu'on retape.
  const [refusal, setRefusal] = useState<string | null>(null);
  const [focusRequest, setFocusRequest] = useState(0);
  const megabytes = parseMegabytes(typed.text);
  const isInvalid = typed.isLimited && megabytes === undefined;

  const field: WeightLimitField = {
    text: typed.text,
    error: refusal ?? (isChecked && isInvalid ? INVALID_LIMIT : null),
    focusRequest,
    onChange: (text) => {
      setRefusal(null);
      typed.type(text);
    },
    // Une saisie vide n'est signalée qu'au moment de s'en servir.
    onBlur: () => setIsChecked(typed.text !== ""),
  };

  return {
    isMaximum: typed.isMaximum,
    isLimited: typed.isLimited,
    field,
    /** Le champ de la ligne « Taille maximale », même quand un autre profil est choisi. */
    maximumField: typed.isMaximum
      ? field
      : {
          ...field,
          text: typed.maximumText,
          onChange: typed.typeMaximum,
          error: null,
          focusRequest: 0,
          onBlur: () => {},
        },
    /** Les réglages avec la limite saisie, quand ce profil en a une. */
    apply: (settings: ProfileSettings): ProfileSettings =>
      typed.isLimited ? { ...settings, max_megabytes: megabytes } : settings,
    /** Faux si la saisie est refusée : son message s'affiche et le champ reçoit le clavier. */
    check: () => {
      if (!isInvalid) return true;
      setIsChecked(true);
      setFocusRequest((count) => count + 1);
      return false;
    },
    /** Le message s'affiche sous le champ, qui reprend le clavier ; la saisie reste. */
    refuse: (message: string) => {
      setRefusal(message);
      setFocusRequest((count) => count + 1);
    },
    forgetRefusal: () => setRefusal(null),
    reset: () => {
      typed.forget();
      setRefusal(null);
      setIsChecked(false);
      setFocusRequest(0);
    },
  };
}

export type WeightLimitState = ReturnType<typeof useWeightLimit>;

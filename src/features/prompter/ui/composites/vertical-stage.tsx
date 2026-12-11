import type {
  LayerStyle,
  PrompterAppearance,
  PrompterPlayback,
} from "@/shared/lib/prompter-preferences-api";

// Le mode « ligne » : le texte garde sa couleur et trois calques de couleur (lu, bandeau, à venir)
// distinguent ce qui est lu de ce qui reste.
//
// Écart voulu avec le projet « prompter » : là-bas, les calques étaient dans le contenu qui défile, et
// leurs pourcentages portaient sur la hauteur du script entier (le calque « lu » couvrait les 40 % du
// début du script, et partait avec lui). Ici, ils sont posés dans la zone de lecture, à côté du
// contenu : leurs pourcentages portent sur la hauteur de la zone, autour du repère, comme le décrivent
// les réglages.

export type VerticalLayersProps = {
  playback: PrompterPlayback;
  appearance: PrompterAppearance;
};

function layerStyle(layer: LayerStyle): React.CSSProperties {
  return {
    backgroundColor: layer.color,
    opacity: layer.opacity,
    mixBlendMode: layer.blendMode as React.CSSProperties["mixBlendMode"],
    pointerEvents: "none",
  };
}

/**
 * En mode calques, le texte reste dans sa couleur : c'est la superposition qui
 * distingue le lu du à-venir. On neutralise donc les trois états de token.
 */
export function neutralPlayback(
  playback: PrompterPlayback,
  appearance: PrompterAppearance,
): PrompterPlayback {
  return {
    ...playback,
    tokenColors: {
      spoken: appearance.textColor,
      current: appearance.textColor,
      ahead: appearance.textColor,
    },
    highlight: { ...playback.highlight, enabled: false },
  };
}

export function VerticalLayers({ playback, appearance }: VerticalLayersProps) {
  const { read, band, ahead } = playback.verticalLayers;

  // Le bandeau se termine SUR la ligne de lecture et remonte de sa hauteur : il
  // couvre la ligne en cours, qui est posée juste au-dessus du repère. Centré
  // sur le repère, il mordait sur les lignes à venir et le lu débordait dans le
  // texte pas encore lu.
  const basBandeau = Math.max(0, Math.min(100, appearance.cueLine.position));
  // Bornage : le schéma valide la position et la hauteur indépendamment, donc
  // leur différence peut sortir de [0, 100] — une hauteur négative est une
  // déclaration invalide que le navigateur jette en silence. Les trois calques
  // continuent de pincer exactement 100 %.
  const hautBandeau = Math.max(0, basBandeau - Math.max(0, band.height));

  return (
    <>
      <div
        data-layer="read"
        aria-hidden
        className="absolute inset-x-0 top-0"
        style={{ ...layerStyle(read), height: `${hautBandeau}%` }}
      />
      <div
        data-layer="band"
        aria-hidden
        className="absolute inset-x-0"
        style={{
          ...layerStyle(band),
          top: `${hautBandeau}%`,
          height: `${basBandeau - hautBandeau}%`,
        }}
      />
      <div
        data-layer="ahead"
        aria-hidden
        className="absolute inset-x-0 bottom-0"
        style={{ ...layerStyle(ahead), height: `${100 - basBandeau}%` }}
      />
    </>
  );
}

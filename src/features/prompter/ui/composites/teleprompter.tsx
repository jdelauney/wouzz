import { useMemo } from "react";
import {
  backgroundPaint,
  cssFontFamily,
  cueOffset,
  effectiveHeight,
  fadeTranslate,
  lineHeightPx,
  maskImage,
  readingAnchor,
  textLayerMask,
  translateFor,
  viewportHeight,
} from "@/features/prompter/domain/geometry";
import type { Document } from "@/features/prompter/domain/markdown-types";
import type { Cursor } from "@/features/prompter/domain/playback-cursor";
import { TokenStage } from "@/features/prompter/ui/composites/token-stage";
import {
  neutralPlayback,
  VerticalLayers,
} from "@/features/prompter/ui/composites/vertical-stage";
import { useTokenOffsets } from "@/features/prompter/ui/containers/use-token-offsets";
import type {
  PrompterAppearance,
  PrompterPlayback,
} from "@/shared/lib/prompter-preferences-api";

export type TeleprompterProps = {
  doc: Document;
  appearance: PrompterAppearance;
  playback: PrompterPlayback;
  cursor: Cursor;
  /**
   * Hauteur disponible dans la fenêtre, en px (0 : pas encore mesurée). La zone de lecture ne dépasse
   * jamais cette hauteur : toute la géométrie (repère, ancre, masque, amorce, fin) s'y rapporte.
   */
  availableHeight?: number;
};

/** Mode ligne : aucun mot n'est « courant », seuls les calques marquent la position. */
const NO_CURSOR: Cursor = { tokenIndex: -1, fraction: 0 };

export function Teleprompter({
  doc,
  appearance,
  playback,
  cursor,
  availableHeight = 0,
}: TeleprompterProps) {
  const height = effectiveHeight(viewportHeight(appearance), availableHeight);

  const offsets = useTokenOffsets([
    doc,
    appearance.fontSize,
    appearance.fontFamily,
    appearance.lineHeight,
    appearance.paddingX,
    appearance.maxLines,
    appearance.align,
    playback.granularity,
    height,
  ]);

  // Le mode karaoké est le mode surligné par définition : il force le surligneur.
  const effectivePlayback = useMemo<PrompterPlayback>(
    () =>
      playback.granularity === "karaoke"
        ? { ...playback, highlight: { ...playback.highlight, enabled: true } }
        : playback,
    [playback],
  );

  const currentBlock = useMemo(
    () =>
      doc.blocks.find(
        (b) =>
          cursor.tokenIndex >= b.tokenRange[0] &&
          cursor.tokenIndex < b.tokenRange[1],
      ) ?? doc.blocks[0],
    [doc, cursor.tokenIndex],
  );
  const currentBlockId = currentBlock?.id ?? null;

  const isFade = playback.motion === "fade";
  const isLines = playback.granularity === "line";
  const anchor = readingAnchor(appearance, height);
  // En fondu, le contenu saute au lieu de glisser (pas de transition sur le transform). Sans bloc
  // courant (texte vide), rien à poser.
  const translate = isFade
    ? currentBlock
      ? fadeTranslate({
          blockOffset: offsets.offsetOf(currentBlock.tokenRange[0]),
          wordOffset: offsets.offsetOf(cursor.tokenIndex),
          anchor,
          height,
          lineHeight: lineHeightPx(appearance),
          maskBottom: appearance.mask.bottom,
          isLines,
        })
      : 0
    : translateFor({
        currentOffset: offsets.offsetOf(cursor.tokenIndex),
        nextOffset: offsets.offsetOf(
          Math.min(cursor.tokenIndex + 1, doc.tokens.length - 1),
        ),
        fraction: cursor.fraction,
        anchor,
      });
  // `undefined` en défilement : le rendu ne touche alors pas à l'opacité.
  const fadeBlockId = isFade ? currentBlockId : undefined;

  // En mode ligne, le texte garde sa couleur : les calques distinguent le lu du à venir.
  const stagePlayback = useMemo(
    () =>
      isLines
        ? neutralPlayback(effectivePlayback, appearance)
        : effectivePlayback,
    [isLines, effectivePlayback, appearance],
  );

  const textMask = isLines
    ? textLayerMask(
        {
          readOpacity: playback.verticalLayers.read.opacity,
          aheadOpacity: playback.verticalLayers.ahead.opacity,
        },
        appearance.cueLine.position,
        playback.verticalLayers.band.height,
        appearance.backgroundOpacity,
      )
    : "none";
  const textStyle: React.CSSProperties = {
    opacity: appearance.textOpacity < 1 ? appearance.textOpacity : undefined,
    ...(textMask === "none"
      ? {}
      : {
          maskImage: textMask,
          WebkitMaskImage: textMask,
          maskRepeat: "no-repeat",
          WebkitMaskRepeat: "no-repeat",
          maskSize: "100% 100%",
          WebkitMaskSize: "100% 100%",
        }),
  };

  return (
    <div
      data-role="viewport"
      className="relative overflow-hidden"
      style={{
        height: `${height}px`,
        backgroundColor: backgroundPaint(
          appearance.background,
          appearance.backgroundOpacity,
        ),
        fontFamily: cssFontFamily(appearance.fontFamily),
        fontSize: `${appearance.fontSize}px`,
        lineHeight: appearance.lineHeight,
      }}
    >
      {/*
        Le masque vit ICI, sur un élément de la hauteur de la fenêtre, et non
        sur le contenu qui défile : les pourcentages d'estompage portent sur ce
        qu'on voit. Posé sur le contenu, « 25 % en haut » estompait le premier
        quart du script entier — donc toute la surface visible — et « 25 % en
        bas » se retrouvait à la fin du document, hors de vue.

        `no-repeat` et `100% 100%` sont porteurs : par défaut un masque se
        répète, et le contenu qui déborde de cette boîte se retrouverait
        réestompé par une copie du dégradé au lieu d'être simplement masqué.
      */}
      <div
        data-role="mask"
        className="h-full"
        style={{
          maskImage: maskImage(appearance.mask),
          WebkitMaskImage: maskImage(appearance.mask),
          maskRepeat: "no-repeat",
          WebkitMaskRepeat: "no-repeat",
          maskSize: "100% 100%",
          WebkitMaskSize: "100% 100%",
        }}
      >
        {/* Les calques vivent à côté du contenu qui défile, pas dedans : ils restent fixes autour du repère. */}
        <div
          data-role="layers-root"
          className="relative h-full w-full"
          // Sans isolation, sur une fenêtre transparente, les modes de fusion iraient
          // chercher le bureau derrière la fenêtre au lieu du texte.
          style={isLines ? { isolation: "isolate" } : undefined}
        >
          {/* Le texte vit dans un conteneur fixe de pleine hauteur : l'opacité du texte (surligneur compris)
              et, en mode ligne sur fond transparent, le masque qui garde la différence lu / à venir.
              Ni les calques ni la ligne de repère n'y sont. */}
          <div data-role="text" className="h-full" style={textStyle}>
            <div
              data-role="scroller"
              className={isFade ? "" : "will-change-transform"}
              style={{
                // Marges horizontales : sur le contenu et non sur la zone, pour que les calques couvrent
                // toute la largeur.
                paddingLeft: `${appearance.paddingX}px`,
                paddingRight: `${appearance.paddingX}px`,
                // En fondu, le contenu ne glisse pas : il saute et c'est l'opacité
                // qui fait la transition. En défilement, un seul translate3d
                // composité GPU.
                transform: [
                  `translate3d(0, ${translate}px, 0)`,
                  appearance.mirror ? "scaleX(-1)" : "",
                ]
                  .filter(Boolean)
                  .join(" "),
              }}
            >
              <TokenStage
                doc={doc}
                playback={stagePlayback}
                appearance={appearance}
                cursor={isLines ? NO_CURSOR : cursor}
                offsets={offsets}
                height={height}
                fadeBlockId={fadeBlockId}
              />
            </div>
          </div>
          {isLines && (
            <VerticalLayers
              playback={effectivePlayback}
              appearance={appearance}
            />
          )}
        </div>
      </div>

      {appearance.cueLine.visible && (
        <div
          data-role="cue-line"
          aria-hidden
          className="pointer-events-none absolute inset-x-0 h-px opacity-30"
          // En px et non en pourcentage : c'est la même valeur qui sert d'ancre
          // au contenu, donc le trait tombe exactement sous la ligne en cours.
          style={{
            top: `${cueOffset(appearance, height)}px`,
            backgroundColor: appearance.textColor,
          }}
        />
      )}
    </div>
  );
}

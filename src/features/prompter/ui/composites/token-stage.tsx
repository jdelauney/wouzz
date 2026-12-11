import { Fragment, memo } from "react";
import { leadSpace, tailSpace } from "@/features/prompter/domain/geometry";
import type {
  Block,
  Document,
  Token,
} from "@/features/prompter/domain/markdown-types";
import type { Cursor } from "@/features/prompter/domain/playback-cursor";
import { HighlightBar } from "@/features/prompter/ui/composites/highlight-bar";
import type { TokenOffsets } from "@/features/prompter/ui/containers/use-token-offsets";
import type {
  PrompterAppearance,
  PrompterPlayback,
} from "@/shared/lib/prompter-preferences-api";

export type TokenStageProps = {
  doc: Document;
  playback: PrompterPlayback;
  appearance: PrompterAppearance;
  cursor: Cursor;
  offsets: TokenOffsets;
  /** Hauteur effective de la zone de lecture, en px (voir `effectiveHeight`). */
  height: number;
  /**
   * En mouvement fondu, identifiant du seul bloc à rendre opaque.
   * `undefined` en mouvement défilement : tous les blocs sont visibles.
   */
  fadeBlockId?: string | null;
};

type TokenState = "spoken" | "current" | "ahead" | "comment";

function stateOf(token: Token, index: number, cursorIndex: number): TokenState {
  if (!token.spoken) return "comment";
  if (index < cursorIndex) return "spoken";
  if (index === cursorIndex) return "current";
  return "ahead";
}

/** Styles de bloc : la hiérarchie visuelle sert de repère, pas de décoration. */
function blockClass(block: Block): string {
  switch (block.kind) {
    case "heading":
      return "font-bold tracking-tight opacity-90";
    case "quote":
      return "italic border-l-4 pl-[0.5em] opacity-90";
    case "listItem":
      return "pl-[1em] before:content-['•'] before:mr-[0.5em] before:opacity-60";
    case "comment":
      return "text-[0.7em] opacity-50";
    default:
      return "";
  }
}

type TokenBlockProps = {
  block: Block;
  tokens: Token[];
  playback: PrompterPlayback;
  /**
   * Le curseur vu depuis ce bloc : `to` (borne haute du bloc) s'il est entièrement lu, `from - 1`
   * s'il est entièrement à venir, l'index réel s'il est dedans. Les deux premières valeurs ne
   * changent pas quand la lecture avance ailleurs : le bloc n'est alors pas rendu à nouveau.
   */
  cursorIndex: number;
  /** Part du mot courant déjà parcourue ; 0 hors du bloc courant. */
  fraction: number;
  /** `undefined` : mouvement défilement, l'opacité n'est pas touchée. */
  fadeOpacity: 0 | 1 | undefined;
  register: TokenOffsets["register"];
};

/**
 * Un bloc ne se rend à nouveau que si son propre état change : avec 3 000 mots, rendre tous les mots
 * à chaque image (60 par seconde) saturerait le fil principal ; seul le bloc courant bouge.
 */
const TokenBlock = memo(function TokenBlock({
  block,
  tokens,
  playback,
  cursorIndex,
  fraction,
  fadeOpacity,
  register,
}: TokenBlockProps) {
  const { tokenColors, highlight } = playback;
  const [from, to] = block.tokenRange;
  const blockIsCurrent = cursorIndex >= from && cursorIndex < to;

  const colorFor = (state: TokenState): string => {
    switch (state) {
      case "spoken":
        return tokenColors.spoken;
      case "current":
        return tokenColors.current;
      case "comment":
        return tokenColors.spoken;
      default:
        return tokenColors.ahead;
    }
  };

  return (
    <p
      data-block={block.id}
      data-kind={block.kind}
      className={`${blockClass(block)} my-[0.35em] transition-opacity duration-300`}
      style={{
        fontSize:
          block.kind === "heading"
            ? `${1.15 - (block.level ?? 1) * 0.05}em`
            : undefined,
        // En fondu, tous les blocs restent en place et seul le bloc courant
        // est opaque : c'est l'opacité qui fait la transition, pas le mouvement.
        opacity: fadeOpacity,
      }}
    >
      {tokens.slice(from, to).map((token, offset) => {
        const index = from + offset;
        const state = stateOf(token, index, cursorIndex);

        /*
          Le remplissage se pose TOKEN PAR TOKEN, y compris à la portée
          bloc. Envelopper le bloc entier dans un seul remplissage
          obligeait ses deux calques de texte à `whitespace-pre` pour
          rester alignés au pixel — ce qui interdit le retour à la ligne :
          un bloc de plus d'une ligne s'affichait sur une seule, débordant
          de la fenêtre. Par token, chaque mot garde sa boîte et le
          paragraphe se replie normalement.
        */
        const remplissage = !highlight.enabled
          ? null
          : highlight.scope === "word"
            ? state === "current"
              ? fraction
              : null
            : blockIsCurrent && index <= cursorIndex
              ? index < cursorIndex
                ? 1
                : fraction
              : null;

        return (
          <Fragment key={index}>
            <span
              data-token={index}
              data-state={state}
              ref={register(index)}
              className="inline-block"
              style={{
                color: colorFor(state),
                fontWeight: token.marks.bold ? 700 : 400,
                fontStyle: token.marks.italic ? "italic" : undefined,
                textDecoration: token.marks.underline ? "underline" : undefined,
              }}
            >
              {remplissage === null ? (
                token.text
              ) : (
                <HighlightBar
                  fill={highlight.fill}
                  textOnFill={highlight.textOnFill}
                  fraction={remplissage}
                  textColor={colorFor(state)}
                >
                  {token.text}
                </HighlightBar>
              )}
            </span>{" "}
          </Fragment>
        );
      })}
    </p>
  );
});

/** Le curseur ramené à ce que le bloc a besoin de savoir (voir `TokenBlockProps.cursorIndex`). */
function cursorSeenBy(block: Block, cursor: Cursor): number {
  const [from, to] = block.tokenRange;
  return Math.min(Math.max(cursor.tokenIndex, from - 1), to);
}

export function TokenStage({
  doc,
  playback,
  appearance,
  cursor,
  offsets,
  height,
  fadeBlockId,
}: TokenStageProps) {
  const enFondu = fadeBlockId !== undefined;

  return (
    <div
      ref={offsets.contentRef}
      style={{
        color: appearance.textColor,
        textAlign: appearance.align,
      }}
    >
      {/*
        Amorce : sans ce blanc, le document commence collé en haut de la fenêtre
        et le premier mot ne peut pas se poser sur la ligne de lecture.
      */}
      <div
        data-role="lead"
        aria-hidden
        style={{ height: `${leadSpace(appearance, height)}px` }}
      />

      {doc.blocks.map((block) => {
        const [from, to] = block.tokenRange;
        const blockIsCurrent =
          cursor.tokenIndex >= from && cursor.tokenIndex < to;
        return (
          <TokenBlock
            key={block.id}
            block={block}
            tokens={doc.tokens}
            playback={playback}
            cursorIndex={cursorSeenBy(block, cursor)}
            fraction={blockIsCurrent ? cursor.fraction : 0}
            fadeOpacity={
              enFondu ? (block.id === fadeBlockId ? 1 : 0) : undefined
            }
            register={offsets.register}
          />
        );
      })}

      {/* Fin : de quoi amener la dernière ligne sur la ligne de lecture. */}
      <div
        data-role="tail"
        aria-hidden
        style={{ height: `${tailSpace(appearance, height)}px` }}
      />
    </div>
  );
}

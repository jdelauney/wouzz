import { type Token as MarkedToken, marked } from "marked";
import type {
  Block,
  Document,
  Marks,
  Section,
  Token,
} from "@/features/prompter/domain/markdown-types";
import { applyWeights } from "@/features/prompter/domain/markdown-weights";

const ORPHAN_PUNCT = /^[?!;:…]+$/;

function words(text: string): string[] {
  const raw = text.split(/\s+/).filter((w) => w.length > 0);
  const out: string[] = [];

  for (const word of raw) {
    if (ORPHAN_PUNCT.test(word) && out.length > 0) {
      out[out.length - 1] += word;
    } else {
      out.push(word);
    }
  }

  return out;
}

type Emit = (text: string, marks: Marks) => void;

/**
 * Parcourt les tokens inline de marked en accumulant les marks.
 * Les balises <u> arrivent comme des tokens `html` frères, pas comme un
 * conteneur : on maintient donc un compteur d'ouverture.
 */
function walkInline(nodes: MarkedToken[], inherited: Marks, emit: Emit): void {
  let underline = 0;

  for (const node of nodes) {
    const marks: Marks = { ...inherited };
    if (underline > 0) marks.underline = true;

    switch (node.type) {
      case "strong":
        walkInline(node.tokens ?? [], { ...marks, bold: true }, emit);
        break;
      case "em":
        walkInline(node.tokens ?? [], { ...marks, italic: true }, emit);
        break;
      case "link":
        walkInline(node.tokens ?? [], marks, emit);
        break;
      case "html": {
        const raw = node.raw.trim().toLowerCase();
        if (raw === "<u>") underline += 1;
        else if (raw === "</u>") underline = Math.max(0, underline - 1);
        break;
      }
      case "image":
        break;
      // Pas de cas "codespan" : une inline de code fait partie de la phrase
      // prononcée, elle est aplatie comme un lien par la branche par défaut.
      default:
        if (
          "tokens" in node &&
          Array.isArray(node.tokens) &&
          node.tokens.length > 0
        ) {
          walkInline(node.tokens as MarkedToken[], marks, emit);
        } else if ("text" in node && typeof node.text === "string") {
          emit(node.text, marks);
        }
    }
  }
}

type PendingSection = {
  id: string;
  title: string;
  start: number;
};

export function parse(markdown: string): Document {
  const blocks: Block[] = [];
  const tokens: Token[] = [];
  const sections: Section[] = [];

  let pending: PendingSection = { id: "s0", title: "Début", start: 0 };

  function closeSection(end: number): void {
    const weight = tokens
      .slice(pending.start, end)
      .reduce((sum, t) => sum + t.weight, 0);
    sections.push({
      id: pending.id,
      title: pending.title,
      tokenRange: [pending.start, end],
      weight,
    });
  }

  function pushBlock(
    kind: Block["kind"],
    inline: MarkedToken[],
    level?: 1 | 2 | 3,
    spoken = true,
  ): void {
    const blockId = `b${blocks.length}`;
    const start = tokens.length;

    walkInline(inline, {}, (text, marks) => {
      for (const word of words(text)) {
        tokens.push({
          text: word,
          blockId,
          marks,
          weight: spoken ? 1 : 0,
          spoken,
        });
      }
    });

    blocks.push({
      id: blockId,
      kind,
      level,
      sectionId: pending.id,
      tokenRange: [start, tokens.length],
    });
  }

  function visit(nodes: MarkedToken[]): void {
    for (const node of nodes) {
      switch (node.type) {
        case "heading": {
          if (tokens.length > pending.start || sections.length > 0) {
            closeSection(tokens.length);
          }
          pending = {
            id: `s${sections.length}`,
            title: node.text,
            start: tokens.length,
          };
          const level = Math.min(node.depth, 3) as 1 | 2 | 3;
          pushBlock("heading", node.tokens ?? [], level);
          break;
        }
        case "paragraph":
          pushBlock("paragraph", node.tokens ?? []);
          break;
        case "blockquote":
          for (const inner of (node.tokens ?? []) as MarkedToken[]) {
            pushBlock(
              "quote",
              (inner as { tokens?: MarkedToken[] }).tokens ?? [],
            );
          }
          break;
        case "list":
          for (const item of node.items ?? []) {
            pushBlock("listItem", (item.tokens ?? []) as MarkedToken[]);
          }
          break;
        case "space":
          break;
        case "html": {
          const match = node.raw.match(/^<!--([\s\S]*?)-->\s*$/);
          if (!match) break;
          const text = match[1].trim();
          if (text.length === 0) break;
          pushBlock(
            "comment",
            [{ type: "text", raw: text, text } as MarkedToken],
            undefined,
            false,
          );
          break;
        }
        case "code":
        case "table":
          break;
        default:
          break;
      }
    }
  }

  visit(marked.lexer(markdown) as MarkedToken[]);
  closeSection(tokens.length);

  return applyWeights({ blocks, tokens, sections, totalWeight: 0 });
}

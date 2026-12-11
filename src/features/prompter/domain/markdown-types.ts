export type Marks = {
  bold?: true;
  italic?: true;
  underline?: true;
};

export type BlockKind =
  | "heading"
  | "paragraph"
  | "quote"
  | "listItem"
  | "comment";

export type Block = {
  id: string;
  kind: BlockKind;
  /** Uniquement pour kind === "heading". */
  level?: 1 | 2 | 3;
  /** Section de rattachement. */
  sectionId: string;
  /** [début inclus, fin exclue) dans Document.tokens. */
  tokenRange: [number, number];
};

export type Token = {
  text: string;
  blockId: string;
  marks: Marks;
  /** Coût en « mots ». Vaut 0 pour un token non prononcé. */
  weight: number;
  /** Faux pour les commentaires : affichés, jamais lus, hors chrono. */
  spoken: boolean;
};

export type Section = {
  id: string;
  title: string;
  tokenRange: [number, number];
  /** Somme des poids des tokens de la section. */
  weight: number;
};

export type Document = {
  blocks: Block[];
  tokens: Token[];
  sections: Section[];
  totalWeight: number;
};

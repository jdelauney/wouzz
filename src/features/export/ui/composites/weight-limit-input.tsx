// Le champ d'une limite de poids, en Mo, et son message de refus. Présentation seule.

import { useEffect, useRef } from "react";

export interface WeightLimitField {
  text: string;
  error: string | null;
  /** Change quand le champ doit reprendre le clavier ; 0 : jamais demandé. */
  focusRequest: number;
  onChange: (text: string) => void;
  onBlur: () => void;
}

const ERROR_ID = "weight-limit-error";

interface WeightLimitInputProps {
  field: WeightLimitField;
  /** Le nom lu du champ. */
  label: string;
  onClick?: () => void;
}

export function WeightLimitInput(props: WeightLimitInputProps) {
  const { field } = props;
  const inputRef = useRef<HTMLInputElement>(null);
  useEffect(() => {
    if (field.focusRequest > 0) inputRef.current?.focus();
  }, [field.focusRequest]);
  return (
    <span className="flex shrink-0 items-center gap-2 text-sm">
      <input
        ref={inputRef}
        type="text"
        inputMode="numeric"
        value={field.text}
        autoComplete="off"
        aria-label={props.label}
        aria-invalid={field.error !== null}
        aria-describedby={field.error === null ? undefined : ERROR_ID}
        onChange={(event) => field.onChange(event.target.value)}
        onBlur={field.onBlur}
        onClick={props.onClick}
        className="h-(--cible) w-20 rounded-(--rayon-controle) border border-(--contour) bg-(--surface) px-3 text-right font-mono text-sm text-(--texte) tabular-nums focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-(--focus) aria-invalid:border-(--erreur)"
      />
      <span aria-hidden="true">Mo</span>
    </span>
  );
}

export function WeightLimitError({ field }: { field: WeightLimitField }) {
  const messageRef = useRef<HTMLParagraphElement>(null);
  // Dans une liste ou des réglages qui défilent, le message apparu doit se voir.
  // biome-ignore lint/correctness/useExhaustiveDependencies: un nouvel envoi refusé le ramène en vue
  useEffect(() => {
    if (field.error === null) return;
    messageRef.current?.scrollIntoView?.({ block: "nearest" });
  }, [field.error, field.focusRequest]);
  if (field.error === null) return null;
  return (
    <p
      ref={messageRef}
      id={ERROR_ID}
      role="alert"
      className="px-3 pt-1 text-sm font-medium text-(--erreur)"
    >
      {field.error}
    </p>
  );
}

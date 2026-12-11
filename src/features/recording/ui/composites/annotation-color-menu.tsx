import {
  type FocusEvent,
  type Ref,
  type RefObject,
  useCallback,
  useEffect,
  useRef,
  useState,
} from "react";
import type { AnnotationColor } from "@/shared/lib/recording-api";
import { ColorSwatchGrid } from "./color-swatch-grid";

interface AnnotationColorMenuProps {
  current: AnnotationColor;
  palette: AnnotationColor[];
  /** Le choix part au cœur ; la promesse échoue s'il le refuse (la liste reste alors ouverte). */
  onChoose: (colorId: string) => Promise<void>;
}

/** Un clic ailleurs ou la perte du focus de la fenêtre ferment la liste sans rien changer. */
function useDismissWhenOpen(
  isOpen: boolean,
  rootRef: RefObject<HTMLElement | null>,
  dismiss: () => void,
) {
  useEffect(() => {
    if (!isOpen) return;
    const closeOnOutsidePress = (event: PointerEvent) => {
      if (!rootRef.current?.contains(event.target as Node)) dismiss();
    };
    document.addEventListener("pointerdown", closeOnOutsidePress);
    window.addEventListener("blur", dismiss);
    return () => {
      document.removeEventListener("pointerdown", closeOnOutsidePress);
      window.removeEventListener("blur", dismiss);
    };
  }, [isOpen, rootRef, dismiss]);
}

// La pastille de couleur des annotations (bouton) et sa liste, ouverte sous la pilule.
export function AnnotationColorMenu({
  current,
  palette,
  onChoose,
}: AnnotationColorMenuProps) {
  const [isOpen, setIsOpen] = useState(false);
  const rootRef = useRef<HTMLSpanElement>(null);
  const triggerRef = useRef<HTMLButtonElement>(null);
  const dismiss = useCallback(() => setIsOpen(false), []);
  const close = useCallback(() => {
    setIsOpen(false);
    triggerRef.current?.focus();
  }, []);
  useDismissWhenOpen(isOpen, rootRef, dismiss);

  // Tab fait sortir le focus vers un élément extérieur : la liste se ferme. Un focus perdu sans
  // destination (clic dans la marge de la grille) la laisse ouverte ; Échap la ferme alors.
  const closeWhenFocusLeaves = (event: FocusEvent<HTMLSpanElement>) => {
    const next = event.relatedTarget;
    if (next instanceof Node && !event.currentTarget.contains(next)) dismiss();
  };

  const choose = (colorId: string) => {
    onChoose(colorId)
      .then(close)
      .catch((error) => {
        console.error("barre d'enregistrement : couleur non changée", error);
      });
  };

  return (
    // biome-ignore lint/a11y/noStaticElementInteractions: simple conteneur qui observe la sortie du focus
    <span ref={rootRef} className="contents" onBlur={closeWhenFocusLeaves}>
      <ColorTrigger
        ref={triggerRef}
        current={current}
        isOpen={isOpen}
        onToggle={() => setIsOpen((wasOpen) => !wasOpen)}
      />
      {isOpen && (
        <ColorSwatchGrid
          palette={palette}
          currentId={current.id}
          onChoose={choose}
          onClose={close}
        />
      )}
    </span>
  );
}

interface ColorTriggerProps {
  ref: Ref<HTMLButtonElement>;
  current: AnnotationColor;
  isOpen: boolean;
  onToggle: () => void;
}

// Le bouton rond qui montre la couleur courante et ouvre la liste.
function ColorTrigger({ ref, current, isOpen, onToggle }: ColorTriggerProps) {
  const label = `Couleur des annotations : ${current.label}`;
  return (
    <button
      ref={ref}
      type="button"
      title={label}
      aria-label={label}
      aria-haspopup="dialog"
      aria-expanded={isOpen}
      onClick={onToggle}
      className="mx-1 grid size-6 flex-none cursor-pointer place-items-center rounded-full p-0 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-(--focus)"
    >
      {/* Liseré clair pour rester lisible, même en blanc, sur le fond de la barre. */}
      <span
        aria-hidden="true"
        className="size-4 rounded-full border border-(--texte-secondaire)"
        style={{ backgroundColor: current.hex }}
      />
    </button>
  );
}

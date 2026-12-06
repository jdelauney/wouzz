import { useRef } from "react";
import { MicChecking } from "../composites/mic-checking";
import { MicNotice } from "../composites/mic-notice";
import { MicReady } from "../composites/mic-ready";
import type { MicCheckState } from "../mic-check-state";

interface MicCheckProps {
  state: MicCheckState;
  onRecheck: () => void;
  onOpenSettings: () => void;
}

function MicState({ state, onRecheck, onOpenSettings }: MicCheckProps) {
  switch (state.status) {
    case "checking":
      return <MicChecking />;
    case "ready":
      return <MicReady name={state.name} level={state.level} />;
    default:
      return (
        <MicNotice
          kind={state.status}
          onRecheck={onRecheck}
          onOpenSettings={onOpenSettings}
        />
      );
  }
}

// Le bloc micro de l'étape 2, dans l'un de ses quatre états. Il arrive en 250 ms (fondu et
// glissement de 4 px) à chaque changement d'état (`key`). Le bouton « Vérifier de nouveau »
// disparaît pendant la vérification : le focus reste sur ce bloc, qu'il ne se perde pas.
export function MicCheck(props: MicCheckProps) {
  const block = useRef<HTMLDivElement>(null);
  const recheck = () => {
    props.onRecheck();
    block.current?.focus();
  };
  return (
    <div ref={block} tabIndex={-1} className="outline-none">
      <div
        key={props.state.status}
        className="grid gap-3 [animation:mic-enter_250ms_var(--courbe-entree)_both]"
      >
        <MicState {...props} onRecheck={recheck} />
      </div>
    </div>
  );
}

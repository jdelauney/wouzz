import { useEffect, useRef, useState } from "react";

export type CountdownProps = {
  seconds: number;
  onDone(): void;
};

export function Countdown({ seconds, onDone }: CountdownProps) {
  /** Secondes restantes à afficher. */
  const [reste, setReste] = useState(seconds);

  // `onDone` passe par une ref : l'effet ne dépend que de `seconds`, donc sans
  // cela il figerait la fonction reçue au premier rendu. Les appelants passent
  // des fonctions fléchées inline, qui capturent leur environnement.
  const done = useRef(onDone);
  done.current = onDone;

  useEffect(() => {
    if (seconds <= 0) {
      const id = setTimeout(() => done.current(), 0);
      return () => clearTimeout(id);
    }

    setReste(seconds);
    const id = setInterval(() => {
      setReste((n) => {
        if (n <= 1) {
          clearInterval(id);
          done.current();
          return 0;
        }
        return n - 1;
      });
    }, 1000);

    return () => clearInterval(id);
  }, [seconds]);

  if (seconds <= 0) return null;

  return (
    <div
      data-role="countdown"
      className="pointer-events-none absolute inset-0 grid place-items-center
                 bg-black/60 text-[3em] font-bold tabular-nums text-white"
    >
      {reste}
    </div>
  );
}

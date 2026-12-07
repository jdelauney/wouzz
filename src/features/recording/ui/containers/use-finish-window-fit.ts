import { type RefObject, useEffect, useRef } from "react";
import { fitFinishWindow } from "@/shared/lib/finish-api";
import { notifyWindowReady } from "@/shared/lib/recording-api";

// La fenêtre de fin épouse sa carte : elle ne laisse aucune marge transparente qui bloquerait les clics
// sur ce qu'elle recouvre. On mesure la carte à chaque changement de taille (message d'erreur, état
// « introuvable »…) et le cœur ajuste la fenêtre. La première mesure précède « fenêtre prête » : le
// cœur ne la montre qu'à la bonne taille.
export function useFinishWindowFit(
  isContentShown: boolean,
): RefObject<HTMLElement | null> {
  const cardRef = useRef<HTMLElement>(null);

  useEffect(() => {
    const card = cardRef.current;
    if (!isContentShown || card === null) return;
    let isFirstFit = true;
    const observer = new ResizeObserver(() => {
      const shouldNotify = isFirstFit;
      isFirstFit = false;
      fitFinishWindow(Math.ceil(card.getBoundingClientRect().height))
        .catch((error) => {
          console.error("fenêtre de fin : taille de la fenêtre", error);
        })
        // Même si l'ajustement échoue, la fenêtre se montre : sinon le cœur la détruit après 3 s.
        .then(() => (shouldNotify ? notifyWindowReady() : undefined))
        .catch((error) => {
          console.error("fenêtre de fin : fenêtre prête", error);
        });
    });
    observer.observe(card);
    return () => observer.disconnect();
  }, [isContentShown]);

  return cardRef;
}

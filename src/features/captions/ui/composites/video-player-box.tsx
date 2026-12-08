import type { RefObject } from "react";

interface VideoPlayerBoxProps {
  /** L'adresse de la vidéo, calculée à partir du chemin donné par le cœur. */
  src: string;
  videoRef: RefObject<HTMLVideoElement | null>;
  /** La vidéo n'a pas pu être ouverte : le message remplace le lecteur. */
  hasFailed: boolean;
  onError: () => void;
}

const UNREADABLE =
  "La vidéo ne peut pas être lue pour le moment : elle est peut-être encore utilisée par un autre programme. Vous pouvez quand même corriger le texte des phrases.";

// Le lecteur de la vidéo : son normal, commandes du navigateur. Les sous-titres ne sont pas affichés
// dedans : le texte se corrige dans la liste dessous.
export function VideoPlayerBox({
  src,
  videoRef,
  hasFailed,
  onError,
}: VideoPlayerBoxProps) {
  if (hasFailed) {
    return (
      <p
        role="alert"
        className="shrink-0 border-b border-(--filet) px-5 py-3 text-sm text-(--erreur)"
      >
        {UNREADABLE}
      </p>
    );
  }
  return (
    <div className="shrink-0 border-b border-(--filet) bg-(--fond)">
      <video
        ref={videoRef}
        src={src}
        controls
        preload="metadata"
        aria-label="Vidéo à relire"
        onError={onError}
        className="mx-auto block max-h-56 w-full"
      >
        <track kind="captions" />
      </video>
    </div>
  );
}

interface VideoNameProps {
  /** Le nom sans extension. */
  name: string;
}

// Le nom de la vidéo, en lecture seule : « .mp4 » reste affiché à droite, hors du nom, comme dans
// la maquette. Le renommage (T21) remplace ce texte par le champ de la maquette.
export function VideoName({ name }: VideoNameProps) {
  return (
    <div>
      <p className="mb-2 font-semibold">Nom de la vidéo</p>
      <p className="flex min-h-12 items-center gap-2 py-1">
        <span className="min-w-0 text-[1.125rem] leading-tight font-medium [overflow-wrap:anywhere]">
          {name}
        </span>
        <span className="font-mono text-[1.125rem] leading-none text-(--texte-secondaire)">
          .mp4
        </span>
      </p>
    </div>
  );
}

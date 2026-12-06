import { ActionButton } from "../elements/action-button";
import { Glyph } from "../elements/glyph";

type NoticeKind = "no-microphone" | "access-denied" | "check-failed";

interface MicNoticeProps {
  kind: NoticeKind;
  onRecheck: () => void;
  onOpenSettings: () => void;
}

const BOX =
  "grid grid-cols-[auto_1fr] gap-x-3 gap-y-1 rounded-(--rayon-carte) px-5 py-4 [&>*:not(svg)]:col-start-2 [&_p]:m-0";

// Aucun micro (alerte) : Wouzz fonctionne, la vidéo sera sans voix.
function NoMicrophone({ onRecheck }: Pick<MicNoticeProps, "onRecheck">) {
  return (
    <>
      <div role="status" className={`${BOX} bg-(--alerte-fond)`}>
        <Glyph
          name="microphone-off"
          className="mt-0.5 size-5 text-(--alerte)"
        />
        <p className="row-start-1 font-semibold text-(--alerte)">
          Aucun micro trouvé
        </p>
        <p>
          Vous pourrez enregistrer sans voix. Pour ajouter votre voix, branchez
          un micro, puis vérifiez de nouveau.
        </p>
      </div>
      <div className="flex flex-wrap gap-2">
        <ActionButton onClick={onRecheck}>
          <Glyph name="refresh" className="size-4" />
          Vérifier de nouveau
        </ActionButton>
      </div>
    </>
  );
}

// Vérification impossible (alerte) : panne technique, pas un constat d'absence de micro.
function CheckFailed({ onRecheck }: Pick<MicNoticeProps, "onRecheck">) {
  return (
    <>
      <div role="status" className={`${BOX} bg-(--alerte-fond)`}>
        <Glyph
          name="microphone-off"
          className="mt-0.5 size-5 text-(--alerte)"
        />
        <p className="row-start-1 font-semibold text-(--alerte)">
          Vérification du micro impossible
        </p>
        <p>Vous pourrez enregistrer quand même ; réessayez.</p>
      </div>
      <div className="flex flex-wrap gap-2">
        <ActionButton onClick={onRecheck}>
          <Glyph name="refresh" className="size-4" />
          Vérifier de nouveau
        </ActionButton>
      </div>
    </>
  );
}

// Accès refusé (erreur) : l'explication avec le chemin des paramètres de Windows, puis les deux gestes.
function AccessDenied({
  onRecheck,
  onOpenSettings,
}: Omit<MicNoticeProps, "kind">) {
  return (
    <>
      <div role="alert" className={`${BOX} bg-(--erreur-fond)`}>
        <Glyph name="blocked" className="mt-0.5 size-5 text-(--erreur)" />
        <p className="row-start-1 font-semibold text-(--erreur)">
          Windows bloque l'accès au micro
        </p>
        <p className="text-sm">
          Wouzz fonctionne, sans voix dans les vidéos. Pour autoriser le micro :
        </p>
        <ol className="m-0 mt-1 grid list-decimal gap-1 pl-5 text-sm">
          <li>
            Ouvrez les paramètres du micro{" "}
            <span className="font-mono text-[0.8125rem]">
              (Confidentialité et sécurité › Microphone)
            </span>
            .
          </li>
          <li>
            Activez « Autoriser les applications de bureau à accéder à votre
            microphone ».
          </li>
          <li>Revenez ici et vérifiez de nouveau.</li>
        </ol>
      </div>
      <div className="flex flex-wrap gap-2">
        <ActionButton onClick={onOpenSettings}>
          Ouvrir les paramètres du micro
          <Glyph name="external" className="size-4" />
        </ActionButton>
        <ActionButton variant="quiet" onClick={onRecheck}>
          <Glyph name="refresh" className="size-4" />
          Vérifier de nouveau
        </ActionButton>
      </div>
    </>
  );
}

// L'état du micro qui n'est pas « trouvé » : un message, puis ses boutons.
export function MicNotice({ kind, onRecheck, onOpenSettings }: MicNoticeProps) {
  if (kind === "access-denied") {
    return (
      <AccessDenied onRecheck={onRecheck} onOpenSettings={onOpenSettings} />
    );
  }
  return kind === "check-failed" ? (
    <CheckFailed onRecheck={onRecheck} />
  ) : (
    <NoMicrophone onRecheck={onRecheck} />
  );
}

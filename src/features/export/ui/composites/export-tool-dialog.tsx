import type {
  ExportToolProblem,
  ExportToolState,
} from "@/shared/lib/export-api";
import { Button } from "@/shared/ui/button";
import { ProgressBar } from "@/shared/ui/progress-bar";
import "@/features/recording/ui/recording.css";

const BUTTON_CLASSES = "h-(--cible) cursor-pointer px-4 text-sm";

const FAILURES: Record<ExportToolProblem, { title: string; text: string }> = {
  offline: {
    title: "Pas de connexion",
    text: "Il faut une connexion à Internet, une seule fois, pour télécharger l'outil d'export. Connectez-vous, puis relancez l'export.",
  },
  interrupted: {
    title: "Téléchargement interrompu",
    text: "La connexion s'est coupée. Relancez l'export pour recommencer.",
  },
  unavailable: {
    title: "Archive introuvable",
    text: "L'archive de FFmpeg n'est pas disponible à son adresse : son éditeur l'a peut-être retirée. Installez FFmpeg vous-même (avec libx264), quittez puis relancez Wouzz, et exportez de nouveau.",
  },
  corrupted: {
    title: "Le téléchargement a échoué",
    text: "Le fichier reçu n'est pas celui attendu : il a été effacé sans être lancé. Réessayez plus tard, ou installez FFmpeg vous-même, puis quittez et relancez Wouzz.",
  },
  disk: {
    title: "Écriture impossible",
    text: "Le disque est plein, ou le dossier de Wouzz refuse l'écriture. Libérez environ 250 Mo, puis relancez l'export.",
  },
  install: {
    title: "L'outil n'a pas pu être installé",
    text: "Vérifiez qu'il reste environ 250 Mo libres, puis relancez l'export, ou installez FFmpeg vous-même, puis quittez et relancez Wouzz.",
  },
};

// Le titre et le texte de l'étape ; chaque échec rappelle que rien n'est gardé et que la vidéo est là.
function dialogText(tool: ExportToolState): { title: string; text: string } {
  if (tool.phase === "failed") {
    const failure = FAILURES[tool.problem ?? "install"];
    return {
      title: failure.title,
      text: `${failure.text} Rien n'a été gardé ; la vidéo est intacte.`,
    };
  }
  if (tool.phase === "downloading") {
    return {
      title: "Téléchargement de FFmpeg…",
      text: `Wouzz télécharge l'outil d'export (environ ${tool.sizeMegabytes} Mo). Vous pouvez continuer à travailler.`,
    };
  }
  if (tool.phase === "installing") {
    return {
      title: "Installation de FFmpeg…",
      text: "Wouzz met l'outil en place. L'export démarre ensuite.",
    };
  }
  return {
    title: "Télécharger l'outil d'export ?",
    text: `Pour exporter, Wouzz a besoin de FFmpeg, qu'il n'a pas trouvé sur ce PC. Il le télécharge une seule fois (environ ${tool.sizeMegabytes} Mo), puis l'export démarre. Aucune donnée de votre part n'est envoyée.`,
  };
}

interface ExportToolDialogProps {
  tool: ExportToolState;
  /** Le lien vers les sources n'a pas pu s'ouvrir, sinon `null`. */
  sourcesError: string | null;
  onDownload: () => void;
  onOpenSources: () => void;
  /** « Annuler » (annonce, téléchargement, installation) ou « Fermer » (échec). */
  onCancel: () => void;
}

// Présentation seule : « titre, texte, [outil et licence | avancement], boutons à droite », comme le
// téléchargement du modèle. Échap vaut « Annuler » ou « Fermer » (géré par l'écran qui l'emploie).
export function ExportToolDialog(props: ExportToolDialogProps) {
  const { tool, onCancel } = props;
  const { title, text } = dialogText(tool);
  const isFailed = tool.phase === "failed";
  return (
    <div
      role="alertdialog"
      aria-modal="true"
      aria-labelledby="export-tool-title"
      aria-describedby="export-tool-text"
      className="flex w-115 max-w-full flex-col gap-4 rounded-(--rayon-carte) bg-(--surface) p-6 text-(--texte) [animation:bar-enter_var(--duree-moyenne)_var(--courbe-entree)] [box-shadow:var(--ombre-flottante)]"
    >
      <h1
        id="export-tool-title"
        className="text-lg leading-tight font-semibold"
      >
        {title}
      </h1>
      <p
        id="export-tool-text"
        className="text-sm leading-normal text-(--texte-secondaire)"
      >
        {text}
      </p>
      {tool.phase === "announce" && (
        <ToolCredits
          error={props.sourcesError}
          onOpenSources={props.onOpenSources}
        />
      )}
      {tool.phase === "downloading" && (
        <ProgressBar
          label="Téléchargement de l'outil d'export"
          percent={tool.percent}
        />
      )}
      <div className="flex flex-wrap justify-end gap-2">
        <Button
          type="button"
          variant={isFailed ? "default" : "ghost"}
          autoFocus={isFailed}
          onClick={onCancel}
          className={BUTTON_CLASSES}
        >
          {isFailed ? "Fermer" : "Annuler"}
        </Button>
        {tool.phase === "announce" && (
          <Button
            type="button"
            autoFocus
            onClick={props.onDownload}
            className={BUTTON_CLASSES}
          >
            Télécharger
          </Button>
        )}
      </div>
    </div>
  );
}

interface ToolCreditsProps {
  error: string | null;
  onOpenSources: () => void;
}

function ToolCredits({ error, onOpenSources }: ToolCreditsProps) {
  return (
    <div className="border-t border-(--filet) pt-3 text-sm">
      <dl className="grid grid-cols-[auto_1fr] gap-x-4 gap-y-1">
        <dt className="text-(--texte-secondaire)">Outil</dt>
        <dd>FFmpeg 9.1</dd>
        <dt className="text-(--texte-secondaire)">Licence</dt>
        <dd>GPL v3</dd>
        <dt className="text-(--texte-secondaire)">Éditeur</dt>
        <dd>gyan.dev, depuis GitHub</dd>
      </dl>
      <Button
        type="button"
        variant="link"
        onClick={onOpenSources}
        className="h-(--cible) cursor-pointer px-0 text-sm"
      >
        Voir le code source de FFmpeg
      </Button>
      {error !== null && (
        <p role="alert" className="font-medium text-(--erreur)">
          {error}
        </p>
      )}
    </div>
  );
}

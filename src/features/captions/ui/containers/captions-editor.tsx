// La fenêtre « captions-editor » : le créateur relit les sous-titres de sa vidéo, corrige le texte des
// phrases et les enregistre dans le `.srt` (US-033). Fenêtre de contrôle : le cœur la protège de la
// capture avant de la montrer (jamais dans la vidéo). Échap ferme, avec un avertissement s'il reste
// des corrections non enregistrées.
//
// Le lecteur de la vidéo est entre la barre de titre et la liste : « Écouter » une phrase y règle
// l'instant et lance la lecture.
//
// Entre la liste et le pied : la barre « Remplacer » ; « Revenir au texte d'origine » est dans le pied,
// avec sa confirmation.

import { useEffect } from "react";
import { videoUrl } from "@/shared/lib/captions-api";
import { notifyWindowReady } from "@/shared/lib/recording-api";
import { ReplaceBar } from "../composites/replace-bar";
import { RevertOriginDialog } from "../composites/revert-origin-dialog";
import { UnsavedCorrectionsDialog } from "../composites/unsaved-corrections-dialog";
import { VideoPlayerBox } from "../composites/video-player-box";
import {
  CaptionsEditorCard,
  type EditorRowView,
} from "../sections/captions-editor-card";
import { type CaptionsEditor, useCaptionsEditor } from "./use-captions-editor";
import type { EditorRow } from "./use-editor-rows";
import { useVideoPlayer, type VideoPlayer } from "./use-video-player";

// Le cœur montre la fenêtre une fois sa liste affichée : jamais de fenêtre vide.
function useNotifyReady(isReady: boolean) {
  useEffect(() => {
    if (!isReady) return;
    notifyWindowReady().catch((error) => {
      console.error(
        "éditeur des sous-titres : le cœur n'a pas été prévenu",
        error,
      );
    });
  }, [isReady]);
}

// Échap ferme l'éditeur ; quand la boîte est ouverte, il vaut « Annuler ».
function useEscape(onEscape: () => void) {
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") onEscape();
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [onEscape]);
}

// Après « Annuler » dans la boîte, le focus retourne là où il était.
function useRestoreFocus(isActive: boolean) {
  useEffect(() => {
    if (!isActive) return;
    const previous = document.activeElement;
    return () => {
      if (previous instanceof HTMLElement) previous.focus();
    };
  }, [isActive]);
}

// Le lecteur n'existe qu'une fois le chemin de la vidéo reçu du cœur.
function PlayerSlot({
  videoPath,
  player,
}: {
  videoPath: string | null;
  player: VideoPlayer;
}) {
  if (videoPath === null) return null;
  return (
    <VideoPlayerBox
      src={videoUrl(videoPath)}
      videoRef={player.videoRef}
      hasFailed={player.hasFailed}
      onError={player.onError}
    />
  );
}

function rowViews(editor: CaptionsEditor, rows: EditorRow[]): EditorRowView[] {
  return rows.map((row) => ({
    id: row.id,
    time: row.time,
    draft: row.draft,
    problem: editor.problemOf(row),
  }));
}

// Échap : ferme la boîte ouverte (il vaut « Annuler »), sinon demande la fermeture de l'éditeur.
function escapeAction(editor: CaptionsEditor): () => void {
  if (editor.isAskingToClose) return editor.keepEditing;
  if (editor.isAskingRevert) return editor.cancelRevert;
  return editor.requestClose;
}

// Une seule boîte à la fois ; la fermeture passe devant (Alt + F4 pendant la confirmation du retour).
function dialogOf(editor: CaptionsEditor) {
  if (editor.isAskingToClose) {
    return (
      <UnsavedCorrectionsDialog
        isSaving={editor.isSaving}
        onSave={editor.saveAndClose}
        onDiscard={editor.discardAndClose}
        onKeepEditing={editor.keepEditing}
      />
    );
  }
  if (editor.isAskingRevert) {
    return (
      <RevertOriginDialog
        onConfirm={editor.confirmRevert}
        onCancel={editor.cancelRevert}
      />
    );
  }
  return null;
}

export function CaptionsEditorWindow() {
  const editor = useCaptionsEditor();
  const player = useVideoPlayer(editor.videoPath);
  const { rows, isAskingToClose, isAskingRevert } = editor;

  useNotifyReady(rows !== null);
  useEscape(escapeAction(editor));
  useRestoreFocus(isAskingToClose || isAskingRevert);

  if (rows === null) return null;

  return (
    <main>
      <CaptionsEditorCard
        rows={rowViews(editor, rows)}
        message={editor.message}
        isSaveDisabled={editor.isSaving || !editor.isDirty}
        isSaving={editor.isSaving}
        player={<PlayerSlot videoPath={editor.videoPath} player={player} />}
        isListenDisabled={player.hasFailed}
        onChange={editor.edit}
        onListen={(id) => player.listenTo(rows, id)}
        replaceBar={
          <ReplaceBar
            isReplacing={editor.isReplacing}
            isSaving={editor.isSaving}
            onReplace={editor.replaceAll}
          />
        }
        onRevert={editor.askRevert}
        onSave={() => void editor.save()}
        onClose={editor.requestClose}
        dialog={dialogOf(editor)}
      />
    </main>
  );
}

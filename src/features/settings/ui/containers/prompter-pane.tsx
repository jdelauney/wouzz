// La rubrique « Prompteur » avec ses données : les préférences du prompteur (texte, fenêtre et repère,
// lecture, calques ou couleurs des mots, surligneur), enregistrées sans bouton au fil des changements, et
// « Revenir aux valeurs d'origine ». Les mêmes préférences servent à la fenêtre du prompteur : un
// changement fait de l'un ou l'autre côté arrive de l'autre. Look des Réglages, pas celui de « prompter ».

import { usePrompterPreferences } from "@/features/settings/ui/containers/use-prompter-preferences";
import { PrompterHighlightSection } from "@/features/settings/ui/sections/prompter-highlight-section";
import { PrompterLayersSection } from "@/features/settings/ui/sections/prompter-layers-section";
import { PrompterPlaybackSection } from "@/features/settings/ui/sections/prompter-playback-section";
import { PrompterTextSection } from "@/features/settings/ui/sections/prompter-text-section";
import { PrompterWindowSection } from "@/features/settings/ui/sections/prompter-window-section";
import { Button } from "@/shared/ui/button";

export function PrompterPane() {
  const { preferences, problem, change, restoreOrigin } =
    usePrompterPreferences();
  return (
    <>
      {preferences && (
        <div className="flex flex-col gap-8">
          <PrompterTextSection
            value={preferences.appearance}
            onChange={(appearance) => change({ ...preferences, appearance })}
          />
          <PrompterWindowSection
            value={preferences.appearance}
            onChange={(appearance) => change({ ...preferences, appearance })}
          />
          <PrompterPlaybackSection
            value={preferences.playback}
            onChange={(playback) => change({ ...preferences, playback })}
          />
          <PrompterLayersSection
            value={preferences.playback}
            onChange={(playback) => change({ ...preferences, playback })}
          />
          <PrompterHighlightSection
            value={preferences.playback}
            onChange={(playback) => change({ ...preferences, playback })}
          />
          <div>
            <Button
              type="button"
              variant="outline"
              onClick={restoreOrigin}
              className="h-(--cible) cursor-pointer px-4 text-sm"
            >
              Revenir aux valeurs d'origine
            </Button>
          </div>
        </div>
      )}
      {problem && (
        <p role="alert" className="mt-4 text-sm text-(--erreur)">
          {problem}
        </p>
      )}
    </>
  );
}

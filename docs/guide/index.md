# Guide de réalisation – mouzz-windows

> Généré automatiquement à partir des plans de `aidd_docs/tasks/` (`/pulse:guide`). **Ne pas le modifier à la main** : il est refait à chaque changement d'un plan.
> Suivez-le dans l'ordre : copiez chaque commande dans Claude Code, puis passez à la suivante. Les statuts reflètent les plans.

## Où en êtes-vous ?

Première version (US Indispensables planifiées) : 23/23 tâche(s) terminée(s).

Prochaine commande à copier : T102 – Mettre à jour, renommer et supprimer un profil personnel est en cours : la relecture et la vérification viennent ensuite.

```
/pulse:review T102
```

C'est la même que `/pulse:status`, sauf une fois le site en ligne ou quand des versions enregistrées ne sont pas encore envoyées : tapez alors `/pulse:status` pour l'étape à jour.

Tâche à reprendre : **T102 – Mettre à jour, renommer et supprimer un profil personnel** (🔄 en cours), US `US-040`, dans [enregistrer-une-video/US-040-enregistrer-ses-profils-d-export.md](enregistrer-une-video/US-040-enregistrer-ses-profils-d-export.md).

## Avant de construire

- [x] Préparer le projet : `/pulse:init` → `CLAUDE.md`
- [x] Raconter l'idée : `/pulse:brainstorm` → `docs/brief.md`
- [x] Décider de la première version : `/pulse:prd` → `docs/prd.md`
- [x] Choisir les outils : `/pulse:tech` → `docs/technical.md`
- [x] ⚪ Définir l'identité visuelle (facultatif, avant les user stories) : `/pulse:ui identite` → `docs/design.md`
- [x] Écrire les user stories, par groupe : `/pulse:us` → `docs/user-stories.md`
- [x] Spécifier une US : `/pulse:spec <US-XXX>` → `aidd_docs/tasks/<epic>/SPEC-US-XXX-<nom>.md`
- [x] Planifier sa spec : `/pulse:plan <US-XXX>` → `aidd_docs/tasks/<epic>/PLAN-SPEC-US-XXX-<nom>.md`

## Les plans

| Groupe | US | Priorité | Tâches | Terminées | Guide |
|---|---|---|---|---|---|
| curseur-en-evidence | US-001 – Repérer le curseur grâce à un anneau | Indispensable | 3 | 3/3 | [curseur-en-evidence/US-001-reperer-le-curseur-grace-a-un-anneau.md](curseur-en-evidence/US-001-reperer-le-curseur-grace-a-un-anneau.md) |
| curseur-en-evidence | US-002 – Voir chaque clic | Indispensable | 2 | 2/2 | [curseur-en-evidence/US-002-voir-chaque-clic.md](curseur-en-evidence/US-002-voir-chaque-clic.md) |
| curseur-en-evidence | US-003 – Afficher les touches pressées | Indispensable | 4 | 4/4 | [curseur-en-evidence/US-003-afficher-les-touches-pressees.md](curseur-en-evidence/US-003-afficher-les-touches-pressees.md) |
| enregistrer-une-video | US-004 – Enregistrer l'écran avec les effets | Indispensable | 5 | 5/5 | [enregistrer-une-video/US-004-enregistrer-l-ecran-avec-les-effets.md](enregistrer-une-video/US-004-enregistrer-l-ecran-avec-les-effets.md) |
| enregistrer-une-video | US-005 – Ajouter la voix du micro | Indispensable | 3 | 3/3 | [enregistrer-une-video/US-005-ajouter-la-voix-du-micro.md](enregistrer-une-video/US-005-ajouter-la-voix-du-micro.md) |
| demarrer-sans-configuration | US-007 – Démarrer avec le préréglage « Tutoriel » | Indispensable | 3 | 3/3 | [demarrer-sans-configuration/US-007-demarrer-avec-le-prereglage-tutoriel.md](demarrer-sans-configuration/US-007-demarrer-avec-le-prereglage-tutoriel.md) |
| enregistrer-une-video | US-006 – Retrouver la vidéo à la fin | Indispensable | 3 | 3/3 | [enregistrer-une-video/US-006-retrouver-la-video-a-la-fin.md](enregistrer-une-video/US-006-retrouver-la-video-a-la-fin.md) |
| curseur-en-evidence | US-008 – Assombrir l'écran autour du curseur (projecteur) | Essentiel | 2 | 2/2 | [curseur-en-evidence/US-008-assombrir-l-ecran-autour-du-curseur.md](curseur-en-evidence/US-008-assombrir-l-ecran-autour-du-curseur.md) |
| montrer-en-direct | US-009 – Zoomer en direct | Essentiel | 3 | 3/3 | [montrer-en-direct/US-009-zoomer-en-direct.md](montrer-en-direct/US-009-zoomer-en-direct.md) |
| montrer-en-direct | US-010 – Annoter l'écran | Essentiel | 2 | 2/2 | [montrer-en-direct/US-010-annoter-l-ecran.md](montrer-en-direct/US-010-annoter-l-ecran.md) |
| enregistrer-une-video | US-014 – Ajouter le son du PC | Essentiel | 2 | 2/2 | [enregistrer-une-video/US-014-ajouter-le-son-du-pc.md](enregistrer-une-video/US-014-ajouter-le-son-du-pc.md) |
| enregistrer-une-video | US-015 – Mettre l'enregistrement en pause | Essentiel | 2 | 2/2 | [enregistrer-une-video/US-015-mettre-l-enregistrement-en-pause.md](enregistrer-une-video/US-015-mettre-l-enregistrement-en-pause.md) |
| camera-et-sous-titres | US-011 – Montrer sa caméra dans une bulle | Essentiel | 5 | 5/5 | [camera-et-sous-titres/US-011-montrer-sa-camera-dans-une-bulle.md](camera-et-sous-titres/US-011-montrer-sa-camera-dans-une-bulle.md) |
| camera-et-sous-titres | US-012 – Générer les sous-titres en français | Essentiel | 5 | 5/5 | [camera-et-sous-titres/US-012-generer-les-sous-titres.md](camera-et-sous-titres/US-012-generer-les-sous-titres.md) |
| camera-et-sous-titres | US-013 – Incruster les sous-titres dans la vidéo | Essentiel | 4 | 4/4 | [camera-et-sous-titres/US-013-incruster-les-sous-titres.md](camera-et-sous-titres/US-013-incruster-les-sous-titres.md) |
| piloter-depuis-l-icone | US-027 – Ouvrir le panneau de l'icône | Essentiel | 3 | 3/3 | [piloter-depuis-l-icone/US-027-ouvrir-le-panneau-de-l-icone.md](piloter-depuis-l-icone/US-027-ouvrir-le-panneau-de-l-icone.md) |
| piloter-depuis-l-icone | US-028 – Couper un effet à la fois depuis le panneau | Essentiel | 2 | 2/2 | [piloter-depuis-l-icone/US-028-couper-un-effet-a-la-fois.md](piloter-depuis-l-icone/US-028-couper-un-effet-a-la-fois.md) |
| piloter-depuis-l-icone | US-029 – Choisir son micro depuis le panneau | Essentiel | 2 | 2/2 | [piloter-depuis-l-icone/US-029-choisir-son-micro-depuis-le-panneau.md](piloter-depuis-l-icone/US-029-choisir-son-micro-depuis-le-panneau.md) |
| regler-et-memoriser | US-016 – Régler chaque effet | Essentiel | 5 | 5/5 | [regler-et-memoriser/US-016-regler-chaque-effet.md](regler-et-memoriser/US-016-regler-chaque-effet.md) |
| regler-et-memoriser | US-017 – Créer ses préréglages | Essentiel | 3 | 3/3 | [regler-et-memoriser/US-017-creer-ses-prereglages.md](regler-et-memoriser/US-017-creer-ses-prereglages.md) |
| regler-et-memoriser | US-018 – Personnaliser les raccourcis | Essentiel | 3 | 3/3 | [regler-et-memoriser/US-018-personnaliser-les-raccourcis.md](regler-et-memoriser/US-018-personnaliser-les-raccourcis.md) |
| montrer-en-direct | US-030 – Choisir la forme d'une annotation | Essentiel | 4 | 4/4 | [montrer-en-direct/US-030-choisir-la-forme-d-une-annotation.md](montrer-en-direct/US-030-choisir-la-forme-d-une-annotation.md) |
| camera-et-sous-titres | US-031 – Choisir la forme de la bulle caméra | Essentiel | 2 | 2/2 | [camera-et-sous-titres/US-031-choisir-la-forme-de-la-bulle.md](camera-et-sous-titres/US-031-choisir-la-forme-de-la-bulle.md) |
| camera-et-sous-titres | US-032 – Placer la bulle caméra d'un raccourci | Essentiel | 3 | 3/3 | [camera-et-sous-titres/US-032-placer-la-bulle-d-un-raccourci.md](camera-et-sous-titres/US-032-placer-la-bulle-d-un-raccourci.md) |
| camera-et-sous-titres | US-033 – Corriger les sous-titres avant de les incruster | Essentiel | 3 | 3/3 | [camera-et-sous-titres/US-033-corriger-les-sous-titres.md](camera-et-sous-titres/US-033-corriger-les-sous-titres.md) |
| camera-et-sous-titres | US-034 – Choisir le style des sous-titres | Essentiel | 2 | 2/2 | [camera-et-sous-titres/US-034-choisir-le-style-des-sous-titres.md](camera-et-sous-titres/US-034-choisir-le-style-des-sous-titres.md) |
| montrer-en-direct | US-035 – Changer la couleur des annotations depuis la barre d'enregistrement | Essentiel | 2 | 2/2 | [montrer-en-direct/US-035-changer-la-couleur-depuis-la-barre.md](montrer-en-direct/US-035-changer-la-couleur-depuis-la-barre.md) |
| enregistrer-une-video | US-036 – Lire son texte au prompteur | Essentiel | 7 | 7/7 | [enregistrer-une-video/US-036-lire-son-texte-au-prompteur.md](enregistrer-une-video/US-036-lire-son-texte-au-prompteur.md) |
| camera-et-sous-titres | US-037 – Régler le cadre de la bulle caméra | Essentiel | 3 | 3/3 | [camera-et-sous-titres/US-037-regler-le-cadre-de-la-bulle.md](camera-et-sous-titres/US-037-regler-le-cadre-de-la-bulle.md) |
| camera-et-sous-titres | US-038 – Agrandir la bulle caméra | Essentiel | 3 | 3/3 | [camera-et-sous-titres/US-038-agrandir-la-bulle.md](camera-et-sous-titres/US-038-agrandir-la-bulle.md) |
| enregistrer-une-video | US-039 – Exporter la vidéo selon un profil | Essentiel | 4 | 4/4 | [enregistrer-une-video/US-039-exporter-la-video-selon-un-profil.md](enregistrer-une-video/US-039-exporter-la-video-selon-un-profil.md) |
| enregistrer-une-video | US-040 – Enregistrer ses profils d'export | Essentiel | 3 | 1/3 | [enregistrer-une-video/US-040-enregistrer-ses-profils-d-export.md](enregistrer-une-video/US-040-enregistrer-ses-profils-d-export.md) |
| regler-et-memoriser | US-041 – Savoir qu'une nouvelle version existe | Essentiel | 3 | 3/3 | [regler-et-memoriser/US-041-savoir-qu-une-nouvelle-version-existe.md](regler-et-memoriser/US-041-savoir-qu-une-nouvelle-version-existe.md) |

## Conventions

- 🔵 Étape obligatoire (le chemin normal)
- ⚪ Étape facultative (conseillée, mais on peut s'en passer)
- ⚠️ À faire avant (prérequis ou action manuelle de votre part)

## À chaque séance

```
/pulse:status      # où en est le projet, et quoi faire maintenant
```

La première fois, ou après une mise à jour du plugin Pulse : `/pulse:init` (il prépare le projet et remet ses contrôles à jour).

## Si vous êtes bloqué

- Une erreur, un bouton qui ne marche pas : `/pulse:fix "<message ou description>"`
- Le plan ne vous convient plus (une question, une tâche à changer) : `/pulse:refine <US-XXX> "<votre remarque>"`
- Des erreurs rouges dans le code : `/pulse:auto-fix`
- Une modification à défaire : `/pulse:annuler` (rien n'est perdu, tout se récupère)
- Toujours bloqué après deux essais : `/pulse:get-help` prépare une demande d'aide à transmettre

## Les 4 réflexes

1. **Une tâche à la fois.** Petit, testé, enregistré.
2. **C'est vous qui testez.** L'IA propose, vous validez.
3. **Jamais de vraie donnée ni de vraie clé** dans la conversation ou dans le code.
4. **« Si ce n'est pas interdit côté serveur, c'est autorisé. »**

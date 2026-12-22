# User stories – Wouzz

> Produit par `/pulse:nouveau` le 2026-12-06 à partir de `docs/prd.md`.
> Ce fichier est le **référentiel** des user stories : leur découpage par groupe, leur priorité et l'ordre du parcours.
> Le détail de chaque US (règles métier, exemple, critères d'acceptation) est dans son propre fichier : `aidd_docs/tasks/<epic>/US-XXX-<nom>.md`. Sa spec (`SPEC-US-XXX-<nom>.md`) et son plan (`PLAN-SPEC-US-XXX-<nom>.md`) sont rangés à côté.
> Un **groupe** rassemble les US d'un même grand besoin. Son dossier porte son nom court : minuscules, sans accent, mots séparés par des tirets.
> Identifiants : `US-001`, `US-002`… uniques dans tout le projet, attribués une seule fois.
> Priorités : **Indispensable** (la première version) · **Essentiel** · **Optionnel** · **En attente** (hors périmètre pour l'instant).
> Taille : **S** (une tâche) · **M** (2 ou 3 tâches) · **L** (à découper avant la spec).

## Groupes

| Groupe | Dossier | Objectif | US |
|---|---|---|---|
| Mettre le curseur en évidence | `aidd_docs/tasks/curseur-en-evidence/` | Le spectateur sait toujours où regarder et ce qui est fait | US-001, US-002, US-003, US-008, US-021, US-022, US-023 |
| Enregistrer une vidéo | `aidd_docs/tasks/enregistrer-une-video/` | Obtenir une vidéo du tutoriel, effets et son compris | US-004, US-005, US-006, US-014, US-015, US-036, US-039, US-040, US-024 |
| Démarrer sans configuration | `aidd_docs/tasks/demarrer-sans-configuration/` | Être prêt à enregistrer en un clic dès l'installation | US-007 |
| Montrer en direct | `aidd_docs/tasks/montrer-en-direct/` | Attirer l'attention sur un détail pendant le tutoriel | US-009, US-010, US-030, US-035, US-019, US-020, US-025 |
| Caméra et sous-titres | `aidd_docs/tasks/camera-et-sous-titres/` | Rendre le tutoriel plus humain et plus accessible | US-011, US-012, US-013, US-031, US-032, US-033, US-034, US-037, US-038, US-026 |
| Piloter depuis l'icône | `aidd_docs/tasks/piloter-depuis-l-icone/` | Tout piloter d'un clic, sans ouvrir de fenêtre | US-027, US-028, US-029 |
| Régler et mémoriser | `aidd_docs/tasks/regler-et-memoriser/` | Adapter l'outil à ses habitudes, une fois pour toutes | US-016, US-017, US-018, US-041 |

## Parcours utilisateur

US-007 → US-001 → US-002 → US-003 → US-004 → US-005 → US-006. La dernière clôt la première version.

## Ordre de réalisation

> L'ordre dans lequel les US se spécifient et se réalisent : d'abord ce dont les autres dépendent, puis par priorité (Indispensable, Essentiel, Optionnel), puis dans l'ordre du parcours.

US-001 → US-002 → US-003 → US-004 → US-005 → US-007 → US-006 → US-008 → US-009 → US-010 → US-014 → US-015 → US-011 → US-012 → US-013 → US-027 → US-028 → US-029 → US-016 → US-017 → US-018 → US-030 → US-031 → US-032 → US-033 → US-034 → US-035 → US-036 → US-037 → US-038 → US-039 → US-040 → US-041 → US-019 → US-020 → US-021 → US-022 → US-023 → US-024 → US-025 → US-026

---

## Groupe – Mettre le curseur en évidence (`curseur-en-evidence`)

> Le spectateur sait toujours où regarder et ce qui est fait.

| ID | Titre | Acteur | Priorité | Taille | Dépend de | Fichier |
|---|---|---|---|---|---|---|
| US-001 | Repérer le curseur grâce à un anneau | créateur | Indispensable | M | — | [US-001-reperer-le-curseur-grace-a-un-anneau.md](../aidd_docs/tasks/curseur-en-evidence/US-001-reperer-le-curseur-grace-a-un-anneau.md) |
| US-002 | Voir chaque clic | créateur | Indispensable | S | US-001 | [US-002-voir-chaque-clic.md](../aidd_docs/tasks/curseur-en-evidence/US-002-voir-chaque-clic.md) |
| US-003 | Afficher les touches pressées | créateur | Indispensable | M | US-001 | [US-003-afficher-les-touches-pressees.md](../aidd_docs/tasks/curseur-en-evidence/US-003-afficher-les-touches-pressees.md) |
| US-008 | Assombrir l'écran autour du curseur (projecteur) | créateur | Essentiel | S | US-001 | [US-008-assombrir-l-ecran-autour-du-curseur.md](../aidd_docs/tasks/curseur-en-evidence/US-008-assombrir-l-ecran-autour-du-curseur.md) |
| US-021 | Laisser une traînée derrière le curseur | créateur | Optionnel | S | US-001 | — (détaillée lors de sa spec) |
| US-022 | Entendre un son à chaque clic | créateur | Optionnel | S | US-002 | — (détaillée lors de sa spec) |
| US-023 | Secouer la souris pour retrouver le curseur | créateur | Optionnel | S | US-001 | — (détaillée lors de sa spec) |

## Groupe – Enregistrer une vidéo (`enregistrer-une-video`)

> Obtenir une vidéo du tutoriel, effets et son compris.

| ID | Titre | Acteur | Priorité | Taille | Dépend de | Fichier |
|---|---|---|---|---|---|---|
| US-004 | Enregistrer l'écran avec les effets | créateur | Indispensable | M | US-001 | [US-004-enregistrer-l-ecran-avec-les-effets.md](../aidd_docs/tasks/enregistrer-une-video/US-004-enregistrer-l-ecran-avec-les-effets.md) |
| US-005 | Ajouter la voix du micro | créateur | Indispensable | M | US-004 | [US-005-ajouter-la-voix-du-micro.md](../aidd_docs/tasks/enregistrer-une-video/US-005-ajouter-la-voix-du-micro.md) |
| US-006 | Retrouver la vidéo à la fin | créateur | Indispensable | S | US-004 | [US-006-retrouver-la-video-a-la-fin.md](../aidd_docs/tasks/enregistrer-une-video/US-006-retrouver-la-video-a-la-fin.md) |
| US-014 | Ajouter le son du PC | créateur | Essentiel | S | US-005 | [US-014-ajouter-le-son-du-pc.md](../aidd_docs/tasks/enregistrer-une-video/US-014-ajouter-le-son-du-pc.md) |
| US-015 | Mettre l'enregistrement en pause | créateur | Essentiel | S | US-004 | [US-015-mettre-l-enregistrement-en-pause.md](../aidd_docs/tasks/enregistrer-une-video/US-015-mettre-l-enregistrement-en-pause.md) |
| US-036 | Lire son texte au prompteur | créateur | Essentiel | M | US-004, US-018 | [US-036-lire-son-texte-au-prompteur.md](../aidd_docs/tasks/enregistrer-une-video/US-036-lire-son-texte-au-prompteur.md) |
| US-039 | Exporter la vidéo selon un profil | créateur | Essentiel | M | US-006 | [US-039-exporter-la-video-selon-un-profil.md](../aidd_docs/tasks/enregistrer-une-video/US-039-exporter-la-video-selon-un-profil.md) |
| US-040 | Enregistrer ses profils d'export | créateur | Essentiel | M | US-039 | [US-040-enregistrer-ses-profils-d-export.md](../aidd_docs/tasks/enregistrer-une-video/US-040-enregistrer-ses-profils-d-export.md) |
| US-024 | Choisir la qualité de la vidéo (720p à 4K, 30 ou 60 i/s) | créateur | Optionnel | S | US-004 | — (détaillée lors de sa spec) |

## Groupe – Démarrer sans configuration (`demarrer-sans-configuration`)

> Être prêt à enregistrer en un clic dès l'installation.

| ID | Titre | Acteur | Priorité | Taille | Dépend de | Fichier |
|---|---|---|---|---|---|---|
| US-007 | Démarrer avec le préréglage « Tutoriel » | créateur | Indispensable | M | US-003, US-005 | [US-007-demarrer-avec-le-prereglage-tutoriel.md](../aidd_docs/tasks/demarrer-sans-configuration/US-007-demarrer-avec-le-prereglage-tutoriel.md) |

## Groupe – Montrer en direct (`montrer-en-direct`)

> Attirer l'attention sur un détail pendant le tutoriel.

| ID | Titre | Acteur | Priorité | Taille | Dépend de | Fichier |
|---|---|---|---|---|---|---|
| US-009 | Zoomer en direct | créateur | Essentiel | M | US-001 | [US-009-zoomer-en-direct.md](../aidd_docs/tasks/montrer-en-direct/US-009-zoomer-en-direct.md) |
| US-010 | Annoter l'écran | créateur | Essentiel | M | US-001 | [US-010-annoter-l-ecran.md](../aidd_docs/tasks/montrer-en-direct/US-010-annoter-l-ecran.md) |
| US-030 | Choisir la forme d'une annotation | créateur | Essentiel | M | US-010 | [US-030-choisir-la-forme-d-une-annotation.md](../aidd_docs/tasks/montrer-en-direct/US-030-choisir-la-forme-d-une-annotation.md) |
| US-035 | Changer la couleur des annotations depuis la barre d'enregistrement | créateur | Essentiel | S | US-010, US-016 | [US-035-changer-la-couleur-depuis-la-barre.md](../aidd_docs/tasks/montrer-en-direct/US-035-changer-la-couleur-depuis-la-barre.md) |
| US-019 | Grossir une zone avec la loupe | créateur | Optionnel | S | US-001 | — (détaillée lors de sa spec) |
| US-020 | Assombrir tout sauf la fenêtre active (mode Focus) | créateur | Optionnel | S | US-001 | — (détaillée lors de sa spec) |
| US-025 | Zoomer automatiquement au clic | créateur | Optionnel | S | US-009 | — (détaillée lors de sa spec) |

## Groupe – Caméra et sous-titres (`camera-et-sous-titres`)

> Rendre le tutoriel plus humain et plus accessible.

| ID | Titre | Acteur | Priorité | Taille | Dépend de | Fichier |
|---|---|---|---|---|---|---|
| US-011 | Montrer sa caméra dans une bulle | créateur | Essentiel | M | US-004 | [US-011-montrer-sa-camera-dans-une-bulle.md](../aidd_docs/tasks/camera-et-sous-titres/US-011-montrer-sa-camera-dans-une-bulle.md) |
| US-012 | Générer les sous-titres en français | créateur | Essentiel | M | US-005 | [US-012-generer-les-sous-titres.md](../aidd_docs/tasks/camera-et-sous-titres/US-012-generer-les-sous-titres.md) |
| US-013 | Incruster les sous-titres dans la vidéo | créateur | Essentiel | S | US-012 | [US-013-incruster-les-sous-titres.md](../aidd_docs/tasks/camera-et-sous-titres/US-013-incruster-les-sous-titres.md) |
| US-031 | Choisir la forme de la bulle caméra | créateur | Essentiel | S | US-011, US-016 | [US-031-choisir-la-forme-de-la-bulle.md](../aidd_docs/tasks/camera-et-sous-titres/US-031-choisir-la-forme-de-la-bulle.md) |
| US-032 | Placer la bulle caméra d'un raccourci | créateur | Essentiel | S | US-011, US-018 | [US-032-placer-la-bulle-d-un-raccourci.md](../aidd_docs/tasks/camera-et-sous-titres/US-032-placer-la-bulle-d-un-raccourci.md) |
| US-033 | Corriger les sous-titres avant de les incruster | créateur | Essentiel | M | US-013 | [US-033-corriger-les-sous-titres.md](../aidd_docs/tasks/camera-et-sous-titres/US-033-corriger-les-sous-titres.md) |
| US-034 | Choisir le style des sous-titres | créateur | Essentiel | M | US-013, US-016 | [US-034-choisir-le-style-des-sous-titres.md](../aidd_docs/tasks/camera-et-sous-titres/US-034-choisir-le-style-des-sous-titres.md) |
| US-037 | Régler le cadre de la bulle caméra | créateur | Essentiel | S | US-031 | [US-037-regler-le-cadre-de-la-bulle.md](../aidd_docs/tasks/camera-et-sous-titres/US-037-regler-le-cadre-de-la-bulle.md) |
| US-038 | Agrandir la bulle caméra | créateur | Essentiel | S | US-011, US-016 | [US-038-agrandir-la-bulle.md](../aidd_docs/tasks/camera-et-sous-titres/US-038-agrandir-la-bulle.md) |
| US-026 | Afficher les sous-titres en direct | créateur | Optionnel | M | US-012 | — (détaillée lors de sa spec) |

## Groupe – Piloter depuis l'icône (`piloter-depuis-l-icone`)

> Tout piloter d'un clic, sans ouvrir de fenêtre.

| ID | Titre | Acteur | Priorité | Taille | Dépend de | Fichier |
|---|---|---|---|---|---|---|
| US-027 | Ouvrir le panneau de l'icône | créateur | Essentiel | M | US-004, US-007 | [US-027-ouvrir-le-panneau-de-l-icone.md](../aidd_docs/tasks/piloter-depuis-l-icone/US-027-ouvrir-le-panneau-de-l-icone.md) |
| US-028 | Couper un effet à la fois depuis le panneau | créateur | Essentiel | S | US-027 | [US-028-couper-un-effet-a-la-fois.md](../aidd_docs/tasks/piloter-depuis-l-icone/US-028-couper-un-effet-a-la-fois.md) |
| US-029 | Choisir son micro depuis le panneau | créateur | Essentiel | S | US-027, US-005 | [US-029-choisir-son-micro-depuis-le-panneau.md](../aidd_docs/tasks/piloter-depuis-l-icone/US-029-choisir-son-micro-depuis-le-panneau.md) |

## Groupe – Régler et mémoriser (`regler-et-memoriser`)

> Adapter l'outil à ses habitudes, une fois pour toutes.

| ID | Titre | Acteur | Priorité | Taille | Dépend de | Fichier |
|---|---|---|---|---|---|---|
| US-016 | Régler chaque effet | créateur | Essentiel | M | US-007 | [US-016-regler-chaque-effet.md](../aidd_docs/tasks/regler-et-memoriser/US-016-regler-chaque-effet.md) |
| US-017 | Créer ses préréglages | créateur | Essentiel | S | US-016, US-027 | [US-017-creer-ses-prereglages.md](../aidd_docs/tasks/regler-et-memoriser/US-017-creer-ses-prereglages.md) |
| US-018 | Personnaliser les raccourcis | créateur | Essentiel | S | US-016 | [US-018-personnaliser-les-raccourcis.md](../aidd_docs/tasks/regler-et-memoriser/US-018-personnaliser-les-raccourcis.md) |
| US-041 | Savoir qu'une nouvelle version existe | créateur | Essentiel | M | US-016, US-027 | [US-041-savoir-qu-une-nouvelle-version-existe.md](../aidd_docs/tasks/regler-et-memoriser/US-041-savoir-qu-une-nouvelle-version-existe.md) |

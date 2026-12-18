# US-037 – Régler le cadre de la bulle caméra – mouzz-windows

> Généré automatiquement à partir de `aidd_docs/tasks/camera-et-sous-titres/PLAN-SPEC-US-037-regler-le-cadre-de-la-bulle.md`. Retour au sommaire : [index.md](../index.md).
> Groupe : camera-et-sous-titres · Priorité : Essentiel

### T91 – Choisir le format portrait de la bulle

Statut : ✅ terminée · US-037

> dans la rubrique « Bulle caméra », le créateur choisit « Portrait » et sa proportion (4:5, 3:4, 9:16) ; la bulle devient verticale aussitôt, image recadrée, à l'écran et dans la vidéo.

- ⚠️ Action de votre part : Tests : « Chaque proportion du portrait recadre l'image sans la déformer » (@manuel) ; tests Rust de la largeur du portrait, de la proportion bornée et de la lecture d'un fichier ancien
- [x] 🔵 Réaliser
  ```
  /pulse:implement US-037 T91
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T91
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-037 T91`

🧪 Ce que vous vérifierez : US-037 critère 1 – choisir Portrait 3:4, puis 4:5 et 9:16 : la bulle prend chaque proportion sans déformer le visage ; « Proportion » n'apparaît qu'en portrait · critère 4 – relancer Wouzz : le portrait reste
📄 Fichiers concernés : à modifier : `src-tauri/src/features/camera/domain/bubble_shape.rs`, `src-tauri/src/features/settings/domain/camera_appearance.rs`, `src-tauri/src/features/settings/domain/setting.rs`, `src-tauri/src/features/camera/infrastructure/bubble_look.rs`, `src-tauri/src/features/camera/infrastructure/bubble_region.rs`, `src/shared/lib/settings-api.ts`, `src/shared/lib/camera-api.ts`, `src/features/settings/ui/sections/camera-section.tsx`, `src/features/settings/ui/containers/camera-pane.tsx`, `src-tauri/src/features/settings/infrastructure/appearance_commands.rs` (écart : rafraîchit la bulle quand la proportion change), `src/features/settings/ui/containers/use-appearance.ts` (écart : écrit le nouveau réglage)

### T92 – Régler le contour de la bulle

Statut : ✅ terminée · US-037

> le créateur règle l'épaisseur du contour (0 à 12 px, « Aucun » à 0) et sa couleur (pastilles, plus Graphite) ; le liseré change aussitôt, pris à l'intérieur de la bulle, l'ombre reste sans contour.

- ⚠️ Action de votre part : Tests : « Contour réglé à 0 sur une bulle ombrée », « Contour au maximum » (@manuel) ; tests Rust de l'épaisseur bornée et de la couleur refusée hors liste
- [x] 🔵 Réaliser
  ```
  /pulse:implement US-037 T92
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T92
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-037 T92`

🧪 Ce que vous vérifierez : US-037 critère 1 – contour blanc de 6 px sur la bulle portrait, à l'écran et dans une vidéo · critère 2 – contour à 0 sur une bulle carrée ombrée : plus de liseré, ombre visible ; contour à 12 px : la bulle garde sa hauteur
📄 Fichiers concernés : à modifier : `src-tauri/src/features/settings/domain/camera_appearance.rs`, `src-tauri/src/features/settings/domain/setting.rs`, `src-tauri/src/features/camera/infrastructure/bubble_look.rs`, `src/shared/lib/settings-api.ts`, `src/shared/lib/camera-api.ts`, `src/features/settings/ui/sections/camera-section.tsx`, `src/features/settings/ui/containers/camera-pane.tsx`, `src/features/camera/ui/containers/camera-bubble.tsx` ; écarts : à créer `src-tauri/src/features/settings/domain/border_color.rs` (couleur du contour, graphite + palette) et `src-tauri/src/features/settings/mod.rs` ; `src-tauri/src/features/settings/infrastructure/appearance_commands.rs` (pastilles du contour, rafraîchissement) ; `src-tauri/src/features/camera/infrastructure/bubble_window.rs` et `src-tauri/src/features/camera/mod.rs` (rafraîchissement léger sans redimensionner la fenêtre) ; `src/features/settings/ui/containers/settings.tsx` et `src/features/settings/ui/containers/use-appearance.ts` (transmission)

### T93 – Régler l'arrondi des coins

Statut : ✅ terminée · US-037

> le créateur règle l'arrondi de 0 % (coins droits) à 100 % (côtés courts en demi-cercle) pour le carré, le rectangle et le portrait ; grisé en rond ; « Rétablir » ramène le cadre « Tutoriel ».

- ⚠️ Action de votre part : Tests : « Arrondi réglé sur une bulle ronde », « Les bornes de l'arrondi sur un rectangle », « Rétablir revient au cadre du préréglage Tutoriel », « Wouzz relancé avec un médaillon portrait » (@manuel) ; tests Rust du diamètre des angles selon l'arrondi (0, 44, 100 %) et de l'arrondi borné
- [x] 🔵 Réaliser
  ```
  /pulse:implement US-037 T93
  ```
- [x] 🔵 Relire, puis tester vous-même
  ```
  /pulse:review T93
  ```
- [x] 🔵 Enregistrer la version
  ```
  /pulse:commit
  ```
- ⚪ Ou les trois d'un coup, avec des points d'arrêt : `/pulse:spirc US-037 T93`

🧪 Ce que vous vérifierez : US-037 critère 3 – arrondi sur une bulle ronde : grisé, la bulle reste ronde ; 0 % puis 100 % sur un rectangle · critère 4 – « Rétablir » : bulle ronde, liseré graphite 3 px ; un préréglage enregistré garde le cadre
📄 Fichiers concernés : à modifier : `src-tauri/src/features/camera/domain/bubble_shape.rs`, `src-tauri/src/features/settings/domain/camera_appearance.rs`, `src-tauri/src/features/settings/domain/setting.rs`, `src-tauri/src/features/camera/infrastructure/bubble_look.rs`, `src-tauri/src/features/camera/infrastructure/bubble_region.rs`, `src/shared/lib/camera-api.ts`, `src/features/settings/ui/sections/camera-section.tsx` ; écarts : `src-tauri/src/features/camera/infrastructure/bubble_window.rs` et `src-tauri/src/features/camera/mod.rs` (refaire la découpe sans déplacer la fenêtre), `src-tauri/src/features/settings/infrastructure/appearance_commands.rs`, `src/shared/lib/settings-api.ts`, `src/features/settings/ui/containers/camera-pane.tsx`, `src/features/settings/ui/containers/use-appearance.ts`, `src/features/camera/ui/containers/camera-bubble.tsx` (transmission), `src/features/settings/ui/composites/value-slider.tsx` (curseur grisable)

## Fin de US-037

- 🔵 Mettre la nouvelle version en ligne (une fois la première version en ligne) : `/pulse:deploy`
- ⚪ Contrôle de sécurité rapide : `/pulse:security rapide` (ou l'audit complet : `/pulse:security`)
- ⚪ Erreurs rouges dans le code : `/pulse:auto-fix`
- ⚪ Lancer les tests automatiques (s'il y en a) : `/pulse:test`
- ⚪ Vérifier que la mémoire du projet est à jour : `/pulse:memory actualiser`

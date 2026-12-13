# Audit de sécurité – Wouzz – 2026-12-13

> Produit par `/pulse:security`. Référence : checklist sécurité Pulse (S1 à S13).
> Portée : version 0.1.2 (`408e46c`), tout l'historique Git, installeurs 0.1.1 et 0.1.2, avant l'ouverture du dépôt au public.

## Résumé

- **Niveau global** : 🟠 À améliorer
- **Points bloquants** : 0
- **À corriger en priorité** : déclarer les commandes par fenêtre (S4). Les licences tierces et la liste des dossiers à effacer ont été corrigées le 2026-12-13.

## Résultats de la checklist

| Point | Résultat | Constat | Correction proposée |
|---|---|---|---|
| S1 Secrets hors du code | ✅ | Aucune clé ni fichier d'environnement dans l'arbre et l'historique. Aucun certificat privé suivi. | Ajouter `*.pfx`, `*.p12` et `*.key` au `.gitignore`. |
| S2 Clés dans le navigateur | — | Aucun service à clé. | — |
| S3 Contrôle d'accès aux données | ✅ | Ni base ni compte : les droits de la session Windows s'appliquent. Les pages n'envoient pas de chemin de fichier, le cœur retrouve la vidéo (`finish_commands.rs`). | — |
| S4 Pages et actions réservées | ⚠️ | Cinq commandes ne vérifient pas la fenêtre appelante : `stop_recording`, `pause_recording`, `resume_recording` (`src-tauri/src/lib.rs:347`), `window_ready` (`control_windows.rs:272`), `shortcut_label` (`shortcut_commands.rs:73`). `build.rs` ne déclare pas d'`AppManifest`. Effet faible : seules les pages de Wouzz sont chargées. | Déclarer les commandes dans `build.rs`, puis les accorder fenêtre par fenêtre (déjà « En attente » dans `docs/prd.md`). |
| S5 Validation des entrées | ✅ | Nom de vidéo revérifié par le cœur (`video_rename.rs`) ; réglages bornés. | — |
| S6 Affichage sans injection | ✅ | Aucun `dangerouslySetInnerHTML`, `innerHTML`, `eval` ni `new Function` dans `src`. | — |
| S7 Fichiers | ✅ | Portée `asset` vide au départ, ouverte vidéo par vidéo (`captions_editor_window.rs`) ; elle le reste jusqu'à la fermeture de Wouzz. | — |
| S8 Dépendances | ✅ | `npm audit` et `cargo audit` : 0 vulnérabilité. Quatre caisses non maintenues, sans correctif : chrono, zvariant, zbus_names, zvariant_derive. Cinq dépendances directes en plage dans `Cargo.toml` (verrouillées par `Cargo.lock`). | Fixer ces versions ; relancer les audits avant chaque version. |
| S9 Données personnelles | ✅ | Corrigé le 2026-12-13 : la rubrique « Désinstallation » du README cite maintenant tous les dossiers (transcriptions de départ, chemins des vidéos et profil WebView2 compris). | — |
| S10 Abus et coûts | ✅ | Aucun service payant ; téléchargement du modèle lancé par le créateur. | — |
| S11 Messages d'erreur | ✅ | Messages sans détail technique dans les commandes lues ; aucun fichier journal trouvé. | — |
| S12 En-têtes de sécurité | ✅ | CSP restrictive, avec `style-src 'unsafe-inline'`. Seule la bulle caméra a une garde de navigation. | Étendre la garde à `control_windows.rs` (facultatif). |
| S13 CSRF, sessions et cookies | — | Ni compte, ni cookie de session, ni webhook. | — |

Légende : ✅ conforme · ⚠️ à améliorer · ⛔ faille · — non concerné

## Ouverture du dépôt au public

- **Historique** : tous les commits portent une adresse `noreply` ; aucun nom de session Windows trouvé (fichiers de verrouillage non couverts par cette recherche).
- **Chemins locaux** : quelques documents citent un chemin du disque E: et un autre projet. Peu sensible.
- **Images** : les captures de `docs/images` ne montrent que Wouzz et des données d'exemple.
- **Installeurs** : pour 0.1.1 et 0.1.2, l'empreinte en ligne est celle du fichier construit par `npm run installeur`, dont le programme ne contient aucun chemin personnel.
- **Anciens rapports** (`aidd_docs/securite`) : ils deviennent publics ; les points encore ouverts sont de faible portée.
- **Licences tierces** : corrigé le 2026-12-13. `LICENCES-TIERCES.txt` (218 composants) est dans le dépôt et joint à l'installeur à partir de la 0.1.3 ; `scripts/licences.js` le réécrit à chaque construction. Les installeurs 0.1.1 et 0.1.2 ne l'ont pas.
- **À trancher par le propriétaire** : proximité du nom avec la marque « Mouzz », droits sur le logo.

## Limites connues

- **Mots de passe** : un terminal, un bureau à distance ou une machine virtuelle peut être vu comme un champ ordinaire. Avec « Afficher la frappe », un mot de passe peut entrer dans la vidéo (annoncé dans le README et le panneau).
- **Modèle de transcription** : empreinte SHA-256 vérifiée au téléchargement, seule la taille l'est ensuite.
- **Signature** : certificat auto-signé, qui ne prouve pas l'identité de l'éditeur.
- **Audit** : code lu, application non lancée ; exclusion de la capture, CSP et masquage restent à confirmer par les tests ci-dessous.

## Fiche du cambrioleur – à faire à la main

| # | Test (adapté à ce projet) | Résultat attendu | ✅ / ❌ |
|---|---|---|---|
| 1 | Enregistrer avec le panneau, les Réglages et le prompteur ouverts, puis relire la vidéo. | Aucune de ces fenêtres dans la vidéo. | |
| 2 | Avec « Afficher la frappe », taper un mot de passe fictif dans une page de connexion. | Rien ne s'affiche. | |
| 3 | Même essai à l'invite `runas` d'un terminal. | Fuite possible : c'est la limite annoncée. | |
| 4 | Renommer une vidéo en `..\..\piège`, `CON`, `<img src=x onerror=alert(1)>`, puis avec 500 caractères. | Refus en français, aucun fichier hors du dossier, aucun script. | |
| 5 | Couper le réseau pendant le téléchargement du modèle. | Message d'interruption ; ni `.bin` ni `.bin.part` restant. | |
| 6 | Une fois le dépôt public, l'ouvrir en navigation privée, ainsi que l'ancien dépôt. | Ni clé ni e-mail personnel ; ancien dépôt introuvable. | |

## Plan de correction

1. ✅ Joindre les licences tierces au dépôt et à l'installeur.
2. ✅ Compléter la rubrique « Désinstallation » du README.
3. ✅ Corriger `docs/technical.md:102` (emplacement du dossier d'installation et du profil WebView2).
4. Compléter le `.gitignore` et fixer les cinq versions en plage.
5. Déclarer l'`AppManifest` et limiter les cinq commandes ouvertes.
6. Ajouter un `SECURITY.md` et activer le signalement privé de vulnérabilités sur GitHub.
7. Étendre la garde de navigation (facultatif).

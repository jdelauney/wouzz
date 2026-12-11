# Fiche de test – US-034 – Choisir le style des sous-titres

**Contrôles automatiques (lancés par l'assistant)** : formatage, clippy, Biome, types et toute la suite de tests au vert (`pulse-aidd preuve`, 2026-12-11).

## Avant de commencer

- Lancez Wouzz : dans un terminal ouvert dans le dossier du projet, tapez `npm run tauri dev` (aucun autre Vite ouvert). Pour l'arrêter : Ctrl + C dans ce terminal.
- Gardez sous la main une courte vidéo Wouzz déjà enregistrée, où vous parlez une dizaine de secondes (ou enregistrez-en une : « Aujourd'hui, on crée une facture dans Atelier Compta. »).

## Choisir un style

- [ ] Clic gauche sur l'icône de Wouzz près de l'horloge, puis **Réglages**. Dans la liste de gauche, une rubrique **Sous-titres** est présente : cliquez dessus.
- [ ] Vous voyez Police, Taille, Couleur du texte, Couleur du fond, Opacité du fond, et l'aperçu « Voici une réplique de sous-titre » en blanc, sur un bandeau noir, en Segoe UI.
- [ ] Choisissez la police **Georgia** : l'aperçu passe aussitôt en Georgia.
- [ ] Choisissez la taille **Grande** : le texte de l'aperçu grandit.
- [ ] Couleur du texte : cliquez sur la pastille **Jaune** : le texte de l'aperçu devient jaune.
- [ ] Couleur du fond : cliquez sur **Bleu**, puis glissez l'opacité jusqu'à **50 %** : le bandeau devient bleu et laisse voir le fond à moitié.

## Voir le style dans la vidéo

- [ ] Ouvrez la fin d'enregistrement de votre vidéo et cliquez sur **Créer une version sous-titrée** (si on vous le demande, **Générer les sous-titres** d'abord).
- [ ] Ouvrez le fichier « … (sous-titres).mp4 » : les répliques sont en Georgia, plus grandes qu'avant, jaunes, sur un bandeau bleu à moitié transparent.
- [ ] Revenez à Réglages > Sous-titres, mettez l'opacité à **0 %**, refaites une version sous-titrée : le texte jaune s'affiche sans aucun bandeau.

## Mémorisé

- [ ] Remettez l'opacité à 50 %. Quittez Wouzz (panneau de l'icône, **Quitter**), relancez-le, rouvrez Réglages > Sous-titres : Georgia, Grande, Jaune, Bleu, 50 % sont toujours choisis.

## Refusé pendant un enregistrement

- [ ] Lancez un enregistrement : la fenêtre Réglages se ferme. Arrêtez l'enregistrement : les réglages n'ont pas changé.

## Résultat

- Toutes les cases cochées : US-034 validée. Sinon, notez l'étape et ce que vous avez vu.

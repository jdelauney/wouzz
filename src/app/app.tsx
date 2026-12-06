import { Button } from "@/shared/ui/button";

// Fenêtre provisoire : elle montre que le thème est en place.
// Elle sera remplacée par les fenêtres de contrôle des user stories (accueil, réglages, barre d'enregistrement…).
export function App() {
  return (
    <main className="flex min-h-screen flex-col items-start gap-4 p-6">
      <h1>Wouzz</h1>
      <p className="text-muted-foreground">
        Le squelette est prêt. Les écrans arriveront avec les user stories.
      </p>
      <Button>Démarrer l'enregistrement</Button>
      <p className="font-mono text-sm text-muted-foreground">
        REC 00:00 · Ctrl + T
      </p>
    </main>
  );
}

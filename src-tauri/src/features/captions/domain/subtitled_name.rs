// Nom de la version sous-titrée d'une vidéo : `<nom> (sous-titres).mp4`, puis `(2)`, `(3)`… quand le
// nom est pris (comme les vidéos, US-004). Règle pure : l'appelant dit quels noms existent déjà.

const SUFFIX: &str = "(sous-titres)";
const EXTENSION: &str = "mp4";

pub struct SubtitledName;

impl SubtitledName {
    /// Le premier nom libre pour la vidéo de nom `stem` (sans extension). `is_taken` dit si un nom de
    /// fichier existe déjà dans le dossier : un fichier existant n'est jamais écrasé.
    pub fn free_name(stem: &str, is_taken: &dyn Fn(&str) -> bool) -> String {
        let first = format!("{stem} {SUFFIX}.{EXTENSION}");
        if !is_taken(&first) {
            return first;
        }
        (2u32..)
            .map(|number| format!("{stem} {SUFFIX} ({number}).{EXTENSION}"))
            .find(|candidate| !is_taken(candidate))
            .expect("la suite des numéros est infinie")
    }
}

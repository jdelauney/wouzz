// Les notifications Windows de Wouzz, par le plugin officiel de Tauri (identité de l'app gérée
// par le plugin, en développement comme une fois installé).

use tauri::{AppHandle, Runtime};
use tauri_plugin_notification::NotificationExt;

use crate::features::recording::Notifier;
use crate::features::recording::domain::notice::Notice;

pub struct ToastNotifier<R: Runtime> {
    app: AppHandle<R>,
}

impl<R: Runtime> ToastNotifier<R> {
    pub fn new(app: AppHandle<R>) -> Self {
        Self { app }
    }
}

impl<R: Runtime> Notifier for ToastNotifier<R> {
    fn notify(&self, notice: Notice) {
        let shown = self
            .app
            .notification()
            .builder()
            .title(notice.title())
            .body(notice.body())
            .show();
        if let Err(error) = shown {
            // Le créateur n'a pas son message : la raison technique va au journal, jamais à l'écran.
            eprintln!("notification Windows impossible ({notice:?}) : {error}");
        }
    }
}

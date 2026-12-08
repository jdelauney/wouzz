// Note, image après image, où est la bulle caméra dans l'image de la vidéo. La capture lit la place
// de la bulle (fenêtre du bureau) et la convertit dans le repère de la vidéo : écran enregistré,
// réduction à 1080 px de haut, zone laissée visible par le zoom en direct. La date est celle de
// l'image dans la vidéo (pauses retirées), pas celle de l'horloge : la version sous-titrée la relit
// telle quelle.

use std::sync::{Arc, Mutex, PoisonError};

use crate::features::camera::bubble_tracking::BubbleSpot;
use crate::features::camera::domain::bubble_trace::{BubbleTrace, DesktopView, to_image_wide};
use crate::features::recording::domain::av_clock::TICKS_PER_SECOND;
use crate::features::recording::domain::video_format::VideoSize;
use crate::features::zoom::domain::live_zoom::ScreenRect;
use crate::features::zoom::domain::visible_area::PixelRect;

const TICKS_PER_MILLISECOND: i64 = TICKS_PER_SECOND / 1_000;

/// La trace d'une vidéo en cours, partagée avec l'enregistreur qui la garde à l'arrêt.
pub(super) type SharedTrace = Arc<Mutex<BubbleTrace>>;

pub(super) struct BubbleSampler {
    spot: BubbleSpot,
    /// L'écran enregistré, en pixels du bureau.
    screen: ScreenRect,
    size: VideoSize,
    trace: SharedTrace,
}

impl BubbleSampler {
    pub(super) fn new(
        spot: BubbleSpot,
        screen: ScreenRect,
        size: VideoSize,
        trace: SharedTrace,
    ) -> Self {
        Self {
            spot,
            screen,
            size,
            trace,
        }
    }

    /// Note la place de la bulle pour l'image datée `timestamp` (centaines de nanosecondes de la
    /// vidéo). `region` est la zone de l'écran que cette image montre (l'écran entier sans zoom).
    pub(super) fn sample(&self, timestamp: i64, region: PixelRect) {
        let view = DesktopView {
            left: self.screen.left.saturating_add_unsigned(region.x),
            top: self.screen.top.saturating_add_unsigned(region.y),
            width: region.width,
            height: region.height,
        };
        let (place, width) = self.spot.get().unzip();
        let rect = to_image_wide(
            place,
            width.unwrap_or_default(),
            view,
            (self.size.width, self.size.height),
        );
        self.trace
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .note(timestamp / TICKS_PER_MILLISECOND, rect);
    }
}

// US-034 (@integration) : le style des sous-titres est gardé dans `settings.json`, relu après un
// redémarrage, et un style abîmé revient à l'origine sans toucher aux autres réglages.

mod common;

use common::TempFolder;
use wouzz_lib::features::captions::domain::burn_layout::BurnLayout;
use wouzz_lib::features::captions::infrastructure::caption_painter::{Band, blend_pixel};
use wouzz_lib::features::settings::domain::appearance::PaletteColor;
use wouzz_lib::features::settings::domain::caption_style::{
    CaptionBackground, CaptionFont, CaptionStyle, MAX_SIZE_PX, MIN_SIZE_PX,
};

// US-034-3 – Style relu après un redémarrage
#[test]
fn style_is_read_back_after_a_restart() {
    let folder = TempFolder::new();
    let chosen = CaptionStyle {
        font: CaptionFont::Georgia,
        size: 68,
        text_color: PaletteColor::Jaune,
        background: CaptionBackground::Color(PaletteColor::Bleu),
        background_opacity: 50,
    };
    folder
        .service()
        .save_caption_style(chosen)
        .expect("écriture");

    let relaunched = folder.service();

    assert_eq!(relaunched.caption_style(), chosen);
}

// US-034-4 – Style abîmé : seul le style revient à l'origine
#[test]
fn damaged_style_goes_back_to_the_default_and_the_rest_is_kept() {
    for damaged in [
        r#"{"font":"Segoe UI","size":"medium","text_color":"blanc","background":"noir","background_opacity":250}"#,
        r#"{"font":"Comic Neue","size":"medium","text_color":"blanc","background":"noir","background_opacity":70}"#,
    ] {
        let folder = TempFolder::new();
        let file = format!(
            r#"{{"version":1,"onboarding_done":true,"active_preset":"Tutoriel","appearance":{{"ring":{{"color":"vert","size":56,"thickness":4,"opacity":100}}}},"caption_style":{damaged}}}"#
        );
        folder.write_raw(file.as_bytes());

        let service = folder.service();

        assert_eq!(
            service.caption_style(),
            CaptionStyle::default(),
            "{damaged}"
        );
        assert_eq!(
            service.appearance_state().current().ring.color,
            PaletteColor::Vert,
            "l'anneau reste Vert : {damaged}"
        );
        assert!(!service.is_onboarding_needed(), "{damaged}");
        assert!(!service.take_damage_to_report(), "{damaged}");
    }
}

// US-034-1 – Taille en pixels : texte plus haut avec un nombre plus grand, proportionnel à la vidéo
#[test]
fn size_in_pixels_gives_the_text_height_scaled_to_the_video() {
    let text_px = |height: u32, size: u32| BurnLayout::with_text_size(1920, height, size).text_px();

    assert_eq!(text_px(1080, 54), 54);
    assert_eq!(text_px(1080, 120), 120);
    assert!(text_px(1080, 68) > text_px(1080, 54));
    assert_eq!(
        text_px(720, 54),
        36,
        "la taille suit la hauteur de la vidéo"
    );
    assert_eq!(text_px(1080, 24), 24);
}

// US-034-4 – Trois lignes à la taille maximale tiennent dans l'image, quelle que soit la définition
#[test]
fn three_lines_at_the_maximum_size_stay_inside_the_image() {
    for (width, height) in [(1920, 1080), (1280, 720), (640, 360)] {
        let layout = BurnLayout::with_text_size(width, height, u32::from(MAX_SIZE_PX));
        let lines = vec!["un deux trois quatre cinq six sept huit neuf dix onze douze ".repeat(6)];

        let placed = layout
            .place(&lines, &|text| {
                text.chars().count() as u32 * layout.text_px() / 2
            })
            .expect("réplique");

        assert!(placed.lines.len() <= 3, "{width}x{height}");
        assert!(
            placed.band.y + placed.band.height <= height,
            "{width}x{height}"
        );
        assert!(
            placed.band.x + placed.band.width <= width,
            "{width}x{height}"
        );
    }
}

// US-034-4 – Ancienne taille nommée relue en pixels
#[test]
fn old_named_size_is_read_back_in_pixels() {
    for (name, pixels) in [
        ("small", 42),
        ("medium", 54),
        ("large", 68),
        ("extra_large", 83),
    ] {
        let folder = TempFolder::new();
        let file = format!(
            r#"{{"version":1,"onboarding_done":true,"active_preset":"Tutoriel","caption_style":{{"font":"Arial","size":"{name}","text_color":"jaune","background":"noir","background_opacity":50}}}}"#
        );
        folder.write_raw(file.as_bytes());

        let style = folder.service().caption_style();

        assert_eq!(style.size, pixels, "{name}");
        assert_eq!(
            style.font,
            CaptionFont::Arial,
            "le reste du style est gardé : {name}"
        );
    }
}

// US-034-4 – Taille hors bornes : refusée, et un fichier qui en porte une redonne le style d'origine
#[test]
fn out_of_bounds_size_is_refused_and_a_stored_one_goes_back_to_the_default() {
    for size in [MIN_SIZE_PX - 1, MAX_SIZE_PX + 1, u16::MAX] {
        let style = CaptionStyle {
            size,
            ..CaptionStyle::default()
        };
        assert!(!style.is_within_bounds(), "{size}");
    }
    for size in [MIN_SIZE_PX, 54, MAX_SIZE_PX] {
        let style = CaptionStyle {
            size,
            ..CaptionStyle::default()
        };
        assert!(style.is_within_bounds(), "{size}");
    }

    let folder = TempFolder::new();
    folder.write_raw(
        br#"{"version":1,"onboarding_done":true,"active_preset":"Tutoriel","caption_style":{"font":"Arial","size":500,"text_color":"blanc","background":"noir","background_opacity":70}}"#,
    );
    assert_eq!(folder.service().caption_style(), CaptionStyle::default());
}

// US-034-2 – Opacité du fond : 0 % transparent, 100 % plein
#[test]
fn background_opacity_goes_from_transparent_to_full_without_overflow() {
    let alpha_of = |percent: u8| {
        CaptionStyle {
            background_opacity: percent,
            ..CaptionStyle::default()
        }
        .background_alpha()
    };

    assert_eq!(alpha_of(0), 0);
    assert_eq!(alpha_of(70), 179);
    assert_eq!(alpha_of(100), 255);
    assert_eq!(alpha_of(250), 255, "au-delà de 100 %, le fond reste plein");
}

// US-034-2 – Le dessin d'un pixel suit l'opacité du fond et la couleur du texte
#[test]
fn pixel_follows_the_background_opacity_and_the_text_color() {
    let style = |percent: u8| CaptionStyle {
        text_color: PaletteColor::Jaune,
        background: CaptionBackground::Color(PaletteColor::Bleu),
        background_opacity: percent,
        ..CaptionStyle::default()
    };
    let (background, text) = (style(100).background.rgb(), style(100).text_color.rgb());
    // BGRA : les canaux de l'image sont dans l'ordre bleu, vert, rouge.
    let bgr = |[red, green, blue]: [u8; 3]| [blue, green, red, 77];
    let original = [10, 20, 30, 77];

    let paint = |percent: u8, coverage: u32| {
        let mut pixel = original;
        blend_pixel(&mut pixel, Band::of(&style(percent)), text, coverage);
        pixel
    };

    assert_eq!(paint(0, 0), original, "fond transparent : pixel inchangé");
    assert_eq!(
        paint(100, 0)[..3],
        bgr(background)[..3],
        "fond plein : la couleur choisie"
    );
    assert_eq!(
        paint(100, 255)[..3],
        bgr(text)[..3],
        "texte plein : sa couleur"
    );
    assert_eq!(
        paint(0, 255)[..3],
        bgr(text)[..3],
        "texte plein sur fond transparent"
    );
}

// US-034 (@integration) : le style des sous-titres est gardé dans `settings.json`, relu après un
// redémarrage, et un style abîmé revient à l'origine sans toucher aux autres réglages.

mod common;

use common::TempFolder;
use wouzz_lib::features::captions::domain::burn_layout::BurnLayout;
use wouzz_lib::features::settings::domain::appearance::PaletteColor;
use wouzz_lib::features::settings::domain::caption_style::{
    CaptionBackground, CaptionFont, CaptionSize, CaptionStyle,
};

// US-034-3 – Style relu après un redémarrage
#[test]
fn style_is_read_back_after_a_restart() {
    let folder = TempFolder::new();
    let chosen = CaptionStyle {
        font: CaptionFont::Georgia,
        size: CaptionSize::Large,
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

// US-034-1 – Taille Grande : texte plus haut qu'en Moyenne
#[test]
fn large_size_gives_taller_text_than_medium() {
    let (width, height) = (1920, 1080);
    let text_px = |size: CaptionSize| {
        BurnLayout::with_text_height_divisor(width, height, size.height_divisor()).text_px()
    };

    assert_eq!(text_px(CaptionSize::Medium), 54);
    assert!(text_px(CaptionSize::Large) > 54);
    assert!(text_px(CaptionSize::ExtraLarge) > text_px(CaptionSize::Large));
}

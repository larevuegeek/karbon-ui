//! Décodage d'images : GDI+ (PNG embarqué, données invalides), miniatures du décodeur
//! de fond par WIC sur un autre thread.
use super::super::imaging::DrawingEngine;
use crate::{ImageError, resources::ImageLoadOptions};

#[test]
fn decodes_embedded_png_and_rejects_invalid_data() {
    let engine = DrawingEngine::initialize().unwrap();
    let image = engine
        .decode(include_bytes!(
            "../../../../tests/fixtures/images/cover.png"
        ))
        .unwrap();
    assert_eq!((image.width, image.height), (256, 256));
    assert_eq!(image.pixels.len(), 256 * 256 * 4);
    assert!(image.pixels.as_chunks::<4>().0.iter().any(|p| p[3] == 255));
    assert!(matches!(
        engine.decode(b"not an image"),
        Err(crate::Error::Image(ImageError::Decode))
    ));
}
#[test]
fn background_decoder_can_outlive_ui_resources_and_runs_on_its_worker_thread() {
    use crate::application::Resources;
    let engine = DrawingEngine::initialize().unwrap();
    let decoder = engine.image_decoder().unwrap();
    drop(engine);
    let image = std::thread::spawn(move || {
        decoder.decode(
            include_bytes!("../../../../tests/fixtures/images/cover.png"),
            ImageLoadOptions {
                thumbnail_edge: 96,
                ..Default::default()
            },
        )
    })
    .join()
    .unwrap()
    .unwrap();
    assert_eq!((image.width, image.height), (96, 96));
    assert_eq!(image.pixels.len(), 96 * 96 * 4);
}
#[test]
fn background_thumbnails_are_premultiplied_never_enlarged_and_reject_corrupt_data() {
    use crate::application::Resources;
    let cover = include_bytes!("../../../../tests/fixtures/images/cover.png");
    let decoder = DrawingEngine::initialize()
        .unwrap()
        .image_decoder()
        .unwrap();
    let options = |edge| ImageLoadOptions {
        thumbnail_edge: edge,
        ..Default::default()
    };
    let image = decoder.decode(cover, options(512)).unwrap();
    assert_eq!((image.width, image.height), (256, 256));
    let pixels = image.pixels.as_chunks::<4>().0;
    assert!(pixels.iter().any(|p| p[3] == 0) && pixels.iter().any(|p| p[3] == 255));
    assert!(pixels.iter().all(|p| p[0].max(p[1]).max(p[2]) <= p[3]));
    // En-tête PNG valide (signature et IHDR), données illisibles ensuite.
    let mut broken = cover[..33].to_vec();
    broken.extend_from_slice(&[0x5a; 64]);
    assert!(matches!(
        decoder.decode(&broken, options(96)),
        Err(crate::Error::Image(ImageError::Decode))
    ));
}

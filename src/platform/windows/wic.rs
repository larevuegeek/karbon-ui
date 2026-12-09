//! Miniatures des images chargées en fond, par WIC : décodage et réduction parallèles,
//! là où GDI+ sérialise les threads.
use super::ffi::ComApartment;
use crate::ImageError;
use crate::resources::ImageLoadOptions;
use crate::ui::scene::Image;
use std::cell::RefCell;
use windows::Win32::Graphics::Imaging::{
    CLSID_WICImagingFactory, GUID_WICPixelFormat32bppPBGRA, IWICImagingFactory,
    WICBitmapDitherTypeNone, WICBitmapInterpolationModeHighQualityCubic,
    WICBitmapPaletteTypeMedianCut, WICDecodeMetadataCacheOnDemand,
};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};

thread_local! {
    // Fabrique gardée par thread, relâchée avant son appartement COM (ordre du tuple).
    static FACTORY: RefCell<Option<(IWICImagingFactory, ComApartment)>> =
        const { RefCell::new(None) };
}

fn platform(operation: &'static str) -> impl Fn(windows::core::Error) -> crate::Error {
    move |e| crate::Error::Platform {
        operation,
        code: e.code().0,
    }
}

/// Fabrique WIC du thread courant, créée au premier appel.
fn factory() -> crate::Result<IWICImagingFactory> {
    FACTORY.with_borrow_mut(|slot| {
        if let Some((factory, _)) = slot {
            return Ok(factory.clone());
        }
        let apartment = ComApartment::initialize()?;
        // SAFETY : COM initialisé sur ce thread ; la fabrique WIC est in-process.
        let factory: IWICImagingFactory =
            unsafe { CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER) }
                .map_err(platform("CoCreateInstance(WICImagingFactory)"))?;
        *slot = Some((factory.clone(), apartment));
        Ok(factory)
    })
}

/// Image réduite (jamais agrandie) à `options.thumbnail_edge` pixels sur son grand côté,
/// en BGRA prémultiplié comme GDI+.
pub(super) fn thumbnail(bytes: &[u8], options: ImageLoadOptions) -> crate::Result<Image> {
    // Données refusées par le décodeur : image cassée, pas erreur de plateforme.
    let decode = |_: windows::core::Error| crate::Error::from(ImageError::Decode);
    let factory = factory()?;
    // SAFETY : fabrique valide.
    let stream = unsafe { factory.CreateStream() }.map_err(platform("CreateStream"))?;
    // SAFETY : le flux lit `bytes`, qui survit à tous les objets créés ici.
    unsafe { stream.InitializeFromMemory(bytes) }.map_err(platform("InitializeFromMemory"))?;
    // SAFETY : flux valide, fournisseur nul accepté par WIC.
    let decoder = unsafe {
        factory.CreateDecoderFromStream(&stream, std::ptr::null(), WICDecodeMetadataCacheOnDemand)
    }
    .map_err(decode)?;
    // SAFETY : décodeur valide.
    let frame = unsafe { decoder.GetFrame(0) }.map_err(decode)?;
    let (mut width, mut height) = (0, 0);
    // SAFETY : image valide ; WIC écrit dans deux u32 locaux.
    unsafe { frame.GetSize(&mut width, &mut height) }.map_err(decode)?;
    options.check_dimensions(width, height)?;
    let ratio = (options.thumbnail_edge as f64 / width.max(height) as f64).min(1.);
    let target_width = (width as f64 * ratio).round().max(1.) as u32;
    let target_height = (height as f64 * ratio).round().max(1.) as u32;
    // Prémultiplié avant la réduction : les bords transparents ne bavent pas.
    // SAFETY : fabrique valide.
    let converter =
        unsafe { factory.CreateFormatConverter() }.map_err(platform("CreateFormatConverter"))?;
    // SAFETY : convertisseur et image valides, sans palette.
    unsafe {
        converter.Initialize(
            &frame,
            &GUID_WICPixelFormat32bppPBGRA,
            WICBitmapDitherTypeNone,
            None,
            0.,
            WICBitmapPaletteTypeMedianCut,
        )
    }
    .map_err(decode)?;
    // SAFETY : fabrique valide.
    let scaler = unsafe { factory.CreateBitmapScaler() }.map_err(platform("CreateBitmapScaler"))?;
    // SAFETY : réducteur et source valides, taille cible non nulle.
    unsafe {
        scaler.Initialize(
            &converter,
            target_width,
            target_height,
            WICBitmapInterpolationModeHighQualityCubic,
        )
    }
    .map_err(decode)?;
    let row = target_width as usize * 4;
    let mut pixels = vec![0; row * target_height as usize];
    // SAFETY : rectangle nul = image entière ; `pixels` contient `target_height` lignes
    // de `row` octets.
    unsafe { scaler.CopyPixels(std::ptr::null(), row as u32, &mut pixels) }.map_err(decode)?;
    Image::new(target_width, target_height, pixels)
}

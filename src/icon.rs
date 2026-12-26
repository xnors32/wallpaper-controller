/// App logo (64x64 PNG) decoded to RGBA for the native window icon.
pub fn icon_rgba() -> (Vec<u8>, u32, u32) {
    const LOGO_PNG: &[u8] = include_bytes!("../assets/icons/logo-64.png");

    let image = image::load_from_memory(LOGO_PNG).expect("embedded app logo is valid PNG");
    let rgba = image.to_rgba8();
    let (width, height) = rgba.dimensions();
    (rgba.into_raw(), width, height)
}

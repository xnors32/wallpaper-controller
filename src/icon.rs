/// Procedurally drawn 32x32 icon (sun + mountains), used by the window.
pub fn icon_rgba() -> (Vec<u8>, u32, u32) {
    const S: u32 = 32;
    let size = S as f32;
    let mut px = vec![0u8; (S * S * 4) as usize];

    for y in 0..S {
        for x in 0..S {
            let (xf, yf) = (x as f32 + 0.5, y as f32 + 0.5);

            // Rounded-square mask.
            let r = 6.0_f32;
            let cx = xf.clamp(r, size - r);
            let cy = yf.clamp(r, size - r);
            if ((xf - cx).powi(2) + (yf - cy).powi(2)).sqrt() > r {
                continue;
            }

            let t = yf / size;
            let mut c = [(40.0 + 30.0 * t) as u8, (110.0 + 40.0 * t) as u8, 220, 255];

            if ((xf - 23.0).powi(2) + (yf - 10.0).powi(2)).sqrt() <= 3.5 {
                c = [255, 255, 255, 255];
            }
            let ridge_back = 13.0 + (xf - 11.0).abs();
            let ridge_front = 18.0 + (xf - 22.0).abs();
            if yf >= ridge_front {
                c = [20, 70, 160, 255];
            } else if yf >= ridge_back {
                c = [235, 240, 250, 255];
            }

            let i = ((y * S + x) * 4) as usize;
            px[i..i + 4].copy_from_slice(&c);
        }
    }

    (px, S, S)
}

#[derive(Clone, Copy, Debug)]
pub struct Color {
    r: u8,
    g: u8,
    b: u8,
}

impl Color {
    #[inline]
    pub fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// Devuelve (r, g, b) como tupla
    #[inline]
    pub fn to_rgb(&self) -> (u8, u8, u8) {
        (self.r, self.g, self.b)
    }

    /// Getters opcionales si los quieres usar en otros sitios
    #[inline] pub fn r(&self) -> u8 { self.r }
    #[inline] pub fn g(&self) -> u8 { self.g }
    #[inline] pub fn b(&self) -> u8 { self.b }

    /// Convierte a ARGB 0xAARRGGBB (alpha fijo 255)
    #[inline]
    pub fn to_hex(&self) -> u32 {
        (255u32 << 24) | ((self.r as u32) << 16) | ((self.g as u32) << 8) | (self.b as u32)
    }

    /// (opcional) crear desde hex 0xRRGGBB
    #[allow(dead_code)]
    pub fn from_hex(hex: u32) -> Self {
        let r = ((hex >> 16) & 0xFF) as u8;
        let g = ((hex >> 8)  & 0xFF) as u8;
        let b = ( hex        & 0xFF) as u8;
        Self::new(r, g, b)
    }
}

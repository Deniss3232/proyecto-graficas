pub struct Framebuffer {
    pub width: usize,
    pub height: usize,
    pub buffer: Vec<u32>,
    current_color: u32,
}

impl Framebuffer {
    pub fn new(width: usize, height: usize) -> Self {
        let len = width.saturating_mul(height);
        Self {
            width,
            height,
            buffer: vec![0x0F121F; len], // fondo inicial
            current_color: 0xFF000000,
        }
    }

    #[inline] pub fn clear(&mut self, hex: u32) { self.current_color = hex; self.buffer.fill(hex); }
    #[inline] pub fn set_current_color(&mut self, hex: u32) { self.current_color = hex; }

    #[inline]
    pub fn point(&mut self, x: usize, y: usize) {
        if x >= self.width || y >= self.height { return; }
        let idx = y * self.width + x;
        if idx < self.buffer.len() { self.buffer[idx] = self.current_color; }
    }
}

use crate::color::Color;

#[derive(Debug, Clone)]
pub struct Material {
    pub diffuse: Color,
    pub specular: f32,
    pub albedo: [f32; 2],
    pub reflectivity: f32,
    pub transparency: f32,
    pub ior: f32,
    pub emission: f32,
}

impl Material {
    pub fn new(diffuse: Color, specular: f32, albedo: [f32; 2]) -> Self {
        Self {
            diffuse,
            specular,
            albedo,
            reflectivity: 0.0,
            transparency: 0.0,
            ior: 1.0,
            emission: 0.0,
        }
    }

    pub fn metal(c: Color) -> Self {
        Self {
            diffuse: c,
            specular: 0.9,
            albedo: [0.8, 0.2],
            reflectivity: 0.3,
            transparency: 0.0,
            ior: 1.0,
            emission: 0.0,
        }
    }

    pub fn metal_dark(c: Color) -> Self {
        Self {
            diffuse: c,
            specular: 0.6,
            albedo: [0.7, 0.3],
            reflectivity: 0.2,
            transparency: 0.0,
            ior: 1.0,
            emission: 0.0,
        }
    }

    pub fn concrete(c: Color) -> Self {
        Self {
            diffuse: c,
            specular: 0.1,
            albedo: [0.9, 0.1],
            reflectivity: 0.0,
            transparency: 0.0,
            ior: 1.0,
            emission: 0.0,
        }
    }

    pub fn glass(c: Color) -> Self {
        Self {
            diffuse: c,
            specular: 0.9,
            albedo: [0.1, 0.9],
            reflectivity: 0.05,
            transparency: 0.9,
            ior: 1.5,
            emission: 0.0,
        }
    }

    pub fn neon(c: Color) -> Self {
        Self {
            diffuse: c,
            specular: 0.8,
            albedo: [0.2, 0.8],
            reflectivity: 0.0,
            transparency: 0.2,
            ior: 1.1,
            emission: 3.0,
        }
    }

    /// 🔥 Material negro neutro (para inicializar hits vacíos)
    pub fn black() -> Self {
        Self {
            diffuse: Color::new(0, 0, 0),
            specular: 0.0,
            albedo: [1.0, 0.0],
            reflectivity: 0.0,
            transparency: 0.0,
            ior: 1.0,
            emission: 0.0,
        }
    }
}

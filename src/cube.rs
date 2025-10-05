use nalgebra_glm::Vec3;
use crate::material::Material;

#[derive(Clone)]
pub enum TextureKind {
    Solid,
    Grid { sx: f32, sy: f32, line: f32 },
    RibsV { freq: f32, duty: f32 },
    RibsH { freq: f32, duty: f32 },
    Diagonal { scale: f32 },
}

#[derive(Clone)]
pub struct Cube {
    pub center: Vec3,
    pub size: f32,
    pub mat1: Material,
    pub mat2: Material,
    pub tex: TextureKind,
}

impl Cube {
    /// 🔹 Constructor simple de cubo con un solo material
    pub fn new(center: Vec3, size: f32, mat: Material) -> Self {
        Self {
            center,
            size,
            mat1: mat.clone(),
            mat2: mat,
            tex: TextureKind::Solid,
        }
    }

    /// 🔹 Constructor extendido para cubo con dos materiales y textura
    pub fn with_tex(center: Vec3, size: f32, mat1: Material, mat2: Material, tex: TextureKind) -> Self {
        Self {
            center,
            size,
            mat1,
            mat2,
            tex,
        }
    }
}

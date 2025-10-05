use nalgebra_glm::Vec3;
use crate::material::Material;

#[derive(Debug, Clone)]
pub struct Intersect {
    pub point: Vec3,
    pub normal: Vec3,
    pub distance: f32,
    pub is_intersecting: bool,
    pub material: Material,
}

impl Intersect {
    #[inline]
    pub fn empty() -> Self {
        Self {
            point: Vec3::new(0.0, 0.0, 0.0),
            normal: Vec3::new(0.0, 0.0, 0.0),
            distance: f32::INFINITY,
            is_intersecting: false,
            material: Material::black(),
        }
    }

    #[inline]
    pub fn new(point: Vec3, normal: Vec3, distance: f32, material: Material) -> Self {
        Self {
            point,
            normal,
            distance,
            is_intersecting: true,
            material,
        }
    }
}

pub trait RayIntersect {
    fn ray_intersect(&self, ray_origin: &Vec3, ray_dir: &Vec3) -> Intersect;
}

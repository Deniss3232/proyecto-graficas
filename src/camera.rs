use nalgebra_glm::{cross, normalize, rotate_vec3, Mat3, Vec3};

pub struct Camera {
    pub eye: Vec3,
    pub center: Vec3,
    pub up: Vec3,
}

impl Camera {
    pub fn new(eye: Vec3, center: Vec3, up: Vec3) -> Self {
        Self { eye, center, up }
    }

    /// Cambia del espacio de “pantalla” al sistema de la cámara
    pub fn basis_change(&self, dir: &Vec3) -> Vec3 {
        let forward = normalize(&(self.center - self.eye)); // mira hacia el centro
        let right = normalize(&cross(&forward, &self.up));
        let up = normalize(&cross(&right, &forward));

        // Matriz 3x3 con columnas = ejes de cámara
        let m = Mat3::from_columns(&[right, up, -forward]);
        m * dir
    }

    /// Órbita de la cámara alrededor de `center` (yaw, pitch)
    pub fn orbit(&mut self, yaw: f32, pitch: f32) {
        let offset = self.eye - self.center; // vector desde el centro hacia la cámara (Vec3)

        // 1) Yaw alrededor del eje "up" (global o de la cámara)
        let after_yaw = rotate_vec3(&offset, yaw, &self.up);

        // 2) Pitch alrededor del eje "right" local
        let forward = normalize(&(-after_yaw));
        let right = normalize(&cross(&self.up, &forward));
        let rotated = rotate_vec3(&after_yaw, pitch, &right);

        // rotate_vec3 preserva la norma, así que el radio se mantiene
        self.eye = self.center + rotated;
    }
}

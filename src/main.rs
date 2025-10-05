use nalgebra_glm::{normalize, Vec3};
use std::f32::consts::PI;
use std::fs::create_dir_all;
use std::time::Instant;

/* ==== MÓDULOS ==== */
mod framebuffer;
mod ray_intersect;
mod color;
mod camera;
mod light;
mod material;
mod cube;

use framebuffer::Framebuffer;
use color::Color;
use ray_intersect::{Intersect, RayIntersect};
use camera::Camera;
use light::Light;
use material::Material;
use cube::Cube;

/* ==== SKYBOX ==== */
fn sky_color(dir: &Vec3) -> Color {
    let t = (dir.y * 0.5 + 0.5).clamp(0.0, 1.0);
    let top = Color::new(18, 32, 64);
    let bot = Color::new(7, 17, 35);
    Color::new(
        (bot.r() as f32*(1.0-t) + top.r() as f32*t) as u8,
        (bot.g() as f32*(1.0-t) + top.g() as f32*t) as u8,
        (bot.b() as f32*(1.0-t) + top.b() as f32*t) as u8,
    )
}

/* ==== REFLEXIÓN/REFRACCIÓN ==== */
fn reflect(i: &Vec3, n: &Vec3) -> Vec3 { i - 2.0 * i.dot(n) * n }

fn refract(i: &Vec3, n: &Vec3, ior: f32) -> Option<Vec3> {
    let mut cosi = (-i.dot(n)).clamp(-1.0, 1.0);
    let mut etai = 1.0;
    let mut etat = ior;
    let mut normal = *n;
    if cosi < 0.0 {
        cosi = -cosi;
        std::mem::swap(&mut etai, &mut etat);
        normal = -n;
    }
    let eta = etai / etat;
    let k = 1.0 - eta*eta*(1.0 - cosi*cosi);
    if k < 0.0 { return None; }
    Some(eta * i + (eta*cosi - k.sqrt()) * normal)
}

fn fresnel_schlick(cos_theta: f32, ior: f32) -> f32 {
    let r0 = ((1.0 - ior) / (1.0 + ior)).powi(2);
    r0 + (1.0 - r0) * (1.0 - cos_theta).powi(5)
}

/* ==== TRACER ==== */
const MAX_DEPTH: i32 = 2;

fn trace(ori: Vec3, dir: Vec3, objects: &[Cube], light: &Light, depth: i32) -> Color {
    if depth > MAX_DEPTH { return sky_color(&dir); }

    let mut hit = Intersect::empty();
    let mut z = f32::INFINITY;
    for o in objects {
        let i = o.ray_intersect(&ori, &dir);
        if i.is_intersecting && i.distance < z { z = i.distance; hit = i; }
    }
    if !hit.is_intersecting { return sky_color(&dir); }

    let p = hit.point;
    let n = hit.normal;
    let m = hit.material;

    // luz directa
    let ldir = normalize(&(light.position - p));
    let diff = n.dot(&ldir).max(0.0);
    let mut col = Color::new(
        (m.diffuse.r() as f32 * (0.15 + 0.85 * diff)).min(255.0) as u8,
        (m.diffuse.g() as f32 * (0.15 + 0.85 * diff)).min(255.0) as u8,
        (m.diffuse.b() as f32 * (0.15 + 0.85 * diff)).min(255.0) as u8
    );

    // emisión (neón)
    if m.emission > 0.0 {
        let add = |c: u8| ((c as f32 + m.emission * 80.0).clamp(0.0, 255.0)) as u8;
        col = Color::new(add(col.r()), add(col.g()), add(col.b()));
    }

    // reflexión
    if m.reflectivity > 0.01 {
        let rdir = normalize(&reflect(&dir, &n));
        let rcol = trace(p + n * 1e-3, rdir, objects, light, depth + 1);
        let blend = m.reflectivity;
        col = Color::new(
            ((col.r() as f32*(1.0-blend) + rcol.r() as f32*blend) as u8),
            ((col.g() as f32*(1.0-blend) + rcol.g() as f32*blend) as u8),
            ((col.b() as f32*(1.0-blend) + rcol.b() as f32*blend) as u8),
        );
    }

    // refracción
    if m.transparency > 0.01 {
        if let Some(tdir) = refract(&dir, &n, m.ior) {
            let tdir = normalize(&tdir);
            let cos_theta = (-dir).dot(&n).abs();
            let kr = fresnel_schlick(cos_theta, m.ior);
            let tcol = trace(p - n * 1e-3, tdir, objects, light, depth + 1);
            let tr = m.transparency * (1.0 - kr);
            col = Color::new(
                ((col.r() as f32*(1.0-tr) + tcol.r() as f32*tr) as u8),
                ((col.g() as f32*(1.0-tr) + tcol.g() as f32*tr) as u8),
                ((col.b() as f32*(1.0-tr) + tcol.b() as f32*tr) as u8),
            );
        }
    }

    col
}

/* ==== ESCENA ==== */
fn build_scene() -> Vec<Cube> {
    let mut vox = Vec::<Cube>::new();

    let concrete = Material::concrete(Color::new(60, 60, 70));
    let glass = Material::glass(Color::new(100, 180, 220));
    let mirror = Material::mirror(Color::new(200, 200, 220));
    let neon = Material::neon(Color::new(0, 200, 255));
    let metal = Material::metal(Color::new(180, 180, 190));

    // piso cuadriculado
    for x in -10..10 {
        for z in -10..10 {
            let mat = if (x+z) % 2 == 0 { concrete } else { neon };
            vox.push(Cube::new(Vec3::new(x as f32, -1.0, z as f32), 0.95, mat));
        }
    }

    // muros
    for i in -10..10 {
        vox.push(Cube::new(Vec3::new(i as f32, 0.0, -10.0), 1.0, metal));
        vox.push(Cube::new(Vec3::new(i as f32, 0.0, 10.0), 1.0, metal));
        vox.push(Cube::new(Vec3::new(-10.0, 0.0, i as f32), 1.0, metal));
        vox.push(Cube::new(Vec3::new(10.0, 0.0, i as f32), 1.0, metal));
    }

    // pilar espejo
    for y in 0..6 {
        vox.push(Cube::new(Vec3::new(0.0, y as f32, 0.0), 0.9, mirror));
    }

    // arco vidrio
    for y in 0..5 {
        vox.push(Cube::new(Vec3::new(3.0, y as f32, 0.0), 0.9, glass));
    }

    // ribete neón
    for i in -4..5 {
        vox.push(Cube::new(Vec3::new(i as f32, 2.0, -5.0), 0.5, neon));
    }

    vox
}

/* ==== SAVE BMP ==== */
fn save_bmp(path: &str, fb: &Framebuffer) {
    use std::fs::File;
    use std::io::{Write, Seek, SeekFrom};

    let w = fb.width as u32;
    let h = fb.height as u32;
    let bytes = (w * 4) as usize * h as usize;
    let file_size = 14 + 40 + bytes;

    let mut f = File::create(path).unwrap();
    f.write_all(&[0x42, 0x4D]).unwrap();
    f.write_all(&(file_size as u32).to_le_bytes()).unwrap();
    f.write_all(&[0u8; 4]).unwrap();
    f.write_all(&(54u32).to_le_bytes()).unwrap();
    f.write_all(&40u32.to_le_bytes()).unwrap();
    f.write_all(&(w as i32).to_le_bytes()).unwrap();
    f.write_all(&(h as i32).to_le_bytes()).unwrap();
    f.write_all(&1u16.to_le_bytes()).unwrap();
    f.write_all(&32u16.to_le_bytes()).unwrap();
    f.write_all(&0u32.to_le_bytes()).unwrap();
    f.write_all(&(bytes as u32).to_le_bytes()).unwrap();
    f.write_all(&[0u8; 16]).unwrap();

    for y in (0..fb.height).rev() {
        let base = y * fb.width;
        for x in 0..fb.width {
            let argb = fb.buffer[base + x];
            let a = ((argb >> 24) & 0xFF) as u8;
            let r = ((argb >> 16) & 0xFF) as u8;
            let g = ((argb >> 8)  & 0xFF) as u8;
            let b = ( argb        & 0xFF) as u8;
            f.write_all(&[b, g, r, a]).unwrap();
        }
    }
    f.flush().unwrap();
    f.seek(SeekFrom::Start(file_size as u64)).unwrap();
}

/* ==== RENDER ==== */
fn render_image(width: usize, height: usize, cam_eye: Vec3, cam_center: Vec3, objects: &[Cube]) -> Framebuffer {
    let mut framebuffer = Framebuffer::new(width, height);
    let camera = Camera::new(cam_eye, cam_center, Vec3::new(0.0, 1.0, 0.0));
    let light = Light::new(Vec3::new(0.0, 4.0, 5.0), Color::new(255,255,255), 1.0);

    let w = width as f32;
    let h = height as f32;
    let aspect = w / h;
    let fov = PI / 3.0;
    let scale = (fov * 0.5).tan();

    for y in 0..height {
        let sy = (-(2.0 * y as f32) / h + 1.0) * scale;
        for x in 0..width {
            let sx = ((2.0 * x as f32) / w - 1.0) * aspect * scale;
            let dir = normalize(&Vec3::new(sx, sy, -1.0));
            let dir_cam = camera.basis_change(&dir);
            let col = trace(camera.eye, dir_cam, objects, &light, 0);
            framebuffer.set_current_color(col.to_hex());
            framebuffer.point(x, y);
        }
    }
    framebuffer
}

/* ==== MAIN ==== */
fn main() {
    let width = 480;
    let height = 270;
    let _ = create_dir_all("renders");

    let t0 = Instant::now();
    let objects = build_scene();
    println!("Voxels: {}", objects.len());

    let n_views = 60;
    let radius = 8.0;
    let center = Vec3::new(0.0, 0.0, 0.0);

    for i in 0..n_views {
        let t = i as f32 / n_views as f32;
        let ang = t * 2.0 * PI;
        let r = radius + (t*2.0*PI).sin() * 2.0;
        let eye = Vec3::new(ang.cos()*r, 3.0, ang.sin()*r);

        let fb = render_image(width, height, eye, center, &objects);
        let path = format!("renders/view_{:03}.bmp", i);
        save_bmp(&path, &fb);
        println!("→ guardado {}", path);
    }

    println!("Listo en {:?}", t0.elapsed());
}

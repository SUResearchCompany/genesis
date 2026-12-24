// Head-to-Head CPU Benchmark: 1,000,000-Particle SoA + 3D Cayley Rotor Update (100 steps)
// Implementation: Hand-written Rust (idiomatic safe SoA with slice bounds hoisting)

use std::time::Instant;

#[derive(Clone, Copy)]
struct Vec3 {
    x: f32,
    y: f32,
    z: f32,
}

#[derive(Clone, Copy)]
struct Rotor3 {
    wx: f32,
    wy: f32,
    wz: f32,
}

#[inline(always)]
fn rotate(r: Rotor3, v: Vec3) -> Vec3 {
    let w2 = r.wx * r.wx + r.wy * r.wy + r.wz * r.wz;
    let s = 2.0f32 / (1.0f32 + w2);
    let tx = r.wy * v.z - r.wz * v.y;
    let ty = r.wz * v.x - r.wx * v.z;
    let tz = r.wx * v.y - r.wy * v.x;
    let ux = r.wy * tz - r.wz * ty;
    let uy = r.wz * tx - r.wx * tz;
    let uz = r.wx * ty - r.wy * tx;
    Vec3 {
        x: v.x + s * (tx + ux),
        y: v.y + s * (ty + uy),
        z: v.z + s * (tz + uz),
    }
}

struct Bodies3D {
    px: Vec<f32>,
    py: Vec<f32>,
    pz: Vec<f32>,
    vx: Vec<f32>,
    vy: Vec<f32>,
    vz: Vec<f32>,
    wx: Vec<f32>,
    wy: Vec<f32>,
    wz: Vec<f32>,
}

impl Bodies3D {
    fn new(n: usize) -> Self {
        Self {
            px: vec![0.0; n],
            py: vec![0.0; n],
            pz: vec![0.0; n],
            vx: vec![0.0; n],
            vy: vec![0.0; n],
            vz: vec![0.0; n],
            wx: vec![0.0; n],
            wy: vec![0.0; n],
            wz: vec![0.0; n],
        }
    }
}

fn init_bodies(b: &mut Bodies3D, n: usize) {
    let px = &mut b.px[..n];
    let py = &mut b.py[..n];
    let pz = &mut b.pz[..n];
    let vx = &mut b.vx[..n];
    let vy = &mut b.vy[..n];
    let vz = &mut b.vz[..n];
    let wx = &mut b.wx[..n];
    let wy = &mut b.wy[..n];
    let wz = &mut b.wz[..n];
    for i in 0..n {
        let fi = i as f32;
        px[i] = fi * 0.001;
        py[i] = -fi * 0.0005;
        pz[i] = ((i % 97) as f32) * 0.01;
        vx[i] = 1.25;
        vy[i] = -0.75;
        vz[i] = 0.5;
        wx[i] = 0.15;
        wy[i] = -0.25;
        wz[i] = 0.1;
    }
}

fn step_bodies(b: &mut Bodies3D, dt: f32, n: usize) {
    let px = &mut b.px[..n];
    let py = &mut b.py[..n];
    let pz = &mut b.pz[..n];
    let vx = &mut b.vx[..n];
    let vy = &mut b.vy[..n];
    let vz = &mut b.vz[..n];
    let wx = &b.wx[..n];
    let wy = &b.wy[..n];
    let wz = &b.wz[..n];
    for i in 0..n {
        let r = Rotor3 {
            wx: wx[i] * dt,
            wy: wy[i] * dt,
            wz: wz[i] * dt,
        };
        let v = Vec3 {
            x: vx[i],
            y: vy[i],
            z: vz[i],
        };
        let vr = rotate(r, v);
        vx[i] = vr.x;
        vy[i] = vr.y;
        vz[i] = vr.z;
        px[i] += vr.x * dt;
        py[i] += vr.y * dt;
        pz[i] += vr.z * dt;
    }
}

fn checksum(b: &Bodies3D, n: usize) -> f64 {
    let mut acc: f64 = 0.0;
    for i in 0..n {
        acc += (b.px[i] as f64)
            + (b.py[i] as f64)
            + (b.pz[i] as f64)
            + (b.vx[i] as f64)
            + (b.vy[i] as f64)
            + (b.vz[i] as f64);
    }
    acc
}

fn main() {
    let n: usize = 1_000_000;
    let steps: usize = 100;
    let dt: f32 = 0.016;

    let mut b = Bodies3D::new(n);
    init_bodies(&mut b, n);

    // Warmup
    step_bodies(&mut b, dt, n);

    let t0 = Instant::now();
    for _ in 0..steps {
        step_bodies(&mut b, dt, n);
    }
    let elapsed_ms = t0.elapsed().as_secs_f64() * 1000.0;

    let mps = ((n as f64) * (steps as f64) / 1_000_000.0) / (elapsed_ms / 1000.0);
    let cs = checksum(&b, n);

    println!("LANG=Rust");
    println!("ELAPSED_MS={:.6}", elapsed_ms);
    println!("M_PARTICLES_SEC={:.6}", mps);
    println!("CHECKSUM={:.6}", cs);
}

// Head-to-Head CPU Benchmark: 1,000,000-Particle SoA + 3D Cayley Rotor Update (100 steps)
// Implementation: Hand-written C++17 (64-byte aligned SoA + __restrict)

#include <chrono>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>

#if defined(_MSC_VER)
#define RESTRICT __restrict
#define FORCEINLINE __forceinline
#include <malloc.h>
static inline float* alloc_aligned_f32(size_t n) {
    float* p = static_cast<float*>(_aligned_malloc(n * sizeof(float), 64));
    std::memset(p, 0, n * sizeof(float));
    return p;
}
static inline void free_aligned_f32(float* p) { _aligned_free(p); }
#else
#define RESTRICT __restrict__
#define FORCEINLINE inline __attribute__((always_inline))
static inline float* alloc_aligned_f32(size_t n) {
    void* p = nullptr;
    if (posix_memalign(&p, 64, n * sizeof(float)) != 0) std::exit(1);
    std::memset(p, 0, n * sizeof(float));
    return static_cast<float*>(p);
}
static inline void free_aligned_f32(float* p) { std::free(p); }
#endif

struct Vec3 { float x, y, z; };
struct Rotor3 { float wx, wy, wz; };

static FORCEINLINE Vec3 rotate(Rotor3 r, Vec3 v) {
    float w2 = r.wx * r.wx + r.wy * r.wy + r.wz * r.wz;
    float s = 2.0f / (1.0f + w2);
    float tx = r.wy * v.z - r.wz * v.y;
    float ty = r.wz * v.x - r.wx * v.z;
    float tz = r.wx * v.y - r.wy * v.x;
    float ux = r.wy * tz - r.wz * ty;
    float uy = r.wz * tx - r.wx * tz;
    float uz = r.wx * ty - r.wy * tx;
    return Vec3{v.x + s * (tx + ux), v.y + s * (ty + uy), v.z + s * (tz + uz)};
}

struct Bodies3D {
    float* RESTRICT px;
    float* RESTRICT py;
    float* RESTRICT pz;
    float* RESTRICT vx;
    float* RESTRICT vy;
    float* RESTRICT vz;
    float* RESTRICT wx;
    float* RESTRICT wy;
    float* RESTRICT wz;
    int32_t len;

    explicit Bodies3D(int32_t n) : len(n) {
        size_t cnt = static_cast<size_t>(n);
        px = alloc_aligned_f32(cnt);
        py = alloc_aligned_f32(cnt);
        pz = alloc_aligned_f32(cnt);
        vx = alloc_aligned_f32(cnt);
        vy = alloc_aligned_f32(cnt);
        vz = alloc_aligned_f32(cnt);
        wx = alloc_aligned_f32(cnt);
        wy = alloc_aligned_f32(cnt);
        wz = alloc_aligned_f32(cnt);
    }

    ~Bodies3D() {
        free_aligned_f32(px); free_aligned_f32(py); free_aligned_f32(pz);
        free_aligned_f32(vx); free_aligned_f32(vy); free_aligned_f32(vz);
        free_aligned_f32(wx); free_aligned_f32(wy); free_aligned_f32(wz);
    }
};

static void init_bodies(Bodies3D& b, int32_t n) {
    float* RESTRICT px = b.px; float* RESTRICT py = b.py; float* RESTRICT pz = b.pz;
    float* RESTRICT vx = b.vx; float* RESTRICT vy = b.vy; float* RESTRICT vz = b.vz;
    float* RESTRICT wx = b.wx; float* RESTRICT wy = b.wy; float* RESTRICT wz = b.wz;
    for (int32_t i = 0; i < n; ++i) {
        float fi = static_cast<float>(i);
        px[i] = fi * 0.001f;
        py[i] = -fi * 0.0005f;
        pz[i] = static_cast<float>(i % 97) * 0.01f;
        vx[i] = 1.25f;
        vy[i] = -0.75f;
        vz[i] = 0.5f;
        wx[i] = 0.15f;
        wy[i] = -0.25f;
        wz[i] = 0.1f;
    }
}

static void step_bodies(Bodies3D& b, float dt, int32_t n) {
    float* RESTRICT px = b.px; float* RESTRICT py = b.py; float* RESTRICT pz = b.pz;
    float* RESTRICT vx = b.vx; float* RESTRICT vy = b.vy; float* RESTRICT vz = b.vz;
    const float* RESTRICT wx = b.wx; const float* RESTRICT wy = b.wy; const float* RESTRICT wz = b.wz;
    for (int32_t i = 0; i < n; ++i) {
        Rotor3 r{wx[i] * dt, wy[i] * dt, wz[i] * dt};
        Vec3 v{vx[i], vy[i], vz[i]};
        Vec3 vr = rotate(r, v);
        vx[i] = vr.x;
        vy[i] = vr.y;
        vz[i] = vr.z;
        px[i] = px[i] + vr.x * dt;
        py[i] = py[i] + vr.y * dt;
        pz[i] = pz[i] + vr.z * dt;
    }
}

static double checksum(const Bodies3D& b, int32_t n) {
    double acc = 0.0;
    for (int32_t i = 0; i < n; ++i) {
        acc += static_cast<double>(b.px[i]) + static_cast<double>(b.py[i]) + static_cast<double>(b.pz[i])
             + static_cast<double>(b.vx[i]) + static_cast<double>(b.vy[i]) + static_cast<double>(b.vz[i]);
    }
    return acc;
}

int main() {
    const int32_t n = 1000000;
    const int32_t steps = 100;
    const float dt = 0.016f;

    Bodies3D b(n);
    init_bodies(b, n);

    // Warmup
    step_bodies(b, dt, n);

    auto t0 = std::chrono::steady_clock::now();
    for (int32_t s = 0; s < steps; ++s) {
        step_bodies(b, dt, n);
    }
    auto t1 = std::chrono::steady_clock::now();

    double elapsed_ms = std::chrono::duration<double, std::milli>(t1 - t0).count();
    double mps = (static_cast<double>(n) * static_cast<double>(steps) / 1000000.0) / (elapsed_ms / 1000.0);
    double cs = checksum(b, n);

    std::printf("LANG=C++17\n");
    std::printf("ELAPSED_MS=%.6f\n", elapsed_ms);
    std::printf("M_PARTICLES_SEC=%.6f\n", mps);
    std::printf("CHECKSUM=%.6f\n", cs);
    return 0;
}

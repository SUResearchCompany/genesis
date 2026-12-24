use genesis::{check_source, compile_to_c, compile_to_cuda, compile_to_ir};
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static TEST_COUNTER: AtomicUsize = AtomicUsize::new(0);

fn genesis_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_genesis"))
}

fn run_genesis_source(source: &str, release: bool) -> (i32, String, String) {
    let id = TEST_COUNTER.fetch_add(1, Ordering::SeqCst);
    let temp_dir = std::env::temp_dir().join(format!(
        "genesis_itest_{}_{}",
        std::process::id(),
        id
    ));
    fs::create_dir_all(&temp_dir).expect("create temp dir");
    let src_path = temp_dir.join("test.gen");
    fs::write(&src_path, source).expect("write test.gen");

    let mut cmd = Command::new(genesis_bin());
    cmd.arg("run").arg(&src_path);
    if release {
        cmd.arg("--release");
    }
    let output = cmd.output().expect("invoke genesis run");
    let _ = fs::remove_dir_all(&temp_dir);

    let code = output.status.code().unwrap_or(-1);
    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    (code, stdout, stderr)
}

// ============================================================
// 1. Lexer & Parser Tests
// ============================================================

#[test]
fn test_lex_numeric_underscores_and_ranges() {
    let src = r#"
fn main()
  let n: i32 = 1_000_000
  let eps: f32 = 1.5e-3
  var sum: i32 = 0
  for i in 0..10 do
    sum = sum + i
  end
  assert n == 1000000 and eps > 0.0 and sum == 45
end
"#;
    assert!(check_source(src).is_ok());
}

#[test]
fn test_lex_rejects_bang_unary() {
    let src = r#"
fn main()
  let b = !true
end
"#;
    let err = check_source(src).unwrap_err().to_string();
    assert!(err.contains("not"), "expected hint to use 'not', got: {}", err);
}

#[test]
fn test_parse_syntax_error_reports_line_col() {
    let src = r#"
fn main()
  if true
    println("missing then")
  end
end
"#;
    let err = check_source(src).unwrap_err().to_string();
    assert!(err.contains("Parse error"), "got: {}", err);
    assert!(err.contains("'then'"), "got: {}", err);
}

// ============================================================
// 2. Static Safety: Immutability, `mut`, Contracts, Arena Escape
// ============================================================

#[test]
fn test_sema_rejects_immutable_let_reassignment() {
    let src = r#"
fn main()
  let x = 10
  x = 20
end
"#;
    let err = check_source(src).unwrap_err().to_string();
    assert!(
        err.contains("immutable"),
        "expected immutability error, got: {}",
        err
    );
}

#[test]
fn test_sema_rejects_immutable_struct_field_mutation() {
    let src = r#"
struct Vec3
  x: f32
  y: f32
  z: f32
end

fn main()
  let v = Vec3(1.0, 2.0, 3.0)
  v.x = 5.0
end
"#;
    let err = check_source(src).unwrap_err().to_string();
    assert!(
        err.contains("immutable"),
        "expected immutable struct field error, got: {}",
        err
    );
}

#[test]
fn test_sema_rejects_mutating_non_mut_soa_param() {
    let src = r#"
soa Particles
  px: f32
end

fn bad_write(p: Particles)
  p.px[0] = 42.0
end
"#;
    let err = check_source(src).unwrap_err().to_string();
    assert!(
        err.contains("mut Particles"),
        "expected mut SoA param error, got: {}",
        err
    );
}

#[test]
fn test_sema_rejects_passing_immutable_soa_to_mut_kernel() {
    let src = r#"
soa Particles
  px: f32
end

kernel update(p: mut Particles, n: i32)
  for i in 0..n do
    p.px[i] = 1.0
  end
end

fn readonly_caller(p: Particles)
  update(p, p.len)
end
"#;
    let err = check_source(src).unwrap_err().to_string();
    assert!(
        err.contains("immutable SoA"),
        "expected immutable SoA forwarding error, got: {}",
        err
    );
}

#[test]
fn test_sema_rejects_direct_arena_escape_via_return() {
    let src = r#"
soa Particles
  px: f32
end

fn leak_particles() -> Particles
  arena frame
    let p = Particles.alloc(frame, 100)
    return p
  end
end
"#;
    let err = check_source(src).unwrap_err().to_string();
    assert!(
        err.contains("Arena escape error"),
        "expected Arena escape error, got: {}",
        err
    );
}

#[test]
fn test_sema_rejects_aliased_arena_escape_via_return() {
    let src = r#"
soa Particles
  px: f32
end

fn leak_alias() -> Particles
  arena frame
    let p = Particles.alloc(frame, 100)
    let alias = p
    return alias
  end
end
"#;
    let err = check_source(src).unwrap_err().to_string();
    assert!(
        err.contains("Arena escape error"),
        "expected Arena escape error for aliased handle, got: {}",
        err
    );
}

#[test]
fn test_sema_rejects_nested_arena_escape_to_outer_var() {
    let src = r#"
soa Particles
  px: f32
end

fn main()
  arena outer
    var handle = Particles.alloc(outer, 10)
    arena inner
      let temp = Particles.alloc(inner, 20)
      handle = temp
    end
  end
end
"#;
    let err = check_source(src).unwrap_err().to_string();
    assert!(
        err.contains("Arena escape error"),
        "expected nested Arena escape error, got: {}",
        err
    );
}

#[test]
fn test_sema_rejects_undeclared_arena() {
    let src = r#"
soa Particles
  px: f32
end

fn main()
  let p = Particles.alloc(missing_arena, 10)
end
"#;
    let err = check_source(src).unwrap_err().to_string();
    assert!(
        err.contains("unknown arena"),
        "expected unknown arena error, got: {}",
        err
    );
}

#[test]
fn test_sema_rejects_non_bool_contract() {
    let src = r#"
fn bad(n: i32) -> i32
  requires n + 1
  return n
end
"#;
    let err = check_source(src).unwrap_err().to_string();
    assert!(
        err.contains("'requires' contract must have type 'bool'"),
        "got: {}",
        err
    );
}

#[test]
fn test_sema_rejects_non_void_kernel() {
    let src = r#"
kernel bad_k(n: i32) -> i32
  return n
end
"#;
    let err = check_source(src).unwrap_err().to_string();
    assert!(err.contains("must return 'void'"), "got: {}", err);
}

#[test]
fn test_sema_rejects_soa_len_assignment() {
    let src = r#"
soa Particles
  px: f32
end

fn main()
  arena frame
    let p = Particles.alloc(frame, 10)
    p.len = 20
  end
end
"#;
    let err = check_source(src).unwrap_err().to_string();
    assert!(err.contains("read-only"), "got: {}", err);
}

// ============================================================
// 3. Canonical SSA IR & Optimizer Tests
// ============================================================

#[test]
fn test_ir_constant_folding_algebraic_cse_and_dce() {
    let src = r#"
fn compute(x: i32, y: i32) -> i32
  let dead = (10 + 20) * 3
  let c = 2 + 3 * 4
  let a = x + 0
  let b = a * 1
  let dbl = b * 2
  let cse1 = (x + y)
  let cse2 = (y + x)
  if true then
    return dbl + cse1 + cse2 + c
  else
    return 999
  end
end
"#;
    let ir_unopt = compile_to_ir(src, false).expect("unopt ir");
    let ir_opt = compile_to_ir(src, true).expect("opt ir");

    let unopt_insts: usize = ir_unopt.functions[0]
        .blocks
        .iter()
        .map(|b| b.instructions.len())
        .sum();
    let opt_insts: usize = ir_opt.functions[0]
        .blocks
        .iter()
        .map(|b| b.instructions.len())
        .sum();
    let opt_text = format!("{}", ir_opt);

    assert!(
        opt_insts < unopt_insts,
        "optimizer should reduce instruction count ({} -> {})\n{}",
        unopt_insts,
        opt_insts,
        opt_text
    );
    let stats = ir_opt.opt_stats.expect("opt stats");
    assert!(stats.folded > 0, "expected constant folding");
    assert!(stats.algebraic > 0, "expected algebraic simplification");
    assert!(stats.cse_eliminated > 0, "expected local CSE");
    assert!(stats.dce_removed > 0, "expected dead code elimination");
    assert!(stats.cfg_simplified > 0, "expected constant branch elimination");
    assert!(
        !opt_text.contains("999"),
        "unreachable else branch (999) should be eliminated:\n{}",
        opt_text
    );
    assert!(
        opt_text.contains("const.i32 14"),
        "2 + 3 * 4 should fold to 14:\n{}",
        opt_text
    );
    assert!(
        !opt_text.contains("imul"),
        "x * 1 and b * 2 should both be simplified away (no imul left):\n{}",
        opt_text
    );
}

#[test]
fn test_ir_emits_phi_nodes_for_loops() {
    let src = r#"
fn sum_to(n: i32) -> i32
  var acc = 0
  for i in 0..n do
    acc = acc + i
  end
  return acc
end
"#;
    let ir_opt = compile_to_ir(src, true).expect("opt ir");
    let text = format!("{}", ir_opt);
    assert!(text.contains("= phi i32"), "expected SSA phi nodes:\n{}", text);
}

// ============================================================
// 4. CUDA GPU Codegen Tests
// ============================================================

#[test]
fn test_cuda_emission_coalesced_kernel_and_launcher() {
    let src = fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/nbody_kernel.gen"),
    )
    .expect("read nbody_kernel.gen");
    let cu = compile_to_cuda(&src).expect("emit cuda");
    assert!(cu.contains("struct Bodies {"), "missing SoA struct");
    assert!(cu.contains("float* __restrict__ x;"), "missing __restrict__");
    assert!(
        cu.contains("__global__ void nbody_gravity_kernel("),
        "missing __global__ gravity kernel"
    );
    assert!(
        cu.contains("__global__ void nbody_integrate_kernel("),
        "missing __global__ integrate kernel"
    );
    assert!(
        cu.contains("blockIdx.x * blockDim.x + threadIdx.x"),
        "missing CUDA thread index calculation"
    );
    assert!(
        cu.contains("launch_nbody_gravity("),
        "missing host launcher"
    );
    assert!(
        cu.contains("nbody_gravity_kernel<<<_gen_blocks, _gen_threads"),
        "missing CUDA launch syntax"
    );
}

#[test]
fn test_c17_emission_contains_restrict_and_arena() {
    let src = fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/particles_soa.gen"),
    )
    .expect("read particles_soa.gen");
    let c = compile_to_c(&src, true).expect("emit c");
    assert!(c.contains("GEN_RESTRICT"));
    assert!(c.contains("GenArena"));
    assert!(c.contains("gen_arena_destroy"));
    assert!(c.contains("_soa_p_px"));
}

// ============================================================
// 5. End-to-End Native Binary Compilation & Execution Tests
// ============================================================

#[test]
fn test_e2e_native_execution_all_core_features() {
    let src = r#"
struct Vec2
  x: f32
  y: f32
  invariant x >= 0.0 and y >= 0.0
end

soa Items
  val: i32
  weight: f32
end

fn scale_vec(v: mut Vec2, factor: f32)
  requires factor > 0.0
  v.x = v.x * factor
  v.y = v.y * factor
end

kernel fill_and_double(it: mut Items, n: i32)
  requires n >= 0 and n <= it.len
  for i in 0..n do
    it.val[i] = i * 2
    it.weight[i] = (i as f32) * 0.5
  end
end

fn classify(x: i32) -> i32
  ensures result >= 0 and result <= 2
  if x < 0 then
    return 0
  elsif x == 0 then
    return 1
  else
    return 2
  end
end

fn main() -> i32
  var v = Vec2(2.0, 3.0)
  scale_vec(v, 4.0)

  var loop_sum = 0
  var k = 0
  while k < 10 do
    k = k + 1
    if k == 3 then
      continue
    end
    if k == 7 then
      break
    end
    loop_sum = loop_sum + k
  end

  var soa_sum = 0
  arena scratch
    let items = Items.alloc(scratch, 5)
    fill_and_double(items, items.len)
    for i in 0..items.len do
      soa_sum = soa_sum + items.val[i]
    end
  end

  println("vx=", v.x as i32, " vy=", v.y as i32)
  println("loop_sum=", loop_sum)
  println("soa_sum=", soa_sum)
  println("cls=", classify(-5), ",", classify(0), ",", classify(9))
  return 0
end
"#;
    let (code, stdout, stderr) = run_genesis_source(src, false);
    assert_eq!(code, 0, "stderr: {}", stderr);
    assert!(stdout.contains("vx=8 vy=12"), "stdout: {}", stdout);
    // k = 1, 2, (skip 3), 4, 5, 6, (break at 7) => 1+2+4+5+6 = 18
    assert!(stdout.contains("loop_sum=18"), "stdout: {}", stdout);
    // 0 + 2 + 4 + 6 + 8 = 20
    assert!(stdout.contains("soa_sum=20"), "stdout: {}", stdout);
    assert!(stdout.contains("cls=0,1,2"), "stdout: {}", stdout);
}

#[test]
fn test_e2e_contracts_enforced_in_debug_and_elided_in_release() {
    let src = r#"
fn safe_div(a: i32, b: i32) -> i32
  requires b > 0
  return a / b
end

fn main()
  let r = safe_div(10, -2)
  println("r=", r)
end
"#;
    // Debug mode: must fail with requires violation!
    let (dbg_code, _, dbg_err) = run_genesis_source(src, false);
    assert_ne!(dbg_code, 0, "debug build must abort on requires failure");
    assert!(
        dbg_err.contains("[Genesis requires failed]"),
        "expected requires failure diagnostic, got: {}",
        dbg_err
    );

    // Release mode: contract elided, runs cleanly!
    let (rel_code, rel_out, rel_err) = run_genesis_source(src, true);
    assert_eq!(rel_code, 0, "stderr: {}", rel_err);
    assert!(rel_out.contains("r=-5"), "stdout: {}", rel_out);
}

#[test]
fn test_e2e_ensures_contract_catches_bug() {
    let src = r#"
fn broken_abs(x: i32) -> i32
  ensures result >= 0
  return x
end

fn main()
  println(broken_abs(-42))
end
"#;
    let (code, _, stderr) = run_genesis_source(src, false);
    assert_ne!(code, 0);
    assert!(
        stderr.contains("[Genesis ensures failed]"),
        "expected ensures failure, got: {}",
        stderr
    );
}

#[test]
fn test_e2e_soa_bounds_check_in_debug() {
    let src = r#"
soa Buf
  x: i32
end

fn main()
  arena a
    let b = Buf.alloc(a, 4)
    b.x[4] = 99
  end
end
"#;
    let (code, _, stderr) = run_genesis_source(src, false);
    assert_ne!(code, 0);
    assert!(
        stderr.contains("[Genesis bounds check failed]"),
        "expected bounds failure, got: {}",
        stderr
    );
}

#[test]
fn test_e2e_fib_example_exact_outputs() {
    let src = fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fib_bench.gen"),
    )
    .expect("read fib_bench.gen");
    let (code, stdout, stderr) = run_genesis_source(&src, true);
    assert_eq!(code, 0, "stderr: {}", stderr);
    assert!(stdout.contains("14930352"), "stdout: {}", stdout);
    assert!(stdout.contains("23416728348467685"), "stdout: {}", stdout);
}

#[test]
fn test_e2e_invariant_contract_catches_violation() {
    let src = r#"
struct Positive
  v: i32
  invariant v > 0
end

fn main()
  let p = Positive(-1)
  println(p.v)
end
"#;
    let (code, _, stderr) = run_genesis_source(src, false);
    assert_ne!(code, 0);
    assert!(
        stderr.contains("[Genesis invariant failed]"),
        "expected invariant failure, got: {}",
        stderr
    );
}

#[test]
fn test_cli_build_emit_c_and_emit_cuda_to_files() {
    let id = TEST_COUNTER.fetch_add(1, Ordering::SeqCst);
    let temp_dir = std::env::temp_dir().join(format!(
        "genesis_cli_test_{}_{}",
        std::process::id(),
        id
    ));
    fs::create_dir_all(&temp_dir).expect("create temp dir");
    let example = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/nbody_kernel.gen");
    let c_out = temp_dir.join("nbody.c");
    let cu_out = temp_dir.join("nbody.cu");
    let exe_out = temp_dir.join(if cfg!(windows) { "nbody.exe" } else { "nbody" });

    let st_c = Command::new(genesis_bin())
        .args(["emit-c", example.to_str().unwrap(), "-o", c_out.to_str().unwrap(), "--release"])
        .status()
        .expect("emit-c");
    assert!(st_c.success());
    assert!(fs::read_to_string(&c_out).unwrap().contains("GEN_RESTRICT"));

    let st_cu = Command::new(genesis_bin())
        .args(["emit-cuda", example.to_str().unwrap(), "-o", cu_out.to_str().unwrap()])
        .status()
        .expect("emit-cuda");
    assert!(st_cu.success());
    assert!(fs::read_to_string(&cu_out).unwrap().contains("__global__ void nbody_gravity_kernel"));

    let st_build = Command::new(genesis_bin())
        .args(["build", example.to_str().unwrap(), "-o", exe_out.to_str().unwrap(), "--release"])
        .status()
        .expect("build");
    assert!(st_build.success());
    assert!(exe_out.exists());

    let run_out = Command::new(&exe_out).output().expect("run built exe");
    assert!(run_out.status.success());
    let stdout = String::from_utf8_lossy(&run_out.stdout);
    assert!(stdout.contains("3D Gravitational N-Body"), "stdout: {}", stdout);
    assert!(stdout.contains("M interactions/sec"), "stdout: {}", stdout);

    let _ = fs::remove_dir_all(&temp_dir);
}

#[test]
fn test_e2e_particles_example_runs_and_reports_throughput() {
    let example = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/particles_soa.gen");
    let out = Command::new(genesis_bin())
        .args(["run", example.to_str().unwrap(), "--release"])
        .output()
        .expect("run particles_soa.gen");
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("Particles:   1000000"), "stdout: {}", stdout);
    assert!(stdout.contains("M particles/sec"), "stdout: {}", stdout);
}

// ============================================================
// 6. Genesis v0.2 Feature Tests (vec3, ball3, rotor3, fast math, settle, topk_select)
// ============================================================

#[test]
fn test_v02_sema_rejects_ball3_direct_field_mutation() {
    let src = r#"
fn main()
  var b = ball3(0.5, 0.5, 0.0)
  b.x = 5.0
end
"#;
    let err = check_source(src).unwrap_err().to_string();
    assert!(
        err.contains("unit-ball invariant"),
        "expected ball3 invariant error, got: {}",
        err
    );
}

#[test]
fn test_v02_sema_rejects_immutable_topk_output_column() {
    let src = r#"
soa Scores
  s: f32
end

soa Idx
  id: i32
end

fn bad_select(sc: Scores, out: Idx) -> i32
  return topk_select(sc.s, sc.len, 4, out.id)
end
"#;
    let err = check_source(src).unwrap_err().to_string();
    assert!(
        err.contains("mutable SoA column"),
        "expected mutable SoA column error, got: {}",
        err
    );
}

#[test]
fn test_v02_sema_rejects_binding_raw_soa_column() {
    let src = r#"
soa Scores
  s: f32
end

fn main()
  arena a
    let sc = Scores.alloc(a, 10)
    let raw = sc.s
  end
end
"#;
    let err = check_source(src).unwrap_err().to_string();
    assert!(
        err.contains("SoA column slice"),
        "expected SoA column slice error, got: {}",
        err
    );
}

#[test]
fn test_v02_e2e_vec3_ball3_rotor3_and_fast_math() {
    let src = r#"
fn mutate_vec(v: mut vec3)
  v.x = v.x + 10.0
end

fn main()
  # vec3 arithmetic, dot, cross, len3, norm3, and mut ref param
  let a = vec3(1.0, 2.0, 3.0)
  let b = vec3(4.0, 5.0, 6.0)
  let c = (a + b) * 2.0 - a
  assert c == vec3(9.0, 12.0, 15.0)
  assert abs(dot(a, b) - 32.0) < 0.0001
  let cr = cross(vec3(1.0, 0.0, 0.0), vec3(0.0, 1.0, 0.0))
  assert cr == vec3(0.0, 0.0, 1.0)
  assert abs(len3(vec3(3.0, 4.0, 0.0)) - 5.0) < 0.0001
  let n = norm3(vec3(0.0, 3.0, 4.0))
  assert abs(len3(n) - 1.0) < 0.0001

  var mv = vec3(1.0, 2.0, 3.0)
  mutate_vec(mv)
  assert abs(mv.x - 11.0) < 0.0001

  # ball3 clamping & smooth projection
  let b1 = ball3(3.0, 4.0, 0.0)
  assert abs(b1.x - 0.6) < 0.0001 and abs(b1.y - 0.8) < 0.0001 and len3(b1) <= 1.0001
  let b2 = ball3_project(vec3(100.0, 200.0, 300.0))
  assert len3(b2) < 1.0 and len3(b2) > 0.99

  # rotor3 exact trig-free Cayley SO(3): w = (0, 0, 1) => 90 deg rotation around Z!
  # (1, 0, 0) -> (0, 1, 0)
  let r90 = rotor3(0.0, 0.0, 1.0)
  let v90 = rotate(r90, vec3(1.0, 0.0, 0.0))
  assert abs(v90.x) < 0.0001 and abs(v90.y - 1.0) < 0.0001 and abs(v90.z) < 0.0001

  # Arbitrary axis exact isometry ||R v|| == ||v||
  let r_arb = rotor3(0.7, -1.3, 0.45)
  let v_in = vec3(2.5, -1.25, 3.75)
  let v_out = rotate(r_arb, v_in)
  assert abs(len3(v_out) - len3(v_in)) < 0.0001

  # Deterministic pure-rational fast math
  assert abs(fast_sig(0.0) - 0.5) < 0.0001
  assert abs(fast_tanh(0.0)) < 0.0001
  assert abs(fast_tanh(1.0) - 0.5) < 0.0001
  assert abs(fast_ln(1.0)) < 0.0001
  assert abs(fast_ln(2.0) - 0.693147) < 0.0005
  assert abs(fast_ln(10.0) - 2.302585) < 0.0005
  assert abs(fast_rsqrt(4.0) - 0.5) < 0.0001
  assert abs(fast_rsqrt(9.0) - 0.333333) < 0.0001

  println("V02_GEOM_MATH_OK")
end
"#;
    let (code, stdout, stderr) = run_genesis_source(src, false);
    assert_eq!(code, 0, "stderr: {}", stderr);
    assert!(stdout.contains("V02_GEOM_MATH_OK"), "stdout: {}", stdout);
}

#[test]
fn test_v02_e2e_settle_and_topk_select() {
    let src = r#"
soa Cand
  score: f32
end

soa Top
  idx: i32
end

fn main()
  # Settle early break when converged
  var err: f32 = 8.0
  var steps: i32 = 0
  settle iter in 0..20 until err < 0.25 do
    err = err * 0.5
    steps = iter + 1
  end
  # 8 -> 4 -> 2 -> 1 -> 0.5 -> 0.25 -> 0.125 (6 iterations)
  assert steps == 6 and err < 0.25

  # Settle hitting max bound when not yet converged
  var count: i32 = 0
  settle iter in 0..5 until false do
    count = count + 1
  end
  assert count == 5

  # Zero-heap topk_select exact descending ordering
  arena a
    let c = Cand.alloc(a, 8)
    let t = Top.alloc(a, 3)
    c.score[0] = 1.5
    c.score[1] = 9.2
    c.score[2] = -3.0
    c.score[3] = 7.8
    c.score[4] = 4.1
    c.score[5] = 12.4
    c.score[6] = 0.0
    c.score[7] = 8.5

    let k = topk_select(c.score, c.len, 3, t.idx)
    assert k == 3
    assert t.idx[0] == 5
    assert t.idx[1] == 1
    assert t.idx[2] == 7
  end

  println("V02_SETTLE_TOPK_OK")
end
"#;
    let (code, stdout, stderr) = run_genesis_source(src, false);
    assert_eq!(code, 0, "stderr: {}", stderr);
    assert!(stdout.contains("V02_SETTLE_TOPK_OK"), "stdout: {}", stdout);
}

#[test]
fn test_v02_physics_rotor_settle_e2e_cuda_and_ir() {
    let example = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/physics_rotor_settle.gen");
    let src = fs::read_to_string(&example).expect("read physics_rotor_settle.gen");

    // 1. Canonical SSA IR with --opt
    let ir = compile_to_ir(&src, true).expect("ir opt");
    let ir_text = format!("{}", ir);
    assert!(ir_text.contains("builtin.rotate"), "missing builtin.rotate in IR");
    assert!(ir_text.contains("builtin.topk_select"), "missing builtin.topk_select in IR");
    assert!(ir_text.contains("builtin.fast_rsqrt"), "missing builtin.fast_rsqrt in IR");

    // 2. CUDA emission
    let cu = compile_to_cuda(&src).expect("emit cuda");
    assert!(cu.contains("__global__ void step_spin_and_score_kernel"));
    assert!(cu.contains("__global__ void solve_active_constraints_kernel"));
    assert!(cu.contains("gen_rotate"));
    assert!(cu.contains("gen_fast_rsqrt"));

    // 3. Native execution (--release)
    let out = Command::new(genesis_bin())
        .args(["run", example.to_str().unwrap(), "--release"])
        .output()
        .expect("run physics_rotor_settle.gen");
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("Bodies simulated:    16384"), "stdout: {}", stdout);
    assert!(stdout.contains("Active set (top-K):  64"), "stdout: {}", stdout);
    assert!(stdout.contains("Cayley isometry err: 0.000000"), "stdout: {}", stdout);
}

// ============================================================
// 7. Genesis v0.3 Feature Tests (Generational GC, u8/Bitwise, File I/O, Imports, Geodesic Q4)
// ============================================================

#[test]
fn test_v03_sema_forbids_gc_inside_bare_metal_kernel() {
    let src = r#"
ref Node
  id: i32
end

kernel bad_kernel(n: i32)
  for i in 0..n do
    let x = Node(i)
  end
end
"#;
    let err = check_source(src).unwrap_err().to_string();
    assert!(
        err.contains("forbidden inside bare-metal 'kernel'"),
        "expected zero-GC kernel enforcement error, got: {}",
        err
    );
}

#[test]
fn test_v03_zero_gc_programs_emit_zero_gc_runtime() {
    let q4_src = fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/geodesic_q4_matvec.gen"),
    )
    .expect("read geodesic_q4_matvec.gen");
    let typed = check_source(&q4_src).expect("check geodesic_q4_matvec.gen");
    assert!(!typed.uses_gc, "geodesic_q4_matvec.gen must be 100% zero-GC");
    let c = compile_to_c(&q4_src, true).expect("emit c");
    assert!(
        !c.contains("gen_gc_init") && !c.contains("GenGcState"),
        "zero-GC program must emit zero GC runtime code"
    );
}

#[test]
fn test_v03_e2e_u8_hex_and_bitwise_ops() {
    let src = r#"
fn main()
  let a: u8 = 0x3C
  let b: u8 = 0x0F
  assert (a & b) == 0x0C
  assert (a | b) == 0x3F
  assert (a ^ b) == 0x33
  assert (a >> 4) == 0x03
  assert ((b << 4) | 0x05) == 0xF5
  let x: i32 = 1 << 10
  assert x == 1024 and (x >> 3) == 128
  println("V03_BITWISE_OK")
end
"#;
    let (code, stdout, stderr) = run_genesis_source(src, false);
    assert_eq!(code, 0, "stderr: {}", stderr);
    assert!(stdout.contains("V03_BITWISE_OK"), "stdout: {}", stdout);
}

#[test]
fn test_v03_e2e_gc_strings_bytes_lists_and_file_io() {
    let id = TEST_COUNTER.fetch_add(1, Ordering::SeqCst);
    let tmp_file = std::env::temp_dir().join(format!(
        "genesis_v03_io_{}_{}.bin",
        std::process::id(),
        id
    ));
    let tmp_path_escaped = tmp_file.to_str().unwrap().replace('\\', "\\\\");

    let src = format!(
        r#"
ref Boxed
  tag: str
  val: i32
end

fn main()
  # Dynamic GC strings
  let a = str_concat("Geo", "desic")
  assert a == "Geodesic" and str_len(a) == 8
  assert str_slice(a, 0, 3) == "Geo" and str_slice(a, 3, 8) == "desic"

  # GC Bytes + File I/O roundtrip
  var b = Bytes.new(0)
  b.push(0x47) # G
  b.push(0x47) # G
  b.push(0x55) # U
  b.push(0x46) # F
  assert b.len == 4 and b[0] == 0x47 and b[3] == 0x46
  let ok = file_write_bytes("{path}", b)
  assert ok
  let loaded = file_read_bytes("{path}")
  assert loaded.len == 4 and bytes_to_str(loaded) == "GGUF"

  # GC list[i32] and list[Boxed] surviving gc_collect()
  var nums: list[i32] = List.new()
  for i in 0..50 do
    nums.push(i * 3)
  end
  var objs = list[Boxed].new()
  objs.push(Boxed(a, 42))
  objs.push(Boxed(bytes_to_str(loaded), 99))
  gc_collect()
  assert nums.len == 50 and nums[10] == 30
  assert objs.len == 2 and objs[0].tag == "Geodesic" and objs[0].val == 42
  assert objs[1].tag == "GGUF" and objs[1].val == 99

  println("V03_GC_IO_OK")
end
"#,
        path = tmp_path_escaped
    );

    let (code, stdout, stderr) = run_genesis_source(&src, false);
    let _ = fs::remove_file(&tmp_file);
    assert_eq!(code, 0, "stderr: {}", stderr);
    assert!(stdout.contains("V03_GC_IO_OK"), "stdout: {}", stdout);
}

#[test]
fn test_v03_e2e_multi_file_import_and_cli_args() {
    let example = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/mod_demo/main.gen");
    let out = Command::new(genesis_bin())
        .args(["run", example.to_str().unwrap(), "--release", "--", "alpha", "beta"])
        .output()
        .expect("run mod_demo/main.gen");
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("MOD_DEMO_OK tag=GEN packed=0x5A(90) argc=3"),
        "stdout: {}",
        stdout
    );
}

#[test]
fn test_v03_e2e_gc_stress_bench_reclaims_cycles() {
    let example = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/gc_stress_bench.gen");
    let out = Command::new(genesis_bin())
        .args(["run", example.to_str().unwrap(), "--release"])
        .output()
        .expect("run gc_stress_bench.gen");
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("100% CYCLES RECLAIMED"), "stdout: {}", stdout);
    assert!(stdout.contains("M allocs/sec"), "stdout: {}", stdout);
    assert!(stdout.contains("Genesis v0.3 Generational GC"), "stdout: {}", stdout);
}

#[test]
fn test_v03_e2e_geodesic_q4_matvec_and_cuda() {
    let example = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/geodesic_q4_matvec.gen");
    let src = fs::read_to_string(&example).expect("read geodesic_q4_matvec.gen");

    // Verify CUDA emission
    let cu = compile_to_cuda(&src).expect("emit cuda");
    assert!(cu.contains("uint8_t* __restrict__ q;"), "missing uint8_t SoA in CUDA");
    assert!(cu.contains("__global__ void q4_matvec_kernel("), "missing q4_matvec CUDA kernel");
    assert!(cu.contains("__global__ void rmsnorm_scale_kernel("), "missing rmsnorm CUDA kernel");
    assert!(cu.contains("launch_q4_matvec("), "missing launch_q4_matvec");

    // Verify native CPU execution
    let out = Command::new(genesis_bin())
        .args(["run", example.to_str().unwrap(), "--release"])
        .output()
        .expect("run geodesic_q4_matvec.gen");
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("4096 x 4096"), "stdout: {}", stdout);
    assert!(stdout.contains("Effective BW:"), "stdout: {}", stdout);
}

// ============================================================
// 8. Genesis v0.4 Feature Tests (genesis-ui: style blocks, inheritance, Flexbox, hit-testing, BMP)
// ============================================================

#[test]
fn test_v04_lex_rejects_invalid_hex_color() {
    let src = r#"
style BadColor
  bg: #123
end
"#;
    let err = check_source(src).unwrap_err().to_string();
    assert!(
        err.contains("invalid hex color"),
        "expected invalid hex color error, got: {}",
        err
    );
}

#[test]
fn test_v04_sema_rejects_unknown_style_property() {
    let src = r#"
style BadProp
  margin_top: 12
end
"#;
    let err = check_source(src).unwrap_err().to_string();
    assert!(
        err.contains("unknown style property"),
        "expected unknown style property error, got: {}",
        err
    );
}

#[test]
fn test_v04_sema_rejects_invalid_style_enum() {
    let src = r#"
style BadLayout
  layout: diagonal
end
"#;
    let err = check_source(src).unwrap_err().to_string();
    assert!(
        err.contains("invalid 'layout' value"),
        "expected invalid layout enum error, got: {}",
        err
    );
}

#[test]
fn test_v04_sema_rejects_undefined_and_cyclic_style_parent() {
    let missing = r#"
style Child < NonExistent
  gap: 8
end
"#;
    let err1 = check_source(missing).unwrap_err().to_string();
    assert!(
        err1.contains("undefined parent style"),
        "expected undefined parent style error, got: {}",
        err1
    );

    let cyclic = r#"
style A < B
  gap: 4
end
style B < A
  gap: 8
end
"#;
    let err2 = check_source(cyclic).unwrap_err().to_string();
    assert!(
        err2.contains("cyclic style inheritance"),
        "expected cyclic style inheritance error, got: {}",
        err2
    );
}

#[test]
fn test_v04_sema_forbids_ui_inside_bare_metal_kernel() {
    let src = r#"
style Box
  bg: #111111
end

kernel k(n: i32)
  ui_text("nope", Box)
end
"#;
    let err = check_source(src).unwrap_err().to_string();
    assert!(
        err.contains("forbidden inside bare-metal 'kernel'"),
        "expected kernel UI rejection, got: {}",
        err
    );
}

#[test]
fn test_v04_non_ui_programs_emit_zero_ui_runtime() {
    let src = fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/particles_soa.gen"),
    )
    .expect("read particles_soa.gen");
    let typed = check_source(&src).expect("check");
    assert!(!typed.uses_ui);
    let c = compile_to_c(&src, true).expect("emit c");
    assert!(
        !c.contains("GenUiContext") && !c.contains("user32.lib"),
        "non-UI program must emit zero UI runtime code"
    );
}

#[test]
fn test_v04_e2e_flexbox_coordinates_inheritance_and_hit_testing() {
    let src = r#"
style BaseBox
  layout: row
  align: stretch
  grow: 1
  gap: 20
  pad: 10
  bg: #101010
end

style ChildBox < BaseBox
  layout: col
  grow: 1
  bg: #202020
  hover do
    bg: #303030
  end
  active do
    bg: #404040
  end
end

fn main()
  # Frame 1: lay out a 420x100 row (pad=10 -> inner 400w; gap=20 -> 380w split 50/50 => 190w each!)
  ui_begin_frame(420.0, 100.0)
  ui_panel(BaseBox) do
    let c1 = ui_button("left_btn", "Left", ChildBox)
    let c2 = ui_button("right_btn", "Right", ChildBox)
    assert not c1 and not c2
  end
  ui_end_frame()

  # Node 0 = root, Node 1 = BaseBox (420x100), Node 2 = left_btn, Node 3 = right_btn
  assert ui_box_count() == 4
  assert abs(ui_box_x(2) - 10.0) < 0.5
  assert abs(ui_box_w(2) - 190.0) < 0.5
  assert abs(ui_box_x(3) - 220.0) < 0.5
  assert abs(ui_box_w(3) - 190.0) < 0.5

  # Frame 2: click inside right_btn (x=260, y=50) -> right_btn MUST return true!
  ui_set_mouse(260.0, 50.0, true, true)
  ui_begin_frame(420.0, 100.0)
  ui_panel(BaseBox) do
    let c1 = ui_button("left_btn", "Left", ChildBox)
    let c2 = ui_button("right_btn", "Right", ChildBox)
    assert (not c1) and c2
  end
  ui_end_frame()

  println("V04_FLEX_HIT_OK")
end
"#;
    // Also verify compiled C17 embeds resolved hover/active colors from style inheritance
    let c = compile_to_c(src, false).expect("emit c");
    assert!(c.contains("0xFF303030u"), "missing hover bg color in C17");
    assert!(c.contains("0xFF404040u"), "missing active bg color in C17");

    let (code, stdout, stderr) = run_genesis_source(src, false);
    assert_eq!(code, 0, "stderr: {}", stderr);
    assert!(stdout.contains("V04_FLEX_HIT_OK"), "stdout: {}", stdout);
}

#[test]
fn test_v04_e2e_ui_layout_bench_runs_zero_gc() {
    let example = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/ui_layout_bench.gen");
    let src = fs::read_to_string(&example).expect("read ui_layout_bench.gen");
    let typed = check_source(&src).expect("check");
    assert!(!typed.uses_gc, "ui_layout_bench.gen must stay zero-GC");
    assert!(typed.uses_ui);

    let out = Command::new(genesis_bin())
        .args(["run", example.to_str().unwrap(), "--release"])
        .output()
        .expect("run ui_layout_bench.gen");
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("Widgets / frame:    2002"), "stdout: {}", stdout);
    assert!(stdout.contains("FPS equivalent"), "stdout: {}", stdout);
}

#[test]
fn test_v04_e2e_su_dashboard_renders_valid_bmp() {
    let id = TEST_COUNTER.fetch_add(1, Ordering::SeqCst);
    let tmp_bmp = std::env::temp_dir().join(format!(
        "genesis_v04_dash_{}_{}.bmp",
        std::process::id(),
        id
    ));
    let example = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/su_dashboard_ui.gen");
    let out = Command::new(genesis_bin())
        .args([
            "run",
            example.to_str().unwrap(),
            "--release",
            "--",
            "--out",
            tmp_bmp.to_str().unwrap(),
        ])
        .output()
        .expect("run su_dashboard_ui.gen");
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let bytes = fs::read(&tmp_bmp).expect("read rendered bmp");
    let _ = fs::remove_file(&tmp_bmp);
    assert_eq!(&bytes[0..2], b"BM", "valid BMP header");
    // 1200 * 760 * 3 + 54 = 2,736,054 bytes
    assert_eq!(bytes.len(), 2_736_054, "expected exact 1200x760 24-bit BMP size");
}

// ============================================================
// 9. Genesis v0.4.1 Tests (Dark-Mode Obsidian Neumorphism: elevation & SDF shadows)
// ============================================================

#[test]
fn test_v041_sema_rejects_invalid_elevation() {
    let bad_enum = r#"
style BadElev
  elevation: floating
end
"#;
    let err1 = check_source(bad_enum).unwrap_err().to_string();
    assert!(
        err1.contains("invalid 'elevation' value"),
        "expected invalid elevation enum error, got: {}",
        err1
    );

    let bad_type = r#"
style BadElevNum
  elevation: 42
end
"#;
    let err2 = check_source(bad_type).unwrap_err().to_string();
    assert!(
        err2.contains("property 'elevation' expects"),
        "expected elevation type error, got: {}",
        err2
    );
}

#[test]
fn test_v041_elevation_inheritance_hover_active_and_codegen() {
    let src = r#"
style NeuBase
  bg: #181D29
  radius: 12
  elevation: raised
  hover do
    elevation: lifted
  end
  active do
    elevation: inset
  end
end

style NeuChild < NeuBase
  bg: #3B5BFF
end

style NeuFlat < NeuBase
  elevation: flat
end

fn main()
  ui_begin_frame(400.0, 200.0)
  ui_panel(NeuChild) do
    ui_panel(NeuFlat) do
      ui_text("Hi", NeuFlat)
    end
  end
  ui_end_frame()
end
"#;
    let typed = check_source(src).expect("check valid v0.4.1 elevation styles");
    let child = &typed.style_map["NeuChild"];
    assert_eq!(child.base.elevation, 1, "NeuChild should inherit base elevation=raised (1)");
    assert_eq!(child.hover.elevation, 2, "NeuChild should inherit hover elevation=lifted (2)");
    assert_eq!(child.active.elevation, 3, "NeuChild should inherit active elevation=inset (3)");

    let flat = &typed.style_map["NeuFlat"];
    assert_eq!(flat.base.elevation, 0, "NeuFlat should override base elevation=flat (0)");

    let c = compile_to_c(src, false).expect("emit c");
    assert!(c.contains("GEN_UI_ELEV_RAISED"), "missing GEN_UI_ELEV_RAISED in C17 runtime");
    assert!(c.contains("GEN_UI_ELEV_LIFTED"), "missing GEN_UI_ELEV_LIFTED in C17 runtime");
    assert!(c.contains("GEN_UI_ELEV_INSET"), "missing GEN_UI_ELEV_INSET in C17 runtime");
    assert!(c.contains("gen_ui_raster_neumorphic_rect"), "missing neumorphic rasterizer in C17");
}

#[test]
fn test_v041_e2e_neumorphic_pixel_physics_and_screenshot_cli() {
    let id = TEST_COUNTER.fetch_add(1, Ordering::SeqCst);
    let tmp_bmp = std::env::temp_dir().join(format!(
        "genesis_v041_neu_phys_{}_{}.bmp",
        std::process::id(),
        id
    ));
    let tmp_path_escaped = tmp_bmp.to_str().unwrap().replace('\\', "\\\\");

    // Render one raised slab (x=40..160, y=40..160) and one inset cavity (x=220..340, y=40..160)
    // onto a matte #141821 canvas (380x200), then assert dual-sided SDF lighting physics directly on BMP pixels!
    let src = format!(
        r#"
style Canvas
  layout: row
  align: start
  pad: 40 40
  gap: 60
  bg: #141821
  elevation: flat
  grow: 1
end

style RaisedTile
  width: 120
  height: 120
  bg: #181D29
  radius: 14
  elevation: raised
end

style InsetWell
  width: 120
  height: 120
  bg: #121620
  radius: 14
  elevation: inset
end

fn main()
  ui_begin_frame(380.0, 200.0)
  ui_panel(Canvas) do
    ui_panel(RaisedTile) do
    end
    ui_panel(InsetWell) do
    end
  end
  ui_end_frame()
  let ok = ui_render_bmp("{path}")
  assert ok
  println("V041_NEU_RENDER_OK")
end
"#,
        path = tmp_path_escaped
    );

    let (code, stdout, stderr) = run_genesis_source(&src, true);
    assert_eq!(code, 0, "stderr: {}", stderr);
    assert!(stdout.contains("V041_NEU_RENDER_OK"), "stdout: {}", stdout);

    let bytes = fs::read(&tmp_bmp).expect("read neumorphic physics bmp");
    let _ = fs::remove_file(&tmp_bmp);
    let w: usize = 380;
    let h: usize = 200;
    let stride = (w * 3 + 3) & !3;
    let px_luma = |x: usize, y: usize| -> i32 {
        // BMP rows are stored bottom-up
        let row = h - 1 - y;
        let off = 54 + row * stride + x * 3;
        let b = bytes[off] as i32;
        let g = bytes[off + 1] as i32;
        let r = bytes[off + 2] as i32;
        r + g + b
    };

    // Unperturbed matte canvas corner (#141821 => 20 + 24 + 33 = 77)
    let canvas_luma = px_luma(5, 5);
    assert_eq!(canvas_luma, 77, "expected matte #141821 obsidian canvas");

    // Raised tile (40..160, 40..160):
    // Outside top-left (36, 100) MUST be brighter than canvas (soft top-left rim glow)
    // Outside bottom-right (165, 100) MUST be darker than canvas (soft cast drop shadow)
    let raised_tl_halo = px_luma(36, 100);
    let raised_br_shadow = px_luma(165, 100);
    assert!(
        raised_tl_halo > canvas_luma,
        "raised top-left rim halo ({}) must exceed canvas ({})",
        raised_tl_halo,
        canvas_luma
    );
    assert!(
        raised_br_shadow < canvas_luma,
        "raised bottom-right drop shadow ({}) must be darker than canvas ({})",
        raised_br_shadow,
        canvas_luma
    );

    // Inset well (220..340, 40..160):
    // Interior near top-left wall (223, 100) MUST be darker than interior near bottom-right wall (337, 100)
    let inset_tl_inner = px_luma(223, 100);
    let inset_br_inner = px_luma(337, 100);
    assert!(
        inset_tl_inner < inset_br_inner,
        "inset top-left interior shadow ({}) must be darker than bottom-right interior rim ({})",
        inset_tl_inner,
        inset_br_inner
    );

    // Also verify `--screenshot <path>` CLI flag on examples/su_dashboard_ui.gen
    let dash_bmp = std::env::temp_dir().join(format!(
        "genesis_v041_dash_ss_{}_{}.bmp",
        std::process::id(),
        id
    ));
    let example = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/su_dashboard_ui.gen");
    let out = Command::new(genesis_bin())
        .args([
            "run",
            example.to_str().unwrap(),
            "--release",
            "--",
            "--screenshot",
            dash_bmp.to_str().unwrap(),
        ])
        .output()
        .expect("run su_dashboard_ui.gen --screenshot");
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let dash_bytes = fs::read(&dash_bmp).expect("read --screenshot bmp");
    let _ = fs::remove_file(&dash_bmp);
    assert_eq!(&dash_bytes[0..2], b"BM");
    assert_eq!(dash_bytes.len(), 2_736_054);
}

#[test]
fn test_v041_cli_version_and_help() {
    let out = Command::new(genesis_bin())
        .arg("--version")
        .output()
        .expect("run genesis --version");
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("genesis 0.5.0"), "unexpected version: {}", stdout);
}

#[test]
fn test_v041_all_shipped_examples_and_benchmarks_pass_check() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let files = [
        "examples/fib_bench.gen",
        "examples/particles_soa.gen",
        "examples/nbody_kernel.gen",
        "examples/physics_rotor_settle.gen",
        "examples/gc_stress_bench.gen",
        "examples/geodesic_q4_matvec.gen",
        "examples/ui_layout_bench.gen",
        "examples/su_dashboard_ui.gen",
        "examples/ui_html_css_parity.gen",
        "examples/mod_demo/main.gen",
        "std/ui/tokens.gen",
        "std/ui/themes.gen",
        "std/ui/layout.gen",
        "std/ui/components.gen",
        "benchmarks/vs_cpp_rust/bench_genesis.gen",
    ];
    for rel in &files {
        let p = root.join(rel);
        let out = Command::new(genesis_bin())
            .args(["check", p.to_str().unwrap()])
            .output()
            .unwrap_or_else(|e| panic!("failed to run check on {}: {}", rel, e));
        assert!(
            out.status.success(),
            "genesis check failed for {}:\n{}",
            rel,
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

#[test]
fn test_v041_e2e_light_crystalline_neumorphic_physics() {
    let id = TEST_COUNTER.fetch_add(1, Ordering::SeqCst);
    let tmp_bmp = std::env::temp_dir().join(format!(
        "genesis_v041_crystal_phys_{}_{}.bmp",
        std::process::id(),
        id
    ));
    let tmp_path_escaped = tmp_bmp.to_str().unwrap().replace('\\', "\\\\");

    let src = format!(
        r#"
style Canvas
  layout: row
  align: start
  pad: 40 40
  gap: 60
  bg: #E9F1FB
  elevation: flat
  grow: 1
end

style RaisedCrystal
  width: 120
  height: 120
  bg: #EEF5FD
  radius: 14
  elevation: raised
end

style InsetCrystal
  width: 120
  height: 120
  bg: #DCE7F6
  radius: 14
  elevation: inset
end

fn main()
  ui_begin_frame(380.0, 200.0)
  ui_panel(Canvas) do
    ui_panel(RaisedCrystal) do
    end
    ui_panel(InsetCrystal) do
    end
  end
  ui_end_frame()
  let ok = ui_render_bmp("{path}")
  assert ok
  println("V041_CRYSTAL_RENDER_OK")
end
"#,
        path = tmp_path_escaped
    );

    let (code, stdout, stderr) = run_genesis_source(&src, true);
    assert_eq!(code, 0, "stderr: {}", stderr);
    assert!(stdout.contains("V041_CRYSTAL_RENDER_OK"), "stdout: {}", stdout);

    let bytes = fs::read(&tmp_bmp).expect("read crystal physics bmp");
    let _ = fs::remove_file(&tmp_bmp);
    let w: usize = 380;
    let h: usize = 200;
    let stride = (w * 3 + 3) & !3;
    let px_luma = |x: usize, y: usize| -> i32 {
        let row = h - 1 - y;
        let off = 54 + row * stride + x * 3;
        (bytes[off] as i32) + (bytes[off + 1] as i32) + (bytes[off + 2] as i32)
    };

    // #E9F1FB => 233 + 241 + 251 = 725
    let canvas_luma = px_luma(5, 5);
    assert_eq!(canvas_luma, 725, "expected crystalline #E9F1FB canvas");

    let raised_tl_halo = px_luma(36, 100);
    let raised_br_shadow = px_luma(165, 100);
    assert!(
        raised_tl_halo > canvas_luma,
        "light raised top-left white halo ({}) must exceed canvas ({})",
        raised_tl_halo,
        canvas_luma
    );
    assert!(
        raised_br_shadow < canvas_luma,
        "light raised bottom-right sapphire shadow ({}) must be darker than canvas ({})",
        raised_br_shadow,
        canvas_luma
    );

    let inset_tl_inner = px_luma(223, 100);
    let inset_br_inner = px_luma(337, 100);
    assert!(
        inset_tl_inner < inset_br_inner,
        "light inset top-left inner shadow ({}) must be darker than bottom-right inner catchlight ({})",
        inset_tl_inner,
        inset_br_inner
    );
}

#[test]
fn test_v041_mono_property_and_ui_key_char_builtin() {
    let src = r#"
style CodeLine
  font_size: 12
  mono: true
  color: #38BDF8
end

fn main()
  ui_begin_frame(400.0, 200.0)
  ui_text("kernel step_cayley()", CodeLine)
  ui_end_frame()
  let k = ui_key_char()
  assert k == 0
  println("MONO_KEY_OK boxes=", ui_box_count())
end
"#;
    let (code, stdout, stderr) = run_genesis_source(src, true);
    assert_eq!(code, 0, "stderr: {}", stderr);
    assert!(stdout.contains("MONO_KEY_OK boxes=2"), "stdout: {}", stdout);
}

#[test]
fn test_v041_cosmic_sapphire_night_crystalline_lighting() {
    let id = TEST_COUNTER.fetch_add(1, Ordering::SeqCst);
    let tmp_bmp = std::env::temp_dir().join(format!(
        "genesis_v041_cosmic_phys_{}_{}.bmp",
        std::process::id(),
        id
    ));
    let tmp_path_escaped = tmp_bmp.to_str().unwrap().replace('\\', "\\\\");
    let src = format!(
        r#"
style CosmicCanvas
  layout: row
  align: start
  pad: 40 40
  gap: 60
  bg: #0D1528
  elevation: flat
  grow: 1
end

style CosmicTile
  width: 120
  height: 120
  bg: #131E38
  radius: 14
  elevation: raised
end

fn main()
  ui_begin_frame(300.0, 200.0)
  ui_panel(CosmicCanvas) do
    ui_panel(CosmicTile) do
    end
  end
  ui_end_frame()
  let ok = ui_render_bmp("{path}")
  assert ok
  println("COSMIC_SAPPHIRE_OK")
end
"#,
        path = tmp_path_escaped
    );
    let (code, stdout, stderr) = run_genesis_source(&src, true);
    assert_eq!(code, 0, "stderr: {}", stderr);
    assert!(stdout.contains("COSMIC_SAPPHIRE_OK"), "stdout: {}", stdout);
    let bytes = fs::read(&tmp_bmp).expect("read cosmic bmp");
    let _ = fs::remove_file(&tmp_bmp);
    let w: usize = 300;
    let h: usize = 200;
    let stride = (w * 3 + 3) & !3;
    let px_b = |x: usize, y: usize| -> i32 {
        let row = h - 1 - y;
        bytes[54 + row * stride + x * 3] as i32
    };
    let canvas_b = px_b(5, 5);
    let halo_b = px_b(36, 100);
    let shadow_b = px_b(165, 100);
    assert!(halo_b >= canvas_b + 8, "expected plush sapphire halo blue {} >= canvas {} + 8", halo_b, canvas_b);
    assert!(shadow_b < canvas_b, "expected deep midnight shadow blue {} < canvas {}", shadow_b, canvas_b);
}

#[test]
fn test_v042_sdf_icons_soft_elevation_gradient_weights_and_alpha_hairlines() {
    let id = TEST_COUNTER.fetch_add(1, Ordering::SeqCst);
    let tmp_bmp = std::env::temp_dir().join(format!(
        "genesis_v042_icons_grad_{}_{}.bmp",
        std::process::id(),
        id
    ));
    let tmp_path_escaped = tmp_bmp.to_str().unwrap().replace('\\', "\\\\");
    let src = format!(
        r#"
style Canvas
  layout: row
  align: center
  justify: center
  gap: 16
  bg: #EEF4FC
  bg2: #E4EEF9
  grow: 1
end

style SoftCard
  layout: row
  align: center
  gap: 10
  pad: 12 16
  bg: #F8FBFF
  border: #0F172A14
  radius: 12
  elevation: soft
end

style SendCircle
  width: 32
  height: 32
  bg: #2563EB
  bg2: #7C3AED
  color: #FFFFFF
  radius: 16
  elevation: lifted
end

style TitleMed
  color: #0F172A
  font_size: 14
  weight: medium
end

fn main()
  ui_begin_frame(320.0, 120.0)
  ui_panel(Canvas) do
    ui_panel(SoftCard) do
      ui_icon("sparkle", 16.0, 0xFF2563EB)
      ui_text("Geodesic", TitleMed)
      let clicked = ui_icon_button("send", "arrow_up", 14.0, SendCircle)
      assert not clicked
    end
  end
  ui_end_frame()
  let ok = ui_render_bmp("{path}")
  assert ok
  println("V042_ICONS_OK boxes=", ui_box_count())
end
"#,
        path = tmp_path_escaped
    );
    let (code, stdout, stderr) = run_genesis_source(&src, true);
    assert_eq!(code, 0, "stderr: {}", stderr);
    assert!(stdout.contains("V042_ICONS_OK"), "stdout: {}", stdout);
    let bytes = fs::read(&tmp_bmp).expect("read v042 bmp");
    let _ = fs::remove_file(&tmp_bmp);
    assert_eq!(&bytes[0..2], b"BM");
    assert_eq!(bytes.len(), 320 * 120 * 3 + 54);
}

#[test]
fn test_v042_geodesic_polyhedron_icon_and_std_ui_tokens() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let tokens_path = manifest_dir.join("std/ui/tokens.gen");
    let typed = genesis::check_file(&tokens_path).expect("std/ui/tokens.gen must pass genesis check");
    assert!(typed.uses_ui, "std/ui/tokens.gen must enable ui");

    let id = TEST_COUNTER.fetch_add(1, Ordering::SeqCst);
    let tmp_bmp = std::env::temp_dir().join(format!(
        "genesis_v042_geodesic_icon_{}_{}.bmp",
        std::process::id(),
        id
    ));
    let tmp_path_escaped = tmp_bmp.to_str().unwrap().replace('\\', "\\\\");
    let src = format!(
        r#"
style Canvas
  layout: row
  align: center
  justify: center
  bg: #F3F7FD
  grow: 1
end

fn main()
  ui_begin_frame(64.0, 64.0)
  ui_panel(Canvas) do
    ui_icon("geodesic", 32.0, 0xFF2563EB)
  end
  ui_end_frame()
  let ok = ui_render_bmp("{path}")
  assert ok
  println("GEODESIC_ICON_OK")
end
"#,
        path = tmp_path_escaped
    );
    let (code, stdout, stderr) = run_genesis_source(&src, true);
    assert_eq!(code, 0, "stderr: {}", stderr);
    assert!(stdout.contains("GEODESIC_ICON_OK"), "stdout: {}", stdout);
    let bytes = fs::read(&tmp_bmp).expect("read geodesic icon bmp");
    let _ = fs::remove_file(&tmp_bmp);
    // Verify center crystal core pixel at (32, 32) is royal sapphire (#2563EB -> B=235, G=99, R=37)
    let w: usize = 64;
    let h: usize = 64;
    let stride = (w * 3 + 3) & !3;
    let off = 54 + (h - 1 - 32) * stride + 32 * 3;
    let b = bytes[off];
    let r = bytes[off + 2];
    assert!(b > 200 && r < 80, "expected sapphire core pixel in geodesic icon, got R={} B={}", r, b);
}

#[test]
fn test_v042_streaming_64bit_file_size_and_range_io() {
    let id = TEST_COUNTER.fetch_add(1, Ordering::SeqCst);
    let tmp_bin = std::env::temp_dir().join(format!(
        "genesis_v042_stream_io_{}_{}.bin",
        std::process::id(),
        id
    ));
    let tmp_escaped = tmp_bin.to_str().unwrap().replace('\\', "\\\\");
    let src = format!(
        r#"
fn main()
  var data = Bytes.new(0)
  for i in 0..64 do
    data.push((i + 10) as u8)
  end
  let ok = file_write_bytes("{path}", data)
  assert ok
  let sz = file_size("{path}")
  assert sz == 64
  let slice = file_read_range("{path}", 16, 8)
  assert slice.len == 8
  assert slice[0] == 26 and slice[7] == 33
  println("STREAM_IO_OK sz=", sz)
end
"#,
        path = tmp_escaped
    );
    let (code, stdout, stderr) = run_genesis_source(&src, true);
    let _ = fs::remove_file(&tmp_bin);
    assert_eq!(code, 0, "stderr: {}", stderr);
    assert!(stdout.contains("STREAM_IO_OK sz=64"), "stdout: {}", stdout);
}

#[test]
fn test_v042_std_ui_coolors_8_themes() {
    let id = TEST_COUNTER.fetch_add(1, Ordering::SeqCst);
    let tmp_bmp = std::env::temp_dir().join(format!(
        "genesis_v042_themes_{}_{}.bmp",
        std::process::id(),
        id
    ));
    let tmp_path_escaped = tmp_bmp.to_str().unwrap().replace('\\', "\\\\");
    let themes_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("std")
        .join("ui")
        .join("themes.gen");
    let themes_escaped = themes_path.to_str().unwrap().replace('\\', "\\\\");
    let src = format!(
        r#"
import "{themes}"

fn main()
  assert gen_ui_theme_count() == 8
  assert gen_ui_theme_id("aurora") == 2
  assert gen_ui_theme_id("glacial") == 3
  assert gen_ui_theme_id("twilight") == 4
  assert gen_ui_theme_id("opal") == 5
  assert gen_ui_theme_id("ruby") == 6
  assert gen_ui_theme_id("emerald") == 7
  for i in 0..8 do
    let th = gen_ui_theme(i)
    assert str_len(th.name) > 4
    ui_begin_frame(320.0, 200.0)
    ui_panel(th.canvas) do
      ui_panel(th.card) do
        ui_icon("geodesic", 18.0, th.accent_argb)
        ui_text(th.name, th.title)
        let _s = ui_icon_button("send", "arrow_up", 14.0, th.send_btn)
      end
    end
    ui_end_frame()
  end
  let ok = ui_render_bmp("{path}")
  assert ok
  println("THEMES8_OK count=", gen_ui_theme_count())
end
"#,
        themes = themes_escaped,
        path = tmp_path_escaped
    );
    let (code, stdout, stderr) = run_genesis_source(&src, true);
    assert_eq!(code, 0, "stderr: {}", stderr);
    assert!(stdout.contains("THEMES8_OK count=8"), "stdout: {}", stdout);
    let bytes = fs::read(&tmp_bmp).expect("read themes bmp");
    let _ = fs::remove_file(&tmp_bmp);
    // Last frame rendered was Emerald Jade (id=7, dark forest canvas #121A17 -> G > R and G > B)
    let w: usize = 320;
    let h: usize = 200;
    let stride = (w * 3 + 3) & !3;
    let off = 54 + (h - 1 - 190) * stride + 300 * 3;
    let b = bytes[off];
    let g = bytes[off + 1];
    let r = bytes[off + 2];
    assert!(g > r && g >= b, "expected Emerald Jade green-dominant dark canvas, got R={} G={} B={}", r, g, b);
}

// ============================================================
// 10. Genesis v0.5 Tests (HTML+CSS Parity: Multi-Mixin, CSS Grid,
//     Flex-Wrap, Word-Wrap, Scroll Clip, Z-Index, Backdrop Blur,
//     Per-Side Borders, Sliders, Modular std/ui/components.gen)
// ============================================================

#[test]
fn test_v05_multi_mixin_style_composition_diamond_and_validation() {
    // 1. Multi-mixin composition with diamond DAG & left-to-right override cascade
    let ok_src = r#"
style RootToken
  radius: 12
  gap: 8
end

style GlassMixin : RootToken
  bg: #FFFFFFC0
  backdrop_blur: 14
  opacity: 0.95
  hover do
    elevation: lifted
  end
end

style PadMixin : RootToken
  pad_t: 10
  pad_r: 20
  pad_b: 14
  pad_l: 16
  border_b: 2 #2563EB
end

style ComposedCard : GlassMixin, PadMixin
  z_index: 50
end

fn main()
  ui_begin_frame(400.0, 200.0)
  ui_panel(ComposedCard) do
    ui_text("Composed", ComposedCard)
  end
  ui_end_frame()
end
"#;
    let typed = check_source(ok_src).expect("multi-mixin diamond composition must succeed");
    let c = &typed.style_map["ComposedCard"];
    assert_eq!(c.base.radius, 12.0);
    assert_eq!(c.base.backdrop_blur, 14.0);
    assert!((c.base.opacity - 0.95).abs() < 1e-4);
    assert_eq!(c.base.pad_t, 10.0);
    assert_eq!(c.base.pad_r, 20.0);
    assert_eq!(c.base.pad_b, 14.0);
    assert_eq!(c.base.pad_l, 16.0);
    assert_eq!(c.base.border_mask, 4); // bottom-only bit2
    assert_eq!(c.base.border_b, 2.0);
    assert_eq!(c.base.z_index, 50);
    assert!(c.has_hover);
    assert_eq!(c.hover.elevation, 2); // lifted from GlassMixin

    // 2. Reject cyclic multi-mixin inheritance
    let cyc = r#"
style A : B
  gap: 4
end
style B : C
  gap: 4
end
style C : A
  gap: 4
end
"#;
    assert!(check_source(cyc).unwrap_err().to_string().contains("cyclic style inheritance"));

    // 3. Reject out-of-range opacity and invalid display enum
    let bad_op = "style X\n  opacity: 1.5\nend\n";
    assert!(check_source(bad_op).unwrap_err().to_string().contains("opacity"));

    let bad_disp = "style X\n  display: table\nend\n";
    assert!(check_source(bad_disp).unwrap_err().to_string().contains("invalid 'display'"));
}

#[test]
fn test_v05_e2e_css_grid_equal_columns_and_flex_wrap() {
    let src = r#"
style GridBox
  display: grid
  grid_cols: 3
  gap: 10
  pad: 20
  grow: 1
end

style Cell
  height: 50
  bg: #FFFFFF
end

style WrapRow
  display: flex
  layout: row
  flex_wrap: true
  width: 220
  gap: 10
end

style Chip
  width: 90
  height: 30
  bg: #2563EB
end

fn main()
  # Frame 1: 3-col CSS Grid in 360px -> inner 320px -> 2*10 gap = 300 -> 100px per column!
  ui_begin_frame(360.0, 200.0)
  ui_panel(GridBox) do
    ui_panel(Cell) do end
    ui_panel(Cell) do end
    ui_panel(Cell) do end
    ui_panel(Cell) do end
  end
  ui_end_frame()
  # Node 0=root, 1=GridBox, 2=c0, 3=c1, 4=c2, 5=c3 (row 2 col 0!)
  assert abs(ui_box_w(2) - 100.0) < 0.5
  assert abs(ui_box_x(2) - 20.0) < 0.5
  assert abs(ui_box_x(3) - 130.0) < 0.5
  assert abs(ui_box_x(4) - 240.0) < 0.5
  assert abs(ui_box_x(5) - 20.0) < 0.5
  assert abs(ui_box_y(5) - 80.0) < 0.5

  # Frame 2: flex_wrap row width=220 with three 90px chips (gap 10):
  # Row 1 fits 2 chips (90+10+90=190 <= 220), chip 3 wraps to row 2 (y=40)!
  ui_begin_frame(300.0, 200.0)
  ui_panel(WrapRow) do
    ui_panel(Chip) do end
    ui_panel(Chip) do end
    ui_panel(Chip) do end
  end
  ui_end_frame()
  assert abs(ui_box_x(2) - 0.0) < 0.5
  assert abs(ui_box_x(3) - 100.0) < 0.5
  assert abs(ui_box_x(4) - 0.0) < 0.5
  assert abs(ui_box_y(4) - 40.0) < 0.5

  println("V05_GRID_WRAP_OK")
end
"#;
    let (code, stdout, stderr) = run_genesis_source(src, false);
    assert_eq!(code, 0, "stderr: {}", stderr);
    assert!(stdout.contains("V05_GRID_WRAP_OK"), "stdout: {}", stdout);
}

#[test]
fn test_v05_e2e_word_wrap_auto_height_reflow() {
    let src = r#"
style Card
  layout: col
  align: stretch
  width: 220
  pad: 12
  bg: #FFFFFF
end

style Prose
  font_size: 13
  line_height: 1.5
  wrap: true
  color: #0F172A
end

fn main()
  ui_begin_frame(400.0, 300.0)
  ui_panel(Card) do
    ui_text("Genesis v0.5 automatically wraps long multi-sentence paragraphs and reflows enclosing auto-height cards cleanly without manual height estimates.", Prose)
  end
  ui_end_frame()
  # Node 1=Card, Node 2=Prose (width=196, line_h=19.5 -> >= 4 wrapped lines => h >= 78!)
  assert ui_box_h(2) >= 75.0
  assert ui_box_h(1) >= ui_box_h(2) + 23.0
  println("V05_WORDWRAP_OK card_h=", ui_box_h(1), " text_h=", ui_box_h(2))
end
"#;
    let (code, stdout, stderr) = run_genesis_source(src, false);
    assert_eq!(code, 0, "stderr: {}", stderr);
    assert!(stdout.contains("V05_WORDWRAP_OK"), "stdout: {}", stdout);
}

#[test]
fn test_v05_e2e_scroll_clipping_and_deterministic_scroll_offset() {
    let id = TEST_COUNTER.fetch_add(1, Ordering::SeqCst);
    let tmp_bmp = std::env::temp_dir().join(format!(
        "genesis_v05_scroll_clip_{}_{}.bmp",
        std::process::id(),
        id
    ));
    let tmp_path_escaped = tmp_bmp.to_str().unwrap().replace('\\', "\\\\");
    let src = format!(
        r#"
style Canvas
  layout: col
  align: start
  pad: 20
  bg: #FFFFFF
  grow: 1
end

style ScrollPane
  layout: col
  align: stretch
  overflow: scroll
  width: 200
  height: 80
  bg: #F1F5F9
end

style RedBlock
  height: 60
  bg: #EF4444
end

style BlueBlock
  height: 60
  bg: #2563EB
end

style GreenBlock
  height: 60
  bg: #10B981
end

fn main()
  ui_set_scroll("box_s", 50.0)
  ui_begin_frame(260.0, 180.0)
  ui_panel(Canvas) do
    ui_scroll_begin("box_s", ScrollPane)
      ui_panel(RedBlock) do end
      ui_panel(BlueBlock) do end
      ui_panel(GreenBlock) do end
    ui_scroll_end()
  end
  ui_end_frame()

  # Node 2=ScrollPane (y=20..100), Node 3=RedBlock shifted by -50 -> y = -30!
  assert abs(ui_get_scroll("box_s") - 50.0) < 0.5
  assert abs(ui_box_y(3) - (-30.0)) < 0.5
  let ok = ui_render_bmp("{path}")
  assert ok
  println("V05_SCROLL_CLIP_OK")
end
"#,
        path = tmp_path_escaped
    );
    let (code, stdout, stderr) = run_genesis_source(&src, false);
    assert_eq!(code, 0, "stderr: {}", stderr);
    assert!(stdout.contains("V05_SCROLL_CLIP_OK"), "stdout: {}", stdout);

    let bytes = fs::read(&tmp_bmp).expect("read scroll clip bmp");
    let _ = fs::remove_file(&tmp_bmp);
    let w: usize = 260;
    let h: usize = 180;
    let stride = (w * 3 + 3) & !3;
    let px = |x: usize, y: usize| -> (u8, u8, u8) {
        let off = 54 + (h - 1 - y) * stride + x * 3;
        (bytes[off + 2], bytes[off + 1], bytes[off]) // (R, G, B)
    };
    // Pixel (60, 120) is BELOW ScrollPane (y=20..100) where GreenBlock would overflow if unclipped!
    // Must stay pure white #FFFFFF!
    let (r, g, b) = px(60, 120);
    assert!(r > 250 && g > 250 && b > 250, "overflow leaked below scroll clip! got RGB=({},{},{})", r, g, b);
    // Pixel (60, 50) inside ScrollPane sees BlueBlock (y=30..90)
    let (br, _bg, bb) = px(60, 50);
    assert!(bb > 200 && br < 80, "expected scrolled BlueBlock inside viewport, got R={} B={}", br, bb);
}

#[test]
fn test_v05_e2e_z_index_layering_and_backdrop_blur_glass() {
    let id = TEST_COUNTER.fetch_add(1, Ordering::SeqCst);
    let tmp_bmp = std::env::temp_dir().join(format!(
        "genesis_v05_z_blur_{}_{}.bmp",
        std::process::id(),
        id
    ));
    let tmp_path_escaped = tmp_bmp.to_str().unwrap().replace('\\', "\\\\");
    let src = format!(
        r#"
style Canvas
  layout: col
  align: stretch
  bg: #FFFFFF
  grow: 1
end

style RedStripe
  position: absolute
  left: 40
  top: 40
  width: 60
  height: 120
  bg: #FF0000
  z_index: 0
end

style GlassModal
  position: absolute
  left: 20
  top: 60
  width: 160
  height: 80
  bg: #FFFFFF80
  backdrop_blur: 10
  radius: 12
  z_index: 100
end

fn main()
  ui_begin_frame(200.0, 200.0)
  ui_panel(Canvas) do
    # Emit modal FIRST in tree order to prove z_index=100 sorts it ABOVE z_index=0 RedStripe!
    ui_panel(GlassModal) do end
    ui_panel(RedStripe) do end
  end
  ui_end_frame()
  let ok = ui_render_bmp("{path}")
  assert ok
  println("V05_ZBLUR_OK")
end
"#,
        path = tmp_path_escaped
    );
    let (code, stdout, stderr) = run_genesis_source(&src, false);
    assert_eq!(code, 0, "stderr: {}", stderr);
    assert!(stdout.contains("V05_ZBLUR_OK"), "stdout: {}", stdout);

    let bytes = fs::read(&tmp_bmp).expect("read zblur bmp");
    let _ = fs::remove_file(&tmp_bmp);
    let w: usize = 200;
    let h: usize = 200;
    let stride = (w * 3 + 3) & !3;
    let px = |x: usize, y: usize| -> (u8, u8, u8) {
        let off = 54 + (h - 1 - y) * stride + x * 3;
        (bytes[off + 2], bytes[off + 1], bytes[off])
    };
    // At (70, 100) inside BOTH RedStripe (40..100) and GlassModal (20..180, y=60..140):
    // Because GlassModal sorted on top with #FFFFFF80 over blurred red, G and B must be lifted > 100 (pink frosted tint, NOT raw #FF0000!)
    let (r, g, b) = px(70, 100);
    assert!(r > 220 && g > 100 && b > 100, "expected frosted glass overlay over red stripe, got RGB=({},{},{})", r, g, b);
    // At (105, 100) 5px outside RedStripe right edge (x=100) INSIDE GlassModal:
    // Backdrop blur spreads a soft red tint past x=100 so R > G!
    let (r2, g2, _b2) = px(105, 100);
    assert!(r2 > g2 + 8, "expected separable backdrop blur bleed past red edge, got R={} G={}", r2, g2);
}

#[test]
fn test_v05_e2e_slider_interaction_and_per_side_borders() {
    let id = TEST_COUNTER.fetch_add(1, Ordering::SeqCst);
    let tmp_bmp = std::env::temp_dir().join(format!(
        "genesis_v05_slider_border_{}_{}.bmp",
        std::process::id(),
        id
    ));
    let tmp_path_escaped = tmp_bmp.to_str().unwrap().replace('\\', "\\\\");
    let src = format!(
        r#"
style Canvas
  layout: col
  align: start
  pad: 20
  gap: 16
  bg: #FFFFFF
  grow: 1
end

style LeftAccentBox
  width: 160
  height: 40
  bg: #F8FAFC
  border_l: 4 #2563EB
end

style SliderTrack
  width: 200
  height: 24
  bg: #CBD5E1
end

fn main()
  # Frame 1 registers slider hitbox at x=20..220 (usable 28..212, center x=120 -> 0.5)
  ui_begin_frame(260.0, 160.0)
  ui_panel(Canvas) do
    ui_panel(LeftAccentBox) do end
    let v1 = ui_slider("s1", 0.2, SliderTrack, 0xFF2563EB, 0xFFFFFFFF)
    assert abs(v1 - 0.2) < 0.01
  end
  ui_end_frame()

  # Frame 2 drags slider to x=166 ((166 - 28) / 184 = 0.75!)
  ui_set_mouse(166.0, 86.0, true, true)
  ui_begin_frame(260.0, 160.0)
  ui_panel(Canvas) do
    ui_panel(LeftAccentBox) do end
    let v2 = ui_slider("s1", 0.2, SliderTrack, 0xFF2563EB, 0xFFFFFFFF)
    assert abs(v2 - 0.75) < 0.03
  end
  ui_end_frame()
  let ok = ui_render_bmp("{path}")
  assert ok
  println("V05_SLIDER_BORDER_OK")
end
"#,
        path = tmp_path_escaped
    );
    let (code, stdout, stderr) = run_genesis_source(&src, false);
    assert_eq!(code, 0, "stderr: {}", stderr);
    assert!(stdout.contains("V05_SLIDER_BORDER_OK"), "stdout: {}", stdout);

    let bytes = fs::read(&tmp_bmp).expect("read slider/border bmp");
    let _ = fs::remove_file(&tmp_bmp);
    let w: usize = 260;
    let h: usize = 160;
    let stride = (w * 3 + 3) & !3;
    let px = |x: usize, y: usize| -> (u8, u8, u8) {
        let off = 54 + (h - 1 - y) * stride + x * 3;
        (bytes[off + 2], bytes[off + 1], bytes[off])
    };
    // LeftAccentBox at x=20..180, y=20..60 has border_l=4 #2563EB (blue), NO border_r!
    let (lr, _lg, lb) = px(21, 40);
    let (rr, rg, rb) = px(178, 40);
    assert!(lb > 200 && lr < 80, "expected cobalt left border, got R={} B={}", lr, lb);
    assert!(rr > 240 && rg > 240 && rb > 240, "right edge must have NO border, got RGB=({},{},{})", rr, rg, rb);
}

#[test]
fn test_v05_e2e_std_ui_components_and_parity_showcase_bmp() {
    let id = TEST_COUNTER.fetch_add(1, Ordering::SeqCst);
    let tmp_bmp = std::env::temp_dir().join(format!(
        "genesis_v05_parity_{}_{}.bmp",
        std::process::id(),
        id
    ));
    let example = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/ui_html_css_parity.gen");
    let out = Command::new(genesis_bin())
        .args([
            "run",
            example.to_str().unwrap(),
            "--release",
            "--",
            "--screenshot",
            tmp_bmp.to_str().unwrap(),
        ])
        .output()
        .expect("run ui_html_css_parity.gen");
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("Theme:        Diamond Light"), "stdout: {}", stdout);
    let bytes = fs::read(&tmp_bmp).expect("read parity bmp");
    let _ = fs::remove_file(&tmp_bmp);
    assert_eq!(&bytes[0..2], b"BM");
    // 1440 * 900 * 3 + 54 = 3,888,054 bytes
    assert_eq!(bytes.len(), 3_888_054, "expected exact 1440x900 24-bit BMP size");
}

#[test]
fn test_v05_e2e_canvas_blit_key_down_str_fmt_and_parallel_omp() {
    let id = TEST_COUNTER.fetch_add(1, Ordering::SeqCst);
    let tmp_bmp = std::env::temp_dir().join(format!(
        "genesis_v05_blit_{}_{}.bmp",
        std::process::id(),
        id
    ));
    let tmp_src = std::env::temp_dir().join(format!(
        "genesis_v05_blit_{}_{}.gen",
        std::process::id(),
        id
    ));
    let tmp_path_escaped = tmp_bmp.to_str().unwrap().replace('\\', "\\\\");
    let src = format!(
        r#"
soa FrameBuf
  px: u32
end

style GlassHud
  position: absolute
  left: 20
  top: 20
  width: 120
  height: 40
  bg: #FFFFFFA0
  backdrop_blur: 6
  radius: 10
  z_index: 10
end

kernel fill_grad(fb: mut FrameBuf, w: i32, h: i32)
  for y in 0..h do
    for x in 0..w do
      let idx = y * w + x
      let r: u32 = ((x * 255) / w) as u32
      let b: u32 = ((y * 255) / h) as u32
      fb.px[idx] = 0xFF000000 | (r << 16) | (0x40 << 8) | b
    end
  end
end

fn main()
  assert str_from_int(42) == "42"
  assert str_from_float(3.14159, 2) == "3.14"
  assert not ui_key_down(87)

  arena a
    let fb = FrameBuf.alloc(a, 160 * 100)
    fill_grad(fb, 160, 100)
    ui_begin_frame(160.0, 100.0)
    ui_canvas_blit(fb.px, 160, 100)
    ui_panel(GlassHud) do
      ui_text(str_from_float(60.5, 1), GlassHud)
    end
    ui_end_frame()
    let ok = ui_render_bmp("{path}")
    assert ok
  end
  println("V05_BLIT_OMP_OK")
end
"#,
        path = tmp_path_escaped
    );
    fs::write(&tmp_src, &src).expect("write temp gen");
    let out = Command::new(genesis_bin())
        .args(["run", tmp_src.to_str().unwrap(), "--release", "--parallel"])
        .output()
        .expect("run --release --parallel");
    let _ = fs::remove_file(&tmp_src);
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("V05_BLIT_OMP_OK"), "stdout: {}", stdout);
    let bytes = fs::read(&tmp_bmp).expect("read blit bmp");
    let _ = fs::remove_file(&tmp_bmp);
    assert_eq!(&bytes[0..2], b"BM");
    assert_eq!(bytes.len(), 160 * 100 * 3 + 54);
    // Check bottom-right pixel (155, 95) has high R and high B from fill_grad kernel!
    let stride = (160 * 3 + 3) & !3;
    let off = 54 + (100 - 1 - 95) * stride + 155 * 3;
    let b = bytes[off];
    let r = bytes[off + 2];
    assert!(r > 230 && b > 230, "expected gradient blit pixel, got R={} B={}", r, b);
}






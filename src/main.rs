use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::{SystemTime, UNIX_EPOCH};

const VERSION: &str = "0.5.0";

fn print_usage() {
    println!(
        r#"Genesis Programming Language Compiler v{VERSION}

USAGE:
  genesis check <file.gen>                     Type-check, verify contracts & arena safety
  genesis ir <file.gen> [--opt]                Emit canonical 3-address SSA IR
  genesis emit-c <file.gen> [-o out.c] [--release]
                                               Emit standalone C17 source
  genesis emit-cuda <file.gen> [-o out.cu]     Emit coalesced GPU CUDA (.cu) kernels
  genesis build <file.gen> [-o out.exe] [--release]
                                               Compile to native executable
  genesis run <file.gen> [--release]           Build and execute immediately
  genesis --version | --help                   Show version or help"#
    );
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || args[0] == "--help" || args[0] == "-h" || args[0] == "help" {
        print_usage();
        return ExitCode::SUCCESS;
    }
    if args[0] == "--version" || args[0] == "-V" {
        println!("genesis {}", VERSION);
        return ExitCode::SUCCESS;
    }

    match run_cli(&args) {
        Ok(code) => code,
        Err(msg) => {
            eprintln!("error: {}", msg);
            ExitCode::FAILURE
        }
    }
}

fn run_cli(args: &[String]) -> Result<ExitCode, String> {
    let sub = args[0].as_str();
    let rest = &args[1..];

    let mut input_file: Option<PathBuf> = None;
    let mut output_file: Option<PathBuf> = None;
    let mut release = false;
    let mut parallel = false;
    let mut opt = false;
    let mut prog_args: Vec<String> = Vec::new();

    let mut i = 0;
    while i < rest.len() {
        match rest[i].as_str() {
            "--" => {
                prog_args.extend(rest[i + 1..].iter().cloned());
                break;
            }
            "--release" => release = true,
            "--parallel" | "--omp" => parallel = true,
            "--debug-contracts" => release = false,
            "--opt" => opt = true,
            "-o" | "--output" => {
                i += 1;
                if i >= rest.len() {
                    return Err("expected path after '-o'".to_string());
                }
                output_file = Some(PathBuf::from(&rest[i]));
            }
            flag if flag.starts_with('-') => {
                return Err(format!("unknown option '{}'", flag));
            }
            path => {
                if input_file.is_some() {
                    return Err(format!("unexpected extra argument '{}'", path));
                }
                input_file = Some(PathBuf::from(path));
            }
        }
        i += 1;
    }

    let input = input_file.ok_or_else(|| format!("missing input .gen file for '{}'", sub))?;

    match sub {
        "check" => {
            let typed = genesis::check_file(&input)
                .map_err(|e| format!("{}: {}", input.display(), e))?;
            println!(
                "OK: {} ({} structs, {} ref types, {} soa tables, {} styles, {} functions/kernels, gc={}, ui={})",
                input.display(),
                typed.structs.len(),
                typed.ref_structs.len(),
                typed.soas.len(),
                typed.styles.len(),
                typed.functions.len(),
                if typed.uses_gc { "enabled" } else { "zero-gc" },
                if typed.uses_ui { "enabled" } else { "none" }
            );
            Ok(ExitCode::SUCCESS)
        }
        "ir" => {
            let ir_mod = genesis::compile_file_to_ir(&input, opt)
                .map_err(|e| format!("{}: {}", input.display(), e))?;
            let text = format!("{}", ir_mod);
            if let Some(out) = output_file {
                fs::write(&out, &text)
                    .map_err(|e| format!("failed to write '{}': {}", out.display(), e))?;
            } else {
                print!("{}", text);
            }
            Ok(ExitCode::SUCCESS)
        }
        "emit-c" => {
            let c_code = genesis::compile_file_to_c(&input, release)
                .map_err(|e| format!("{}: {}", input.display(), e))?;
            if let Some(out) = output_file {
                fs::write(&out, &c_code)
                    .map_err(|e| format!("failed to write '{}': {}", out.display(), e))?;
            } else {
                print!("{}", c_code);
            }
            Ok(ExitCode::SUCCESS)
        }
        "emit-cuda" => {
            let cu_code = genesis::compile_file_to_cuda(&input)
                .map_err(|e| format!("{}: {}", input.display(), e))?;
            if let Some(out) = output_file {
                fs::write(&out, &cu_code)
                    .map_err(|e| format!("failed to write '{}': {}", out.display(), e))?;
            } else {
                print!("{}", cu_code);
            }
            Ok(ExitCode::SUCCESS)
        }
        "build" => {
            let c_code = genesis::compile_file_to_c(&input, release)
                .map_err(|e| format!("{}: {}", input.display(), e))?;
            let out_exe = output_file.unwrap_or_else(|| default_exe_path(&input));
            compile_c_to_native(&c_code, &out_exe, release, parallel)?;
            println!(
                "Built {} ({}{})",
                out_exe.display(),
                if release { "release" } else { "debug-contracts" },
                if parallel { ", parallel-omp" } else { "" }
            );
            Ok(ExitCode::SUCCESS)
        }
        "run" => {
            let c_code = genesis::compile_file_to_c(&input, release)
                .map_err(|e| format!("{}: {}", input.display(), e))?;
            let temp_dir = unique_temp_dir("genesis_run")?;
            let exe_name = if cfg!(windows) { "prog.exe" } else { "prog" };
            let out_exe = temp_dir.join(exe_name);
            let build_res = compile_c_to_native(&c_code, &out_exe, release, parallel);
            if let Err(e) = build_res {
                let _ = fs::remove_dir_all(&temp_dir);
                return Err(e);
            }
            let status = Command::new(&out_exe)
                .args(&prog_args)
                .status()
                .map_err(|e| format!("failed to execute '{}': {}", out_exe.display(), e));
            let _ = fs::remove_dir_all(&temp_dir);
            let status = status?;
            let code = status.code().unwrap_or(1);
            Ok(ExitCode::from(code as u8))
        }
        other => Err(format!(
            "unknown subcommand '{}' (run 'genesis --help' for usage)",
            other
        )),
    }
}

fn default_exe_path(input: &Path) -> PathBuf {
    let stem = input
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("out");
    let mut p = input.with_file_name(stem);
    if cfg!(windows) {
        p.set_extension("exe");
    }
    p
}

fn unique_temp_dir(prefix: &str) -> Result<PathBuf, String> {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = env::temp_dir().join(format!("{}_{}_{}", prefix, std::process::id(), nanos));
    fs::create_dir_all(&dir)
        .map_err(|e| format!("failed to create temp dir '{}': {}", dir.display(), e))?;
    Ok(dir)
}

pub fn compile_c_to_native(
    c_code: &str,
    out_exe: &Path,
    release: bool,
    parallel: bool,
) -> Result<(), String> {
    let temp_dir = unique_temp_dir("genesis_cc")?;
    let c_path = temp_dir.join("module.c");
    fs::write(&c_path, c_code)
        .map_err(|e| format!("failed to write temp C file: {}", e))?;

    if let Some(parent) = out_exe.parent() {
        if !parent.as_os_str().is_empty() {
            let _ = fs::create_dir_all(parent);
        }
    }

    let res = if cfg!(windows) {
        compile_windows(&c_path, out_exe, &temp_dir, release, parallel)
    } else {
        compile_unix(&c_path, out_exe, release, parallel)
    };

    let _ = fs::remove_dir_all(&temp_dir);
    res
}

fn compile_windows(
    c_path: &Path,
    out_exe: &Path,
    temp_dir: &Path,
    release: bool,
    parallel: bool,
) -> Result<(), String> {
    let obj_path = temp_dir.join("module.obj");

    // 1. Check if cl.exe is already directly available in PATH
    if command_exists("cl.exe") {
        let mut cmd = Command::new("cl.exe");
        cmd.arg("/nologo").arg("/std:c17").arg("/W3");
        if release {
            cmd.arg("/O2").arg("/arch:AVX2").arg("/DGEN_RELEASE");
        } else {
            cmd.arg("/Od");
        }
        if parallel {
            cmd.arg("/openmp").arg("/DGEN_PARALLEL_KERNELS");
        }
        cmd.arg(c_path)
            .arg(format!("/Fo:{}", obj_path.display()))
            .arg(format!("/Fe:{}", out_exe.display()));
        return run_cc_cmd(cmd, "cl.exe");
    }

    // 2. Discover Visual Studio vcvars64.bat (invoke via temp .bat to avoid cmd.exe quote escaping quirks)
    if let Some(vcvars) = find_vcvars64() {
        let opt_flags = match (release, parallel) {
            (true, true) => "/O2 /arch:AVX2 /DGEN_RELEASE /openmp /DGEN_PARALLEL_KERNELS",
            (true, false) => "/O2 /arch:AVX2 /DGEN_RELEASE",
            (false, true) => "/Od /openmp /DGEN_PARALLEL_KERNELS",
            (false, false) => "/Od",
        };
        let bat_path = temp_dir.join("gen_build.bat");
        let bat_contents = format!(
            "@echo off\r\ncall \"{}\" >nul\r\nif errorlevel 1 exit /b %errorlevel%\r\ncl /nologo /std:c17 /W3 {} \"{}\" /Fo:\"{}\" /Fe:\"{}\"\r\n",
            vcvars.display(),
            opt_flags,
            c_path.display(),
            obj_path.display(),
            out_exe.display()
        );
        fs::write(&bat_path, bat_contents)
            .map_err(|e| format!("failed to write temp MSVC build script: {}", e))?;
        let mut cmd = Command::new("cmd.exe");
        cmd.arg("/C").arg(&bat_path);
        return run_cc_cmd(cmd, "MSVC cl.exe (via vcvars64.bat)");
    }

    // 3. Fallback to clang or gcc on Windows
    if command_exists("clang") {
        return compile_with_gnu_cc("clang", c_path, out_exe, release, parallel);
    }
    if command_exists("gcc") {
        return compile_with_gnu_cc("gcc", c_path, out_exe, release, parallel);
    }

    Err("no C17 compiler found (checked MSVC cl.exe / vcvars64.bat, clang, gcc)".to_string())
}

fn compile_unix(
    c_path: &Path,
    out_exe: &Path,
    release: bool,
    parallel: bool,
) -> Result<(), String> {
    if command_exists("clang") {
        return compile_with_gnu_cc("clang", c_path, out_exe, release, parallel);
    }
    if command_exists("gcc") {
        return compile_with_gnu_cc("gcc", c_path, out_exe, release, parallel);
    }
    if command_exists("cc") {
        return compile_with_gnu_cc("cc", c_path, out_exe, release, parallel);
    }
    Err("no C17 compiler found (checked clang, gcc, cc)".to_string())
}

fn compile_with_gnu_cc(
    cc: &str,
    c_path: &Path,
    out_exe: &Path,
    release: bool,
    parallel: bool,
) -> Result<(), String> {
    let mut cmd = Command::new(cc);
    cmd.arg("-std=c17").arg("-Wall").arg("-Wextra");
    if release {
        cmd.arg("-O3").arg("-march=native").arg("-DGEN_RELEASE");
    } else {
        cmd.arg("-O0").arg("-g");
    }
    if parallel {
        cmd.arg("-fopenmp").arg("-DGEN_PARALLEL_KERNELS");
    }
    cmd.arg(c_path).arg("-o").arg(out_exe);
    if !cfg!(windows) {
        cmd.arg("-lm");
    }
    run_cc_cmd(cmd, cc)
}

fn run_cc_cmd(mut cmd: Command, label: &str) -> Result<(), String> {
    let output = cmd
        .output()
        .map_err(|e| format!("failed to launch {}: {}", label, e))?;
    if !output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "C compiler ({}) failed:\n{}{}",
            label, stdout, stderr
        ));
    }
    Ok(())
}

fn command_exists(name: &str) -> bool {
    let check = if cfg!(windows) { "where" } else { "which" };
    Command::new(check)
        .arg(name)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

fn find_vcvars64() -> Option<PathBuf> {
    if let Ok(env_path) = env::var("VCVARS64") {
        let p = PathBuf::from(env_path);
        if p.exists() {
            return Some(p);
        }
    }

    // Try vswhere.exe first
    let vswhere = Path::new(r"C:\Program Files (x86)\Microsoft Visual Studio\Installer\vswhere.exe");
    if vswhere.exists() {
        if let Ok(out) = Command::new(vswhere)
            .args([
                "-latest",
                "-products",
                "*",
                "-requires",
                "Microsoft.VisualStudio.Component.VC.Tools.x86.x64",
                "-property",
                "installationPath",
            ])
            .output()
        {
            if out.status.success() {
                let raw = String::from_utf8_lossy(&out.stdout);
                for line in raw.lines() {
                    let trimmed = line.trim();
                    if !trimmed.is_empty() {
                        let candidate = PathBuf::from(trimmed)
                            .join("VC")
                            .join("Auxiliary")
                            .join("Build")
                            .join("vcvars64.bat");
                        if candidate.exists() {
                            return Some(candidate);
                        }
                    }
                }
            }
        }
    }

    // Fallback well-known VS paths
    let roots = [
        r"C:\Program Files\Microsoft Visual Studio\2022",
        r"C:\Program Files (x86)\Microsoft Visual Studio\2022",
        r"C:\Program Files\Microsoft Visual Studio\2019",
        r"C:\Program Files (x86)\Microsoft Visual Studio\2019",
    ];
    let editions = ["BuildTools", "Community", "Professional", "Enterprise"];
    for root in &roots {
        for ed in &editions {
            let p = PathBuf::from(root)
                .join(ed)
                .join("VC")
                .join("Auxiliary")
                .join("Build")
                .join("vcvars64.bat");
            if p.exists() {
                return Some(p);
            }
        }
    }
    None
}

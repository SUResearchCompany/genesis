pub mod ast;
pub mod codegen_c;
pub mod codegen_cuda;
pub mod ir;
pub mod lexer;
pub mod parser;
pub mod sema;
pub mod ui_runtime;

use std::collections::HashSet;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub enum CompileError {
    Io(String),
    Lex(lexer::LexError),
    Parse(parser::ParseError),
    Sema(sema::SemaError),
}

impl fmt::Display for CompileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CompileError::Io(msg) => write!(f, "Import/IO error: {}", msg),
            CompileError::Lex(e) => write!(f, "{}", e),
            CompileError::Parse(e) => write!(f, "{}", e),
            CompileError::Sema(e) => write!(f, "{}", e),
        }
    }
}

impl std::error::Error for CompileError {}

/// Load a `.gen` entry file and recursively merge any deduplicated `import "rel/path.gen"` modules.
pub fn load_program_from_file(path: &Path) -> Result<ast::Program, CompileError> {
    let mut visited: HashSet<PathBuf> = HashSet::new();
    let mut merged_items: Vec<ast::Item> = Vec::new();
    load_module_recursive(path, &mut visited, &mut merged_items)?;
    Ok(ast::Program {
        items: merged_items,
    })
}

fn load_module_recursive(
    path: &Path,
    visited: &mut HashSet<PathBuf>,
    out_items: &mut Vec<ast::Item>,
) -> Result<(), CompileError> {
    let canon = fs::canonicalize(path).map_err(|e| {
        CompileError::Io(format!("failed to resolve '{}': {}", path.display(), e))
    })?;
    if !visited.insert(canon.clone()) {
        return Ok(());
    }
    let source = fs::read_to_string(&canon).map_err(|e| {
        CompileError::Io(format!("failed to read '{}': {}", canon.display(), e))
    })?;
    let tokens = lexer::lex(&source).map_err(CompileError::Lex)?;
    let program = parser::parse(&tokens).map_err(CompileError::Parse)?;

    let parent = canon.parent().unwrap_or_else(|| Path::new("."));
    let mut local_items = Vec::new();
    for item in program.items {
        match item {
            ast::Item::Import(rel_path, _span) => {
                let target = resolve_import_path(parent, &rel_path);
                load_module_recursive(&target, visited, out_items)?;
            }
            other => local_items.push(other),
        }
    }
    out_items.extend(local_items);
    Ok(())
}

fn resolve_import_path(parent: &Path, rel_path: &str) -> PathBuf {
    let direct = parent.join(rel_path);
    if direct.exists() {
        return direct;
    }
    // Walk up ancestor directories so `import "std/ui/themes.gen"` works from examples/ or nested subdirs
    let mut cur = parent.parent();
    while let Some(anc) = cur {
        let cand = anc.join(rel_path);
        if cand.exists() {
            return cand;
        }
        cur = anc.parent();
    }
    let cwd_cand = PathBuf::from(rel_path);
    if cwd_cand.exists() {
        return cwd_cand;
    }
    // Also check relative to the genesis binary's ancestor directories (e.g., target/release/genesis.exe -> repo root)
    if let Ok(exe) = std::env::current_exe() {
        let mut ecur = exe.parent();
        for _ in 0..4 {
            if let Some(dir) = ecur {
                let cand = dir.join(rel_path);
                if cand.exists() {
                    return cand;
                }
                ecur = dir.parent();
            }
        }
    }
    direct
}

/// Run Lexer + Parser + Semantic/Type/Arena-Escape Checker on in-memory Genesis source code.
pub fn check_source(source: &str) -> Result<sema::TypedProgram, CompileError> {
    let tokens = lexer::lex(source).map_err(CompileError::Lex)?;
    let program = parser::parse(&tokens).map_err(CompileError::Parse)?;
    let typed = sema::check(&program).map_err(CompileError::Sema)?;
    Ok(typed)
}

/// Check a Genesis entry file with multi-file `import "..."` resolution.
pub fn check_file(path: &Path) -> Result<sema::TypedProgram, CompileError> {
    let program = load_program_from_file(path)?;
    sema::check(&program).map_err(CompileError::Sema)
}

/// Compile Genesis source to canonical 3-address SSA IR (optionally optimized).
pub fn compile_to_ir(source: &str, optimize: bool) -> Result<ir::IrModule, CompileError> {
    let typed = check_source(source)?;
    let mut module = ir::lower_program(&typed);
    if optimize {
        ir::optimize_module(&mut module);
    }
    Ok(module)
}

/// Compile a Genesis file (with imports) to canonical 3-address SSA IR.
pub fn compile_file_to_ir(path: &Path, optimize: bool) -> Result<ir::IrModule, CompileError> {
    let typed = check_file(path)?;
    let mut module = ir::lower_program(&typed);
    if optimize {
        ir::optimize_module(&mut module);
    }
    Ok(module)
}

/// Compile Genesis source to standalone C17 code.
pub fn compile_to_c(source: &str, release: bool) -> Result<String, CompileError> {
    let typed = check_source(source)?;
    Ok(codegen_c::emit_c(&typed, release))
}

/// Compile a Genesis file (with imports) to standalone C17 code.
pub fn compile_file_to_c(path: &Path, release: bool) -> Result<String, CompileError> {
    let typed = check_file(path)?;
    Ok(codegen_c::emit_c(&typed, release))
}

/// Compile Genesis source to coalesced CUDA C++17 (`.cu`) code.
pub fn compile_to_cuda(source: &str) -> Result<String, CompileError> {
    let typed = check_source(source)?;
    Ok(codegen_cuda::emit_cuda(&typed))
}

/// Compile a Genesis file (with imports) to coalesced CUDA C++17 (`.cu`) code.
pub fn compile_file_to_cuda(path: &Path) -> Result<String, CompileError> {
    let typed = check_file(path)?;
    Ok(codegen_cuda::emit_cuda(&typed))
}

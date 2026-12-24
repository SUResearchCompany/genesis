use crate::ast::{BinaryOp, UnaryOp};
use crate::sema::*;
use std::collections::{HashMap, HashSet, VecDeque};
use std::fmt;

pub type ValueId = usize;
pub type BlockId = usize;

#[derive(Debug, Clone)]
pub struct IrModule {
    pub structs: Vec<(String, Vec<(String, Type)>)>,
    pub soas: Vec<(String, Vec<(String, Type)>)>,
    pub functions: Vec<IrFunction>,
    pub opt_stats: Option<OptStats>,
}

#[derive(Debug, Clone, Default)]
pub struct OptStats {
    pub folded: usize,
    pub algebraic: usize,
    pub cse_eliminated: usize,
    pub dce_removed: usize,
    pub cfg_simplified: usize,
}

#[derive(Debug, Clone)]
pub struct IrFunction {
    pub name: String,
    pub is_kernel: bool,
    pub params: Vec<(ValueId, String, bool, Type)>,
    pub ret_type: Type,
    pub blocks: Vec<IrBlock>,
    pub value_types: Vec<Type>,
}

#[derive(Debug, Clone)]
pub struct IrBlock {
    pub id: BlockId,
    pub instructions: Vec<IrInst>,
    pub terminator: IrTerminator,
}

#[derive(Debug, Clone)]
pub enum IrInst {
    Phi {
        dst: ValueId,
        ty: Type,
        incoming: Vec<(BlockId, ValueId)>,
    },
    ConstInt {
        dst: ValueId,
        ty: Type,
        val: i64,
    },
    ConstFloat {
        dst: ValueId,
        ty: Type,
        val: f64,
    },
    ConstBool {
        dst: ValueId,
        val: bool,
    },
    ConstStr {
        dst: ValueId,
        val: String,
    },
    ConstNil {
        dst: ValueId,
        ty: Type,
    },
    StyleRef {
        dst: ValueId,
        name: String,
    },
    Copy {
        dst: ValueId,
        ty: Type,
        src: ValueId,
    },
    Unary {
        dst: ValueId,
        ty: Type,
        op: UnaryOp,
        operand: ValueId,
    },
    Binary {
        dst: ValueId,
        ty: Type,
        op: BinaryOp,
        left: ValueId,
        right: ValueId,
    },
    Cast {
        dst: ValueId,
        from_ty: Type,
        to_ty: Type,
        src: ValueId,
    },
    StructInit {
        dst: ValueId,
        struct_name: String,
        args: Vec<ValueId>,
    },
    RefAlloc {
        dst: ValueId,
        ref_name: String,
        args: Vec<ValueId>,
    },
    FieldGet {
        dst: ValueId,
        ty: Type,
        object: ValueId,
        field: String,
    },
    FieldSet {
        dst: ValueId,
        ty: Type,
        object: ValueId,
        field: String,
        val: ValueId,
    },
    RefFieldSet {
        ty: Type,
        object: ValueId,
        field: String,
        val: ValueId,
    },
    IndexLoad {
        dst: ValueId,
        ty: Type,
        object: ValueId,
        index: ValueId,
    },
    IndexStore {
        ty: Type,
        object: ValueId,
        index: ValueId,
        val: ValueId,
    },
    ArenaEnter {
        name: String,
    },
    ArenaExit {
        name: String,
    },
    SoaAlloc {
        dst: ValueId,
        soa_name: String,
        arena_name: String,
        count: ValueId,
    },
    SoaLen {
        dst: ValueId,
        object: ValueId,
    },
    SoaCol {
        dst: ValueId,
        ty: Type,
        object: ValueId,
        field: String,
    },
    SoaLoad {
        dst: ValueId,
        ty: Type,
        object: ValueId,
        field: String,
        index: ValueId,
    },
    SoaStore {
        ty: Type,
        object: ValueId,
        field: String,
        index: ValueId,
        val: ValueId,
    },
    Call {
        dst: Option<ValueId>,
        ret_ty: Type,
        callee: String,
        args: Vec<ValueId>,
    },
    ContractCheck {
        kind: ContractKind,
        cond: ValueId,
        text: String,
        line: usize,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContractKind {
    Requires,
    Ensures,
    Invariant,
    Assert,
}

impl fmt::Display for ContractKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ContractKind::Requires => write!(f, "requires"),
            ContractKind::Ensures => write!(f, "ensures"),
            ContractKind::Invariant => write!(f, "invariant"),
            ContractKind::Assert => write!(f, "assert"),
        }
    }
}

#[derive(Debug, Clone)]
pub enum IrTerminator {
    Br(BlockId),
    Cbr {
        cond: ValueId,
        then_bb: BlockId,
        else_bb: BlockId,
    },
    Ret(Option<ValueId>),
    Unreachable,
}

impl IrInst {
    pub fn dst(&self) -> Option<ValueId> {
        match self {
            IrInst::Phi { dst, .. }
            | IrInst::ConstInt { dst, .. }
            | IrInst::ConstFloat { dst, .. }
            | IrInst::ConstBool { dst, .. }
            | IrInst::ConstStr { dst, .. }
            | IrInst::ConstNil { dst, .. }
            | IrInst::StyleRef { dst, .. }
            | IrInst::Copy { dst, .. }
            | IrInst::Unary { dst, .. }
            | IrInst::Binary { dst, .. }
            | IrInst::Cast { dst, .. }
            | IrInst::StructInit { dst, .. }
            | IrInst::RefAlloc { dst, .. }
            | IrInst::FieldGet { dst, .. }
            | IrInst::FieldSet { dst, .. }
            | IrInst::IndexLoad { dst, .. }
            | IrInst::SoaAlloc { dst, .. }
            | IrInst::SoaLen { dst, .. }
            | IrInst::SoaCol { dst, .. }
            | IrInst::SoaLoad { dst, .. } => Some(*dst),
            IrInst::Call { dst, .. } => *dst,
            IrInst::ArenaEnter { .. }
            | IrInst::ArenaExit { .. }
            | IrInst::RefFieldSet { .. }
            | IrInst::IndexStore { .. }
            | IrInst::SoaStore { .. }
            | IrInst::ContractCheck { .. } => None,
        }
    }

    pub fn is_pure(&self) -> bool {
        matches!(
            self,
            IrInst::Phi { .. }
                | IrInst::ConstInt { .. }
                | IrInst::ConstFloat { .. }
                | IrInst::ConstBool { .. }
                | IrInst::ConstStr { .. }
                | IrInst::ConstNil { .. }
                | IrInst::StyleRef { .. }
                | IrInst::Copy { .. }
                | IrInst::Unary { .. }
                | IrInst::Binary { .. }
                | IrInst::Cast { .. }
                | IrInst::StructInit { .. }
                | IrInst::FieldGet { .. }
                | IrInst::FieldSet { .. }
                | IrInst::IndexLoad { .. }
                | IrInst::SoaLen { .. }
                | IrInst::SoaCol { .. }
                | IrInst::SoaLoad { .. }
        )
    }

    fn visit_uses(&self, mut f: impl FnMut(ValueId)) {
        match self {
            IrInst::Phi { incoming, .. } => {
                for (_, v) in incoming {
                    f(*v);
                }
            }
            IrInst::ConstInt { .. }
            | IrInst::ConstFloat { .. }
            | IrInst::ConstBool { .. }
            | IrInst::ConstStr { .. }
            | IrInst::ConstNil { .. }
            | IrInst::StyleRef { .. }
            | IrInst::ArenaEnter { .. }
            | IrInst::ArenaExit { .. } => {}
            IrInst::Copy { src, .. } => f(*src),
            IrInst::Unary { operand, .. } => f(*operand),
            IrInst::Binary { left, right, .. } => {
                f(*left);
                f(*right);
            }
            IrInst::Cast { src, .. } => f(*src),
            IrInst::StructInit { args, .. } | IrInst::RefAlloc { args, .. } => {
                for a in args {
                    f(*a);
                }
            }
            IrInst::FieldGet { object, .. } => f(*object),
            IrInst::FieldSet { object, val, .. } | IrInst::RefFieldSet { object, val, .. } => {
                f(*object);
                f(*val);
            }
            IrInst::IndexLoad { object, index, .. } => {
                f(*object);
                f(*index);
            }
            IrInst::IndexStore {
                object, index, val, ..
            } => {
                f(*object);
                f(*index);
                f(*val);
            }
            IrInst::SoaAlloc { count, .. } => f(*count),
            IrInst::SoaLen { object, .. } | IrInst::SoaCol { object, .. } => f(*object),
            IrInst::SoaLoad { object, index, .. } => {
                f(*object);
                f(*index);
            }
            IrInst::SoaStore {
                object, index, val, ..
            } => {
                f(*object);
                f(*index);
                f(*val);
            }
            IrInst::Call { args, .. } => {
                for a in args {
                    f(*a);
                }
            }
            IrInst::ContractCheck { cond, .. } => f(*cond),
        }
    }

    fn remap_uses(&mut self, map: &HashMap<ValueId, ValueId>) {
        let rep = |v: &mut ValueId| {
            let mut cur = *v;
            let mut steps = 0;
            while let Some(&next) = map.get(&cur) {
                if next == cur || steps > 64 {
                    break;
                }
                cur = next;
                steps += 1;
            }
            *v = cur;
        };
        match self {
            IrInst::Phi { incoming, .. } => {
                for (_, v) in incoming {
                    rep(v);
                }
            }
            IrInst::ConstInt { .. }
            | IrInst::ConstFloat { .. }
            | IrInst::ConstBool { .. }
            | IrInst::ConstStr { .. }
            | IrInst::ConstNil { .. }
            | IrInst::StyleRef { .. }
            | IrInst::ArenaEnter { .. }
            | IrInst::ArenaExit { .. } => {}
            IrInst::Copy { src, .. } => rep(src),
            IrInst::Unary { operand, .. } => rep(operand),
            IrInst::Binary { left, right, .. } => {
                rep(left);
                rep(right);
            }
            IrInst::Cast { src, .. } => rep(src),
            IrInst::StructInit { args, .. } | IrInst::RefAlloc { args, .. } => {
                for a in args {
                    rep(a);
                }
            }
            IrInst::FieldGet { object, .. } => rep(object),
            IrInst::FieldSet { object, val, .. } | IrInst::RefFieldSet { object, val, .. } => {
                rep(object);
                rep(val);
            }
            IrInst::IndexLoad { object, index, .. } => {
                rep(object);
                rep(index);
            }
            IrInst::IndexStore {
                object, index, val, ..
            } => {
                rep(object);
                rep(index);
                rep(val);
            }
            IrInst::SoaAlloc { count, .. } => rep(count),
            IrInst::SoaLen { object, .. } | IrInst::SoaCol { object, .. } => rep(object),
            IrInst::SoaLoad { object, index, .. } => {
                rep(object);
                rep(index);
            }
            IrInst::SoaStore {
                object, index, val, ..
            } => {
                rep(object);
                rep(index);
                rep(val);
            }
            IrInst::Call { args, .. } => {
                for a in args {
                    rep(a);
                }
            }
            IrInst::ContractCheck { cond, .. } => rep(cond),
        }
    }
}

impl IrTerminator {
    fn visit_uses(&self, mut f: impl FnMut(ValueId)) {
        match self {
            IrTerminator::Br(_) | IrTerminator::Unreachable => {}
            IrTerminator::Cbr { cond, .. } => f(*cond),
            IrTerminator::Ret(Some(v)) => f(*v),
            IrTerminator::Ret(None) => {}
        }
    }

    fn remap_uses(&mut self, map: &HashMap<ValueId, ValueId>) {
        let rep = |v: &mut ValueId| {
            let mut cur = *v;
            let mut steps = 0;
            while let Some(&next) = map.get(&cur) {
                if next == cur || steps > 64 {
                    break;
                }
                cur = next;
                steps += 1;
            }
            *v = cur;
        };
        match self {
            IrTerminator::Br(_) | IrTerminator::Unreachable | IrTerminator::Ret(None) => {}
            IrTerminator::Cbr { cond, .. } => rep(cond),
            IrTerminator::Ret(Some(v)) => rep(v),
        }
    }

    fn successors(&self) -> Vec<BlockId> {
        match self {
            IrTerminator::Br(b) => vec![*b],
            IrTerminator::Cbr {
                then_bb, else_bb, ..
            } => vec![*then_bb, *else_bb],
            IrTerminator::Ret(_) | IrTerminator::Unreachable => Vec::new(),
        }
    }
}

// ============================================================
// Lowering TypedProgram -> Canonical 3-Address SSA GenesisIR
// ============================================================

pub fn lower_program(program: &TypedProgram) -> IrModule {
    let structs = program
        .structs
        .iter()
        .map(|s| {
            (
                s.name.clone(),
                s.fields
                    .iter()
                    .map(|f| (f.name.clone(), f.ty.clone()))
                    .collect(),
            )
        })
        .collect();
    let soas = program
        .soas
        .iter()
        .map(|s| {
            (
                s.name.clone(),
                s.fields
                    .iter()
                    .map(|f| (f.name.clone(), f.ty.clone()))
                    .collect(),
            )
        })
        .collect();

    let mut functions = Vec::with_capacity(program.functions.len());
    for f in &program.functions {
        let builder = FnIrBuilder::new(f);
        functions.push(builder.build());
    }

    IrModule {
        structs,
        soas,
        functions,
        opt_stats: None,
    }
}

struct LoopContext {
    header_bb: BlockId,
    exit_bb: BlockId,
    /// Phis in header_bb: (var_name, phi_inst_idx_in_header_bb)
    header_phis: Vec<(String, usize)>,
    /// Environments exiting via break: (pred_bb, env)
    break_envs: Vec<(BlockId, HashMap<String, ValueId>)>,
    /// Enclosing arenas count at loop entry (for cleanup on break/continue)
    arena_depth: usize,
}

struct FnIrBuilder<'a> {
    func: &'a TypedFnDef,
    blocks: Vec<IrBlock>,
    value_types: Vec<Type>,
    cur_bb: BlockId,
    terminated: bool,
    env: HashMap<String, ValueId>,
    var_types: HashMap<String, Type>,
    active_arenas: Vec<String>,
    loop_stack: Vec<LoopContext>,
}

impl<'a> FnIrBuilder<'a> {
    fn new(func: &'a TypedFnDef) -> Self {
        Self {
            func,
            blocks: Vec::new(),
            value_types: Vec::new(),
            cur_bb: 0,
            terminated: false,
            env: HashMap::new(),
            var_types: HashMap::new(),
            active_arenas: Vec::new(),
            loop_stack: Vec::new(),
        }
    }

    fn new_value(&mut self, ty: Type) -> ValueId {
        let id = self.value_types.len();
        self.value_types.push(ty);
        id
    }

    fn new_block(&mut self) -> BlockId {
        let id = self.blocks.len();
        self.blocks.push(IrBlock {
            id,
            instructions: Vec::new(),
            terminator: IrTerminator::Unreachable,
        });
        id
    }

    fn switch_to(&mut self, bb: BlockId) {
        self.cur_bb = bb;
        self.terminated = false;
    }

    fn emit(&mut self, inst: IrInst) {
        if !self.terminated {
            self.blocks[self.cur_bb].instructions.push(inst);
        }
    }

    fn terminate(&mut self, term: IrTerminator) {
        if !self.terminated {
            self.blocks[self.cur_bb].terminator = term;
            self.terminated = true;
        }
    }

    fn build(mut self) -> IrFunction {
        let entry = self.new_block();
        self.switch_to(entry);

        let mut ir_params = Vec::new();
        for p in &self.func.params {
            let vid = self.new_value(p.ty.clone());
            self.env.insert(p.name.clone(), vid);
            self.var_types.insert(p.name.clone(), p.ty.clone());
            ir_params.push((vid, p.name.clone(), p.is_mut, p.ty.clone()));
        }

        // Emit entry requires contracts
        for req in &self.func.requires {
            let cond = self.lower_expr(&req.expr);
            self.emit(IrInst::ContractCheck {
                kind: ContractKind::Requires,
                cond,
                text: req.text.clone(),
                line: req.span.line,
            });
        }

        // Lower body
        for s in &self.func.body {
            if self.terminated {
                break;
            }
            self.lower_stmt(s);
        }

        // Implicit void return at function end
        if !self.terminated {
            self.emit_ensures(None);
            self.terminate(IrTerminator::Ret(None));
        }

        let mut func = IrFunction {
            name: self.func.name.clone(),
            is_kernel: self.func.is_kernel,
            params: ir_params,
            ret_type: self.func.ret_type.clone(),
            blocks: self.blocks,
            value_types: self.value_types,
        };
        prune_unreachable_blocks(&mut func, &mut OptStats::default());
        func
    }

    fn emit_ensures(&mut self, ret_val: Option<ValueId>) {
        if self.func.ensures.is_empty() {
            return;
        }
        let saved_result = self.env.get("result").copied();
        if let Some(rv) = ret_val {
            self.env.insert("result".to_string(), rv);
            self.var_types
                .insert("result".to_string(), self.func.ret_type.clone());
        }
        for ens in &self.func.ensures {
            let cond = self.lower_expr(&ens.expr);
            self.emit(IrInst::ContractCheck {
                kind: ContractKind::Ensures,
                cond,
                text: ens.text.clone(),
                line: ens.span.line,
            });
        }
        if let Some(prev) = saved_result {
            self.env.insert("result".to_string(), prev);
        } else {
            self.env.remove("result");
        }
    }

    fn emit_arena_exits_down_to(&mut self, target_depth: usize) {
        for name in self.active_arenas[target_depth..].iter().rev().cloned().collect::<Vec<_>>() {
            self.emit(IrInst::ArenaExit { name });
        }
    }

    fn lower_stmt(&mut self, stmt: &TypedStmt) {
        if self.terminated {
            return;
        }
        match &stmt.kind {
            TypedStmtKind::Let {
                name, ty, value, ..
            } => {
                let val = self.lower_expr(value);
                self.env.insert(name.clone(), val);
                self.var_types.insert(name.clone(), ty.clone());
            }
            TypedStmtKind::Assign { target, value } => {
                let val = self.lower_expr(value);
                match target {
                    TypedAssignTarget::Var { name, .. } => {
                        self.env.insert(name.clone(), val);
                    }
                    TypedAssignTarget::Field {
                        base,
                        field,
                        ..
                    } => {
                        let obj = self.env[base];
                        let obj_ty = self.var_types[base].clone();
                        let dst = self.new_value(obj_ty.clone());
                        self.emit(IrInst::FieldSet {
                            dst,
                            ty: obj_ty,
                            object: obj,
                            field: field.clone(),
                            val,
                        });
                        self.env.insert(base.clone(), dst);
                    }
                    TypedAssignTarget::RefField {
                        base,
                        field,
                        field_ty,
                        ..
                    } => {
                        let obj = self.env[base];
                        self.emit(IrInst::RefFieldSet {
                            ty: field_ty.clone(),
                            object: obj,
                            field: field.clone(),
                            val,
                        });
                    }
                    TypedAssignTarget::Index {
                        base,
                        index,
                        elem_ty,
                        ..
                    } => {
                        let obj = self.env[base];
                        let idx = self.lower_expr(index);
                        self.emit(IrInst::IndexStore {
                            ty: elem_ty.clone(),
                            object: obj,
                            index: idx,
                            val,
                        });
                    }
                    TypedAssignTarget::SoaIndex {
                        base,
                        field,
                        index,
                        elem_ty,
                        ..
                    } => {
                        let obj = self.env[base];
                        let idx = self.lower_expr(index);
                        self.emit(IrInst::SoaStore {
                            ty: elem_ty.clone(),
                            object: obj,
                            field: field.clone(),
                            index: idx,
                            val,
                        });
                    }
                }
            }
            TypedStmtKind::If {
                cond,
                then_body,
                elsif_branches,
                else_body,
            } => {
                self.lower_if(cond, then_body, elsif_branches, else_body.as_deref());
            }
            TypedStmtKind::While {
                cond,
                invariants,
                body,
            } => {
                self.lower_while(cond, invariants, body);
            }
            TypedStmtKind::For {
                var,
                var_ty,
                start,
                end,
                invariants,
                body,
            } => {
                self.lower_for(var, var_ty, start, end, invariants, body);
            }
            TypedStmtKind::Settle {
                var,
                var_ty,
                start,
                end,
                until,
                invariants,
                body,
            } => {
                self.lower_settle(var, var_ty, start, end, until, invariants, body);
            }
            TypedStmtKind::Arena { name, body } => {
                self.emit(IrInst::ArenaEnter { name: name.clone() });
                self.active_arenas.push(name.clone());
                for s in body {
                    if self.terminated {
                        break;
                    }
                    self.lower_stmt(s);
                }
                self.active_arenas.pop();
                if !self.terminated {
                    self.emit(IrInst::ArenaExit { name: name.clone() });
                }
            }
            TypedStmtKind::UiPanel { style, body } => {
                let sv = self.lower_expr(style);
                self.emit(IrInst::Call {
                    dst: None,
                    ret_ty: Type::Void,
                    callee: "builtin.ui_begin".to_string(),
                    args: vec![sv],
                });
                for s in body {
                    if self.terminated {
                        break;
                    }
                    self.lower_stmt(s);
                }
                if !self.terminated {
                    self.emit(IrInst::Call {
                        dst: None,
                        ret_ty: Type::Void,
                        callee: "builtin.ui_end".to_string(),
                        args: Vec::new(),
                    });
                }
            }
            TypedStmtKind::Return { value } => {
                let rv = value.as_ref().map(|e| self.lower_expr(e));
                self.emit_ensures(rv);
                self.emit_arena_exits_down_to(0);
                self.terminate(IrTerminator::Ret(rv));
            }
            TypedStmtKind::Break => {
                let (exit_bb, target_depth) = {
                    let ctx = self.loop_stack.last().expect("break inside loop");
                    (ctx.exit_bb, ctx.arena_depth)
                };
                self.emit_arena_exits_down_to(target_depth);
                let pred = self.cur_bb;
                let snap = self.env.clone();
                self.loop_stack
                    .last_mut()
                    .unwrap()
                    .break_envs
                    .push((pred, snap));
                self.terminate(IrTerminator::Br(exit_bb));
            }
            TypedStmtKind::Continue => {
                let (header_bb, phis, target_depth) = {
                    let ctx = self.loop_stack.last().expect("continue inside loop");
                    (ctx.header_bb, ctx.header_phis.clone(), ctx.arena_depth)
                };
                self.emit_arena_exits_down_to(target_depth);
                let pred = self.cur_bb;
                for (vname, phi_idx) in phis {
                    if let Some(&val) = self.env.get(&vname) {
                        if let IrInst::Phi { incoming, .. } =
                            &mut self.blocks[header_bb].instructions[phi_idx]
                        {
                            incoming.push((pred, val));
                        }
                    }
                }
                self.terminate(IrTerminator::Br(header_bb));
            }
            TypedStmtKind::Assert { cond, text } => {
                let c = self.lower_expr(cond);
                self.emit(IrInst::ContractCheck {
                    kind: ContractKind::Assert,
                    cond: c,
                    text: text.clone(),
                    line: stmt.span.line,
                });
            }
            TypedStmtKind::ExprStmt { expr } => {
                self.lower_expr(expr);
            }
        }
    }

    fn lower_if(
        &mut self,
        cond: &TypedExpr,
        then_body: &[TypedStmt],
        elsif_branches: &[(TypedExpr, Vec<TypedStmt>)],
        else_body: Option<&[TypedStmt]>,
    ) {
        let pre_env = self.env.clone();
        let merge_bb = self.new_block();
        let mut incoming_envs: Vec<(BlockId, HashMap<String, ValueId>)> = Vec::new();

        // Collect all conditional branches: [(cond, body), ...]
        let mut cond_branches: Vec<(&TypedExpr, &[TypedStmt])> = Vec::new();
        cond_branches.push((cond, then_body));
        for (ec, eb) in elsif_branches {
            cond_branches.push((ec, eb.as_slice()));
        }

        for (idx, (bcond, bbody)) in cond_branches.iter().enumerate() {
            self.env = pre_env.clone();
            let cval = self.lower_expr(bcond);
            let then_bb = self.new_block();
            let next_bb = if idx + 1 < cond_branches.len() || else_body.is_some() {
                self.new_block()
            } else {
                // False path flows straight to merge with pre_env
                incoming_envs.push((self.cur_bb, pre_env.clone()));
                merge_bb
            };
            self.terminate(IrTerminator::Cbr {
                cond: cval,
                then_bb,
                else_bb: next_bb,
            });

            // Lower then branch
            self.switch_to(then_bb);
            self.env = pre_env.clone();
            for s in *bbody {
                if self.terminated {
                    break;
                }
                self.lower_stmt(s);
            }
            if !self.terminated {
                incoming_envs.push((self.cur_bb, self.env.clone()));
                self.terminate(IrTerminator::Br(merge_bb));
            }

            if next_bb != merge_bb {
                self.switch_to(next_bb);
            }
        }

        if let Some(eb) = else_body {
            self.env = pre_env.clone();
            for s in eb {
                if self.terminated {
                    break;
                }
                self.lower_stmt(s);
            }
            if !self.terminated {
                incoming_envs.push((self.cur_bb, self.env.clone()));
                self.terminate(IrTerminator::Br(merge_bb));
            }
        }

        self.switch_to(merge_bb);
        if incoming_envs.is_empty() {
            self.terminated = true;
            self.blocks[merge_bb].terminator = IrTerminator::Unreachable;
            return;
        }

        self.merge_envs_with_phis(&pre_env, &incoming_envs);
    }

    fn lower_while(
        &mut self,
        cond: &TypedExpr,
        invariants: &[TypedContract],
        body: &[TypedStmt],
    ) {
        let mut mutated = HashSet::new();
        collect_mutated_vars(body, &mut mutated);
        let mut live_mutated: Vec<String> = mutated
            .into_iter()
            .filter(|v| self.env.contains_key(v))
            .collect();
        live_mutated.sort();

        let preheader_bb = self.cur_bb;
        let header_bb = self.new_block();
        let body_bb = self.new_block();
        let exit_bb = self.new_block();

        self.terminate(IrTerminator::Br(header_bb));
        self.switch_to(header_bb);

        let mut header_phis = Vec::new();
        for vname in &live_mutated {
            let init_val = self.env[vname];
            let vty = self.var_types[vname].clone();
            let phi_dst = self.new_value(vty.clone());
            let phi_idx = self.blocks[header_bb].instructions.len();
            self.emit(IrInst::Phi {
                dst: phi_dst,
                ty: vty,
                incoming: vec![(preheader_bb, init_val)],
            });
            self.env.insert(vname.clone(), phi_dst);
            header_phis.push((vname.clone(), phi_idx));
        }

        for inv in invariants {
            let c = self.lower_expr(&inv.expr);
            self.emit(IrInst::ContractCheck {
                kind: ContractKind::Invariant,
                cond: c,
                text: inv.text.clone(),
                line: inv.span.line,
            });
        }

        let header_env = self.env.clone();
        let cval = self.lower_expr(cond);
        let cond_bb = self.cur_bb;
        self.terminate(IrTerminator::Cbr {
            cond: cval,
            then_bb: body_bb,
            else_bb: exit_bb,
        });

        self.loop_stack.push(LoopContext {
            header_bb,
            exit_bb,
            header_phis: header_phis.clone(),
            break_envs: Vec::new(),
            arena_depth: self.active_arenas.len(),
        });

        self.switch_to(body_bb);
        for s in body {
            if self.terminated {
                break;
            }
            self.lower_stmt(s);
        }

        if !self.terminated {
            let latch_bb = self.cur_bb;
            for (vname, phi_idx) in &header_phis {
                if let Some(&val) = self.env.get(vname) {
                    if let IrInst::Phi { incoming, .. } =
                        &mut self.blocks[header_bb].instructions[*phi_idx]
                    {
                        incoming.push((latch_bb, val));
                    }
                }
            }
            self.terminate(IrTerminator::Br(header_bb));
        }

        let ctx = self.loop_stack.pop().unwrap();
        self.switch_to(exit_bb);
        let mut exit_envs = vec![(cond_bb, header_env.clone())];
        exit_envs.extend(ctx.break_envs);
        self.merge_envs_with_phis(&header_env, &exit_envs);
    }

    fn lower_for(
        &mut self,
        var: &str,
        var_ty: &Type,
        start: &TypedExpr,
        end: &TypedExpr,
        invariants: &[TypedContract],
        body: &[TypedStmt],
    ) {
        let start_val = self.lower_expr(start);
        let end_val = self.lower_expr(end);

        let mut mutated = HashSet::new();
        collect_mutated_vars(body, &mut mutated);
        let mut live_mutated: Vec<String> = mutated
            .into_iter()
            .filter(|v| self.env.contains_key(v) && v != var)
            .collect();
        live_mutated.sort();

        let preheader_bb = self.cur_bb;
        let header_bb = self.new_block();
        let body_bb = self.new_block();
        let exit_bb = self.new_block();

        self.terminate(IrTerminator::Br(header_bb));
        self.switch_to(header_bb);

        // Induction variable phi
        let iv_phi = self.new_value(var_ty.clone());
        let iv_phi_idx = self.blocks[header_bb].instructions.len();
        self.emit(IrInst::Phi {
            dst: iv_phi,
            ty: var_ty.clone(),
            incoming: vec![(preheader_bb, start_val)],
        });
        let saved_var = self.env.insert(var.to_string(), iv_phi);
        let saved_var_ty = self.var_types.insert(var.to_string(), var_ty.clone());

        // Loop-carried mutated variable phis
        let mut header_phis = Vec::new();
        for vname in &live_mutated {
            let init_val = self.env[vname];
            let vty = self.var_types[vname].clone();
            let phi_dst = self.new_value(vty.clone());
            let phi_idx = self.blocks[header_bb].instructions.len();
            self.emit(IrInst::Phi {
                dst: phi_dst,
                ty: vty,
                incoming: vec![(preheader_bb, init_val)],
            });
            self.env.insert(vname.clone(), phi_dst);
            header_phis.push((vname.clone(), phi_idx));
        }

        let cmp_dst = self.new_value(Type::Bool);
        self.emit(IrInst::Binary {
            dst: cmp_dst,
            ty: Type::Bool,
            op: BinaryOp::Lt,
            left: iv_phi,
            right: end_val,
        });
        let header_env = self.env.clone();
        self.terminate(IrTerminator::Cbr {
            cond: cmp_dst,
            then_bb: body_bb,
            else_bb: exit_bb,
        });

        // Lower loop body: `iv` is immutable so `iv_next = iv_phi + 1` dominates all `continue`s.
        self.switch_to(body_bb);
        for inv in invariants {
            let c = self.lower_expr(&inv.expr);
            self.emit(IrInst::ContractCheck {
                kind: ContractKind::Invariant,
                cond: c,
                text: inv.text.clone(),
                line: inv.span.line,
            });
        }

        let one_val = self.new_value(var_ty.clone());
        self.emit(IrInst::ConstInt {
            dst: one_val,
            ty: var_ty.clone(),
            val: 1,
        });
        let iv_next = self.new_value(var_ty.clone());
        self.emit(IrInst::Binary {
            dst: iv_next,
            ty: var_ty.clone(),
            op: BinaryOp::Add,
            left: iv_phi,
            right: one_val,
        });

        // Include iv_next under a hidden key so `continue` also patches iv_phi!
        let iv_next_key = format!("__iv_next_{}", iv_phi);
        self.env.insert(iv_next_key.clone(), iv_next);
        let mut all_header_phis = header_phis.clone();
        all_header_phis.push((iv_next_key.clone(), iv_phi_idx));

        self.loop_stack.push(LoopContext {
            header_bb,
            exit_bb,
            header_phis: all_header_phis.clone(),
            break_envs: Vec::new(),
            arena_depth: self.active_arenas.len(),
        });

        for s in body {
            if self.terminated {
                break;
            }
            self.lower_stmt(s);
        }

        if !self.terminated {
            let back_bb = self.cur_bb;
            for (vname, phi_idx) in &all_header_phis {
                if let Some(&val) = self.env.get(vname) {
                    if let IrInst::Phi { incoming, .. } =
                        &mut self.blocks[header_bb].instructions[*phi_idx]
                    {
                        incoming.push((back_bb, val));
                    }
                }
            }
            self.terminate(IrTerminator::Br(header_bb));
        }

        let ctx = self.loop_stack.pop().unwrap();
        self.switch_to(exit_bb);
        let mut exit_envs = vec![(header_bb, header_env.clone())];
        exit_envs.extend(ctx.break_envs);
        self.merge_envs_with_phis(&header_env, &exit_envs);

        // Restore outer shadowing for `var` and clean up hidden key
        self.env.remove(&iv_next_key);
        if let Some(prev) = saved_var {
            self.env.insert(var.to_string(), prev);
        } else {
            self.env.remove(var);
        }
        if let Some(prev_ty) = saved_var_ty {
            self.var_types.insert(var.to_string(), prev_ty);
        } else {
            self.var_types.remove(var);
        }
    }

    fn lower_settle(
        &mut self,
        var: &str,
        var_ty: &Type,
        start: &TypedExpr,
        end: &TypedExpr,
        until: &TypedExpr,
        invariants: &[TypedContract],
        body: &[TypedStmt],
    ) {
        let start_val = self.lower_expr(start);
        let end_val = self.lower_expr(end);

        let mut mutated = HashSet::new();
        collect_mutated_vars(body, &mut mutated);
        let mut live_mutated: Vec<String> = mutated
            .into_iter()
            .filter(|v| self.env.contains_key(v) && v != var)
            .collect();
        live_mutated.sort();

        let preheader_bb = self.cur_bb;
        let header_bb = self.new_block();
        let body_bb = self.new_block();
        let exit_bb = self.new_block();

        self.terminate(IrTerminator::Br(header_bb));
        self.switch_to(header_bb);

        let iv_phi = self.new_value(var_ty.clone());
        let iv_phi_idx = self.blocks[header_bb].instructions.len();
        self.emit(IrInst::Phi {
            dst: iv_phi,
            ty: var_ty.clone(),
            incoming: vec![(preheader_bb, start_val)],
        });
        let saved_var = self.env.insert(var.to_string(), iv_phi);
        let saved_var_ty = self.var_types.insert(var.to_string(), var_ty.clone());

        let mut header_phis = Vec::new();
        for vname in &live_mutated {
            let init_val = self.env[vname];
            let vty = self.var_types[vname].clone();
            let phi_dst = self.new_value(vty.clone());
            let phi_idx = self.blocks[header_bb].instructions.len();
            self.emit(IrInst::Phi {
                dst: phi_dst,
                ty: vty,
                incoming: vec![(preheader_bb, init_val)],
            });
            self.env.insert(vname.clone(), phi_dst);
            header_phis.push((vname.clone(), phi_idx));
        }

        let cmp_dst = self.new_value(Type::Bool);
        self.emit(IrInst::Binary {
            dst: cmp_dst,
            ty: Type::Bool,
            op: BinaryOp::Lt,
            left: iv_phi,
            right: end_val,
        });
        let header_env = self.env.clone();
        self.terminate(IrTerminator::Cbr {
            cond: cmp_dst,
            then_bb: body_bb,
            else_bb: exit_bb,
        });

        self.switch_to(body_bb);
        for inv in invariants {
            let c = self.lower_expr(&inv.expr);
            self.emit(IrInst::ContractCheck {
                kind: ContractKind::Invariant,
                cond: c,
                text: inv.text.clone(),
                line: inv.span.line,
            });
        }

        let one_val = self.new_value(var_ty.clone());
        self.emit(IrInst::ConstInt {
            dst: one_val,
            ty: var_ty.clone(),
            val: 1,
        });
        let iv_next = self.new_value(var_ty.clone());
        self.emit(IrInst::Binary {
            dst: iv_next,
            ty: var_ty.clone(),
            op: BinaryOp::Add,
            left: iv_phi,
            right: one_val,
        });

        let iv_next_key = format!("__iv_next_{}", iv_phi);
        self.env.insert(iv_next_key.clone(), iv_next);
        let mut all_header_phis = header_phis.clone();
        all_header_phis.push((iv_next_key.clone(), iv_phi_idx));

        self.loop_stack.push(LoopContext {
            header_bb,
            exit_bb,
            header_phis: all_header_phis.clone(),
            break_envs: Vec::new(),
            arena_depth: self.active_arenas.len(),
        });

        for s in body {
            if self.terminated {
                break;
            }
            self.lower_stmt(s);
        }

        let mut exit_envs = vec![(header_bb, header_env.clone())];
        if !self.terminated {
            let until_val = self.lower_expr(until);
            let back_bb = self.cur_bb;
            for (vname, phi_idx) in &all_header_phis {
                if let Some(&val) = self.env.get(vname) {
                    if let IrInst::Phi { incoming, .. } =
                        &mut self.blocks[header_bb].instructions[*phi_idx]
                    {
                        incoming.push((back_bb, val));
                    }
                }
            }
            exit_envs.push((back_bb, self.env.clone()));
            self.terminate(IrTerminator::Cbr {
                cond: until_val,
                then_bb: exit_bb,
                else_bb: header_bb,
            });
        }

        let ctx = self.loop_stack.pop().unwrap();
        self.switch_to(exit_bb);
        exit_envs.extend(ctx.break_envs);
        self.merge_envs_with_phis(&header_env, &exit_envs);

        self.env.remove(&iv_next_key);
        if let Some(prev) = saved_var {
            self.env.insert(var.to_string(), prev);
        } else {
            self.env.remove(var);
        }
        if let Some(prev_ty) = saved_var_ty {
            self.var_types.insert(var.to_string(), prev_ty);
        } else {
            self.var_types.remove(var);
        }
    }

    fn merge_envs_with_phis(
        &mut self,
        base_env: &HashMap<String, ValueId>,
        incoming_envs: &[(BlockId, HashMap<String, ValueId>)],
    ) {
        let mut keys: Vec<String> = base_env.keys().cloned().collect();
        keys.sort();
        self.env = base_env.clone();

        for name in keys {
            let mut vals: Vec<(BlockId, ValueId)> = Vec::new();
            for (pred_bb, env_map) in incoming_envs {
                if let Some(&v) = env_map.get(&name) {
                    vals.push((*pred_bb, v));
                }
            }
            if vals.is_empty() {
                continue;
            }
            let first_val = vals[0].1;
            if vals.iter().all(|(_, v)| *v == first_val) {
                self.env.insert(name, first_val);
            } else {
                let vty = self.var_types[&name].clone();
                let dst = self.new_value(vty.clone());
                self.emit(IrInst::Phi {
                    dst,
                    ty: vty,
                    incoming: vals,
                });
                self.env.insert(name, dst);
            }
        }
    }

    fn lower_expr(&mut self, expr: &TypedExpr) -> ValueId {
        match &expr.kind {
            TypedExprKind::IntLit(v) => {
                let dst = self.new_value(expr.ty.clone());
                self.emit(IrInst::ConstInt {
                    dst,
                    ty: expr.ty.clone(),
                    val: *v,
                });
                dst
            }
            TypedExprKind::FloatLit(v) => {
                let dst = self.new_value(expr.ty.clone());
                self.emit(IrInst::ConstFloat {
                    dst,
                    ty: expr.ty.clone(),
                    val: *v,
                });
                dst
            }
            TypedExprKind::BoolLit(b) => {
                let dst = self.new_value(Type::Bool);
                self.emit(IrInst::ConstBool { dst, val: *b });
                dst
            }
            TypedExprKind::StrLit(s) => {
                let dst = self.new_value(Type::Str);
                self.emit(IrInst::ConstStr {
                    dst,
                    val: s.clone(),
                });
                dst
            }
            TypedExprKind::Nil => {
                let dst = self.new_value(expr.ty.clone());
                self.emit(IrInst::ConstNil {
                    dst,
                    ty: expr.ty.clone(),
                });
                dst
            }
            TypedExprKind::StyleRef(name) => {
                let dst = self.new_value(Type::Style);
                self.emit(IrInst::StyleRef {
                    dst,
                    name: name.clone(),
                });
                dst
            }
            TypedExprKind::Var { name, .. } => self.env[name],
            TypedExprKind::Unary { op, operand } => {
                let ov = self.lower_expr(operand);
                let dst = self.new_value(expr.ty.clone());
                self.emit(IrInst::Unary {
                    dst,
                    ty: expr.ty.clone(),
                    op: *op,
                    operand: ov,
                });
                dst
            }
            TypedExprKind::Binary { op, left, right } => {
                let lv = self.lower_expr(left);
                let rv = self.lower_expr(right);
                let dst = self.new_value(expr.ty.clone());
                self.emit(IrInst::Binary {
                    dst,
                    ty: expr.ty.clone(),
                    op: *op,
                    left: lv,
                    right: rv,
                });
                dst
            }
            TypedExprKind::Cast { expr: inner, to_ty } => {
                let sv = self.lower_expr(inner);
                let dst = self.new_value(to_ty.clone());
                self.emit(IrInst::Cast {
                    dst,
                    from_ty: inner.ty.clone(),
                    to_ty: to_ty.clone(),
                    src: sv,
                });
                dst
            }
            TypedExprKind::SoaAlloc {
                soa_name,
                arena_name,
                count,
            } => {
                let cv = self.lower_expr(count);
                let dst = self.new_value(expr.ty.clone());
                self.emit(IrInst::SoaAlloc {
                    dst,
                    soa_name: soa_name.clone(),
                    arena_name: arena_name.clone(),
                    count: cv,
                });
                dst
            }
            TypedExprKind::FieldAccess { object, field, .. }
            | TypedExprKind::RefFieldAccess { object, field, .. } => {
                let ov = self.lower_expr(object);
                let dst = self.new_value(expr.ty.clone());
                self.emit(IrInst::FieldGet {
                    dst,
                    ty: expr.ty.clone(),
                    object: ov,
                    field: field.clone(),
                });
                dst
            }
            TypedExprKind::CollectionLen { object, .. } => {
                let ov = self.lower_expr(object);
                let dst = self.new_value(Type::I32);
                self.emit(IrInst::FieldGet {
                    dst,
                    ty: Type::I32,
                    object: ov,
                    field: "len".to_string(),
                });
                dst
            }
            TypedExprKind::Index { object, index, .. } => {
                let ov = self.lower_expr(object);
                let iv = self.lower_expr(index);
                let dst = self.new_value(expr.ty.clone());
                self.emit(IrInst::IndexLoad {
                    dst,
                    ty: expr.ty.clone(),
                    object: ov,
                    index: iv,
                });
                dst
            }
            TypedExprKind::SoaLen { object, .. } => {
                let ov = self.lower_expr(object);
                let dst = self.new_value(Type::I32);
                self.emit(IrInst::SoaLen { dst, object: ov });
                dst
            }
            TypedExprKind::SoaColumn { object, field, .. } => {
                let ov = self.lower_expr(object);
                let dst = self.new_value(expr.ty.clone());
                self.emit(IrInst::SoaCol {
                    dst,
                    ty: expr.ty.clone(),
                    object: ov,
                    field: field.clone(),
                });
                dst
            }
            TypedExprKind::SoaIndex {
                object,
                field,
                index,
                ..
            } => {
                let ov = self.lower_expr(object);
                let iv = self.lower_expr(index);
                let dst = self.new_value(expr.ty.clone());
                self.emit(IrInst::SoaLoad {
                    dst,
                    ty: expr.ty.clone(),
                    object: ov,
                    field: field.clone(),
                    index: iv,
                });
                dst
            }
            TypedExprKind::Call { target, args } => {
                let arg_vals: Vec<ValueId> = args.iter().map(|a| self.lower_expr(a)).collect();
                match target {
                    CallTarget::StructCtor(sname) => {
                        let dst = self.new_value(expr.ty.clone());
                        self.emit(IrInst::StructInit {
                            dst,
                            struct_name: sname.clone(),
                            args: arg_vals,
                        });
                        dst
                    }
                    CallTarget::RefCtor(rname) => {
                        let dst = self.new_value(expr.ty.clone());
                        self.emit(IrInst::RefAlloc {
                            dst,
                            ref_name: rname.clone(),
                            args: arg_vals,
                        });
                        dst
                    }
                    CallTarget::UserFn(fname) => {
                        let dst = if expr.ty == Type::Void {
                            None
                        } else {
                            Some(self.new_value(expr.ty.clone()))
                        };
                        self.emit(IrInst::Call {
                            dst,
                            ret_ty: expr.ty.clone(),
                            callee: format!("@{}", fname),
                            args: arg_vals,
                        });
                        dst.unwrap_or(0)
                    }
                    CallTarget::Builtin(bk) => {
                        let bname = match bk {
                            BuiltinKind::Print => "builtin.print",
                            BuiltinKind::Println => "builtin.println",
                            BuiltinKind::ClockMs => "builtin.clock_ms",
                            BuiltinKind::Sqrt => "builtin.sqrt",
                            BuiltinKind::Sqrtf => "builtin.sqrtf",
                            BuiltinKind::Abs => "builtin.abs",
                            BuiltinKind::Min => "builtin.min",
                            BuiltinKind::Max => "builtin.max",
                            BuiltinKind::Vec3Ctor => "builtin.vec3",
                            BuiltinKind::Ball3Ctor => "builtin.ball3",
                            BuiltinKind::Ball3Project => "builtin.ball3_project",
                            BuiltinKind::Rotor3Ctor => "builtin.rotor3",
                            BuiltinKind::Dot => "builtin.dot",
                            BuiltinKind::Cross => "builtin.cross",
                            BuiltinKind::Len3 => "builtin.len3",
                            BuiltinKind::Norm3 => "builtin.norm3",
                            BuiltinKind::Rotate => "builtin.rotate",
                            BuiltinKind::FastSig => "builtin.fast_sig",
                            BuiltinKind::FastTanh => "builtin.fast_tanh",
                            BuiltinKind::FastLn => "builtin.fast_ln",
                            BuiltinKind::FastRsqrt => "builtin.fast_rsqrt",
                            BuiltinKind::TopkSelect => "builtin.topk_select",
                            BuiltinKind::GcCollect => "builtin.gc_collect",
                            BuiltinKind::GcLiveBytes => "builtin.gc_live_bytes",
                            BuiltinKind::GcTotalAllocs => "builtin.gc_total_allocs",
                            BuiltinKind::GcLastPauseUs => "builtin.gc_last_pause_us",
                            BuiltinKind::GcCollections => "builtin.gc_collections",
                            BuiltinKind::StrLen => "builtin.str_len",
                            BuiltinKind::StrConcat => "builtin.str_concat",
                            BuiltinKind::StrEq => "builtin.str_eq",
                            BuiltinKind::StrSlice => "builtin.str_slice",
                            BuiltinKind::StrFromInt => "builtin.str_from_int",
                            BuiltinKind::StrFromFloat => "builtin.str_from_float",
                            BuiltinKind::BytesToStr => "builtin.bytes_to_str",
                            BuiltinKind::StrToBytes => "builtin.str_to_bytes",
                            BuiltinKind::FileReadBytes => "builtin.file_read_bytes",
                            BuiltinKind::FileWriteBytes => "builtin.file_write_bytes",
                            BuiltinKind::FileSize => "builtin.file_size",
                            BuiltinKind::FileReadRange => "builtin.file_read_range",
                            BuiltinKind::ExecCmd => "builtin.exec_cmd",
                            BuiltinKind::ArgCount => "builtin.arg_count",
                            BuiltinKind::ArgGet => "builtin.arg_get",
                            BuiltinKind::BytesNew => "builtin.bytes_new",
                            BuiltinKind::BytesPush => "builtin.bytes_push",
                            BuiltinKind::ListNew => "builtin.list_new",
                            BuiltinKind::ListPush => "builtin.list_push",
                            BuiltinKind::UiBeginFrame => "builtin.ui_begin_frame",
                            BuiltinKind::UiEndFrame => "builtin.ui_end_frame",
                            BuiltinKind::UiBegin => "builtin.ui_begin",
                            BuiltinKind::UiEnd => "builtin.ui_end",
                            BuiltinKind::UiText => "builtin.ui_text",
                            BuiltinKind::UiButton => "builtin.ui_button",
                            BuiltinKind::UiProgress => "builtin.ui_progress",
                            BuiltinKind::UiSpacer => "builtin.ui_spacer",
                            BuiltinKind::UiBoxCount => "builtin.ui_box_count",
                            BuiltinKind::UiLayoutUs => "builtin.ui_layout_us",
                            BuiltinKind::UiSetMouse => "builtin.ui_set_mouse",
                            BuiltinKind::UiBoxX => "builtin.ui_box_x",
                            BuiltinKind::UiBoxY => "builtin.ui_box_y",
                            BuiltinKind::UiBoxW => "builtin.ui_box_w",
                            BuiltinKind::UiBoxH => "builtin.ui_box_h",
                            BuiltinKind::UiWindowOpen => "builtin.ui_window_open",
                            BuiltinKind::UiWindowPoll => "builtin.ui_window_poll",
                            BuiltinKind::UiWindowPresent => "builtin.ui_window_present",
                            BuiltinKind::UiWindowWidth => "builtin.ui_window_width",
                            BuiltinKind::UiWindowHeight => "builtin.ui_window_height",
                            BuiltinKind::UiKeyChar => "builtin.ui_key_char",
                            BuiltinKind::UiIcon => "builtin.ui_icon",
                            BuiltinKind::UiIconButton => "builtin.ui_icon_button",
                            BuiltinKind::UiRenderBmp => "builtin.ui_render_bmp",
                            BuiltinKind::UiScrollBegin => "builtin.ui_scroll_begin",
                            BuiltinKind::UiScrollEnd => "builtin.ui_scroll_end",
                            BuiltinKind::UiSetScroll => "builtin.ui_set_scroll",
                            BuiltinKind::UiGetScroll => "builtin.ui_get_scroll",
                            BuiltinKind::UiSlider => "builtin.ui_slider",
                            BuiltinKind::UiMouseX => "builtin.ui_mouse_x",
                            BuiltinKind::UiMouseY => "builtin.ui_mouse_y",
                            BuiltinKind::UiMouseDown => "builtin.ui_mouse_down",
                            BuiltinKind::UiIsHovered => "builtin.ui_is_hovered",
                            BuiltinKind::UiCanvasBlit => "builtin.ui_canvas_blit",
                            BuiltinKind::UiKeyDown => "builtin.ui_key_down",
                        };
                        let dst = if expr.ty == Type::Void {
                            None
                        } else {
                            Some(self.new_value(expr.ty.clone()))
                        };
                        self.emit(IrInst::Call {
                            dst,
                            ret_ty: expr.ty.clone(),
                            callee: bname.to_string(),
                            args: arg_vals,
                        });
                        dst.unwrap_or(0)
                    }
                }
            }
        }
    }
}

fn collect_mutated_vars(stmts: &[TypedStmt], out: &mut HashSet<String>) {
    for s in stmts {
        match &s.kind {
            TypedStmtKind::Assign { target, .. } => match target {
                TypedAssignTarget::Var { name, .. } => {
                    out.insert(name.clone());
                }
                TypedAssignTarget::Field { base, .. } => {
                    out.insert(base.clone());
                }
                TypedAssignTarget::RefField { .. }
                | TypedAssignTarget::Index { .. }
                | TypedAssignTarget::SoaIndex { .. } => {}
            },
            TypedStmtKind::If {
                then_body,
                elsif_branches,
                else_body,
                ..
            } => {
                collect_mutated_vars(then_body, out);
                for (_, eb) in elsif_branches {
                    collect_mutated_vars(eb, out);
                }
                if let Some(eb) = else_body {
                    collect_mutated_vars(eb, out);
                }
            }
            TypedStmtKind::While { body, .. }
            | TypedStmtKind::For { body, .. }
            | TypedStmtKind::Settle { body, .. }
            | TypedStmtKind::Arena { body, .. }
            | TypedStmtKind::UiPanel { body, .. } => {
                collect_mutated_vars(body, out);
            }
            _ => {}
        }
    }
}

// ============================================================
// Optimizer Pipeline:
//   1. Constant Folding & Algebraic Simplification
//   2. Constant Branch & Unreachable Block Simplification
//   3. Local Common Subexpression Elimination (CSE)
//   4. Dead Code Elimination (DCE)
// ============================================================

#[derive(Debug, Clone, PartialEq)]
enum ConstVal {
    Int(i64, Type),
    Float(f64, Type),
    Bool(bool),
}

pub fn optimize_module(module: &mut IrModule) -> OptStats {
    let mut stats = OptStats::default();
    for func in &mut module.functions {
        optimize_function(func, &mut stats);
    }
    module.opt_stats = Some(stats.clone());
    stats
}

fn optimize_function(func: &mut IrFunction, stats: &mut OptStats) {
    // Initial prune of any unreachable dummy blocks (e.g. unreferenced blocks)
    prune_unreachable_blocks(func, &mut OptStats::default());

    for _iter in 0..8 {
        let before = (
            stats.folded,
            stats.algebraic,
            stats.cse_eliminated,
            stats.dce_removed,
            stats.cfg_simplified,
        );

        pass_const_fold_and_algebraic(func, stats);
        pass_simplify_cfg_and_phis(func, stats);
        pass_local_cse(func, stats);
        pass_dce(func, stats);

        let after = (
            stats.folded,
            stats.algebraic,
            stats.cse_eliminated,
            stats.dce_removed,
            stats.cfg_simplified,
        );
        if before == after {
            break;
        }
    }
}

fn pass_const_fold_and_algebraic(func: &mut IrFunction, stats: &mut OptStats) {
    let mut consts: HashMap<ValueId, ConstVal> = HashMap::new();
    let mut replace: HashMap<ValueId, ValueId> = HashMap::new();

    for bb in &mut func.blocks {
        for inst in &mut bb.instructions {
            inst.remap_uses(&replace);

            match inst {
                IrInst::ConstInt { dst, ty, val } => {
                    consts.insert(*dst, ConstVal::Int(*val, ty.clone()));
                }
                IrInst::ConstFloat { dst, ty, val } => {
                    consts.insert(*dst, ConstVal::Float(*val, ty.clone()));
                }
                IrInst::ConstBool { dst, val } => {
                    consts.insert(*dst, ConstVal::Bool(*val));
                }
                IrInst::Copy { dst, src, .. } => {
                    replace.insert(*dst, *src);
                    if let Some(c) = consts.get(src).cloned() {
                        consts.insert(*dst, c);
                    }
                }
                IrInst::Unary {
                    dst,
                    ty,
                    op,
                    operand,
                } => {
                    if let Some(c) = consts.get(operand).cloned() {
                        match (op, c) {
                            (UnaryOp::Neg, ConstVal::Int(v, t)) => {
                                let nv = v.wrapping_neg();
                                consts.insert(*dst, ConstVal::Int(nv, t.clone()));
                                *inst = IrInst::ConstInt {
                                    dst: *dst,
                                    ty: t,
                                    val: nv,
                                };
                                stats.folded += 1;
                            }
                            (UnaryOp::Neg, ConstVal::Float(v, t)) => {
                                let nv = -v;
                                consts.insert(*dst, ConstVal::Float(nv, t.clone()));
                                *inst = IrInst::ConstFloat {
                                    dst: *dst,
                                    ty: t,
                                    val: nv,
                                };
                                stats.folded += 1;
                            }
                            (UnaryOp::Not, ConstVal::Bool(b)) => {
                                let nb = !b;
                                consts.insert(*dst, ConstVal::Bool(nb));
                                *inst = IrInst::ConstBool { dst: *dst, val: nb };
                                stats.folded += 1;
                            }
                            _ => {}
                        }
                    } else {
                        let _ = ty;
                    }
                }
                IrInst::Cast {
                    dst,
                    to_ty,
                    src,
                    ..
                } => {
                    if let Some(c) = consts.get(src).cloned() {
                        let folded = match (c, to_ty.clone()) {
                            (ConstVal::Int(v, _), t) if t.is_int() => {
                                Some((ConstVal::Int(v, t.clone()), IrInst::ConstInt { dst: *dst, ty: t, val: v }))
                            }
                            (ConstVal::Int(v, _), t) if t.is_float() => {
                                let fv = v as f64;
                                Some((ConstVal::Float(fv, t.clone()), IrInst::ConstFloat { dst: *dst, ty: t, val: fv }))
                            }
                            (ConstVal::Float(v, _), t) if t.is_float() => {
                                Some((ConstVal::Float(v, t.clone()), IrInst::ConstFloat { dst: *dst, ty: t, val: v }))
                            }
                            (ConstVal::Float(v, _), t) if t.is_int() => {
                                let iv = v as i64;
                                Some((ConstVal::Int(iv, t.clone()), IrInst::ConstInt { dst: *dst, ty: t, val: iv }))
                            }
                            (ConstVal::Bool(b), t) if t.is_int() => {
                                let iv = if b { 1 } else { 0 };
                                Some((ConstVal::Int(iv, t.clone()), IrInst::ConstInt { dst: *dst, ty: t, val: iv }))
                            }
                            _ => None,
                        };
                        if let Some((cv, new_inst)) = folded {
                            consts.insert(*dst, cv);
                            *inst = new_inst;
                            stats.folded += 1;
                        }
                    }
                }
                IrInst::Binary {
                    dst,
                    ty,
                    op,
                    left,
                    right,
                } => {
                    let lc = consts.get(left).cloned();
                    let rc = consts.get(right).cloned();

                    // 1. Full constant folding
                    if let (Some(l), Some(r)) = (lc.clone(), rc.clone()) {
                        if let Some((cv, new_inst)) = eval_const_binary(*dst, ty, *op, l, r) {
                            consts.insert(*dst, cv);
                            *inst = new_inst;
                            stats.folded += 1;
                            continue;
                        }
                    }

                    // 2. Algebraic simplifications
                    let dst_id = *dst;
                    let res_ty = ty.clone();
                    let lv = *left;
                    let rv = *right;
                    match (*op, &lc, &rc) {
                        // x + 0 -> x, 0 + x -> x
                        (BinaryOp::Add, _, Some(ConstVal::Int(0, _))) => {
                            replace.insert(dst_id, lv);
                            *inst = IrInst::Copy { dst: dst_id, ty: res_ty, src: lv };
                            stats.algebraic += 1;
                        }
                        (BinaryOp::Add, Some(ConstVal::Int(0, _)), _) => {
                            replace.insert(dst_id, rv);
                            *inst = IrInst::Copy { dst: dst_id, ty: res_ty, src: rv };
                            stats.algebraic += 1;
                        }
                        (BinaryOp::Add, _, Some(ConstVal::Float(f, _))) if *f == 0.0 => {
                            replace.insert(dst_id, lv);
                            *inst = IrInst::Copy { dst: dst_id, ty: res_ty, src: lv };
                            stats.algebraic += 1;
                        }
                        (BinaryOp::Add, Some(ConstVal::Float(f, _)), _) if *f == 0.0 => {
                            replace.insert(dst_id, rv);
                            *inst = IrInst::Copy { dst: dst_id, ty: res_ty, src: rv };
                            stats.algebraic += 1;
                        }
                        // x - 0 -> x, x - x -> 0
                        (BinaryOp::Sub, _, Some(ConstVal::Int(0, _))) => {
                            replace.insert(dst_id, lv);
                            *inst = IrInst::Copy { dst: dst_id, ty: res_ty, src: lv };
                            stats.algebraic += 1;
                        }
                        (BinaryOp::Sub, _, Some(ConstVal::Float(f, _))) if *f == 0.0 => {
                            replace.insert(dst_id, lv);
                            *inst = IrInst::Copy { dst: dst_id, ty: res_ty, src: lv };
                            stats.algebraic += 1;
                        }
                        (BinaryOp::Sub, _, _) if lv == rv && res_ty.is_int() => {
                            consts.insert(dst_id, ConstVal::Int(0, res_ty.clone()));
                            *inst = IrInst::ConstInt { dst: dst_id, ty: res_ty, val: 0 };
                            stats.algebraic += 1;
                        }
                        // x * 1 -> x, 1 * x -> x
                        (BinaryOp::Mul, _, Some(ConstVal::Int(1, _))) => {
                            replace.insert(dst_id, lv);
                            *inst = IrInst::Copy { dst: dst_id, ty: res_ty, src: lv };
                            stats.algebraic += 1;
                        }
                        (BinaryOp::Mul, Some(ConstVal::Int(1, _)), _) => {
                            replace.insert(dst_id, rv);
                            *inst = IrInst::Copy { dst: dst_id, ty: res_ty, src: rv };
                            stats.algebraic += 1;
                        }
                        (BinaryOp::Mul, _, Some(ConstVal::Float(f, _))) if *f == 1.0 => {
                            replace.insert(dst_id, lv);
                            *inst = IrInst::Copy { dst: dst_id, ty: res_ty, src: lv };
                            stats.algebraic += 1;
                        }
                        (BinaryOp::Mul, Some(ConstVal::Float(f, _)), _) if *f == 1.0 => {
                            replace.insert(dst_id, rv);
                            *inst = IrInst::Copy { dst: dst_id, ty: res_ty, src: rv };
                            stats.algebraic += 1;
                        }
                        // x * 0 -> 0 (integers)
                        (BinaryOp::Mul, _, Some(ConstVal::Int(0, _)))
                        | (BinaryOp::Mul, Some(ConstVal::Int(0, _)), _) => {
                            consts.insert(dst_id, ConstVal::Int(0, res_ty.clone()));
                            *inst = IrInst::ConstInt { dst: dst_id, ty: res_ty, val: 0 };
                            stats.algebraic += 1;
                        }
                        // Strength reduction: x * 2 -> x + x
                        (BinaryOp::Mul, _, Some(ConstVal::Int(2, _))) => {
                            *inst = IrInst::Binary {
                                dst: dst_id,
                                ty: res_ty,
                                op: BinaryOp::Add,
                                left: lv,
                                right: lv,
                            };
                            stats.algebraic += 1;
                        }
                        (BinaryOp::Mul, Some(ConstVal::Int(2, _)), _) => {
                            *inst = IrInst::Binary {
                                dst: dst_id,
                                ty: res_ty,
                                op: BinaryOp::Add,
                                left: rv,
                                right: rv,
                            };
                            stats.algebraic += 1;
                        }
                        (BinaryOp::Mul, _, Some(ConstVal::Float(f, _))) if *f == 2.0 => {
                            *inst = IrInst::Binary {
                                dst: dst_id,
                                ty: res_ty,
                                op: BinaryOp::Add,
                                left: lv,
                                right: lv,
                            };
                            stats.algebraic += 1;
                        }
                        (BinaryOp::Mul, Some(ConstVal::Float(f, _)), _) if *f == 2.0 => {
                            *inst = IrInst::Binary {
                                dst: dst_id,
                                ty: res_ty,
                                op: BinaryOp::Add,
                                left: rv,
                                right: rv,
                            };
                            stats.algebraic += 1;
                        }
                        // x / 1 -> x
                        (BinaryOp::Div, _, Some(ConstVal::Int(1, _))) => {
                            replace.insert(dst_id, lv);
                            *inst = IrInst::Copy { dst: dst_id, ty: res_ty, src: lv };
                            stats.algebraic += 1;
                        }
                        (BinaryOp::Div, _, Some(ConstVal::Float(f, _))) if *f == 1.0 => {
                            replace.insert(dst_id, lv);
                            *inst = IrInst::Copy { dst: dst_id, ty: res_ty, src: lv };
                            stats.algebraic += 1;
                        }
                        // Boolean identities
                        (BinaryOp::And, _, Some(ConstVal::Bool(true))) => {
                            replace.insert(dst_id, lv);
                            *inst = IrInst::Copy { dst: dst_id, ty: Type::Bool, src: lv };
                            stats.algebraic += 1;
                        }
                        (BinaryOp::And, Some(ConstVal::Bool(true)), _) => {
                            replace.insert(dst_id, rv);
                            *inst = IrInst::Copy { dst: dst_id, ty: Type::Bool, src: rv };
                            stats.algebraic += 1;
                        }
                        (BinaryOp::And, _, Some(ConstVal::Bool(false)))
                        | (BinaryOp::And, Some(ConstVal::Bool(false)), _) => {
                            consts.insert(dst_id, ConstVal::Bool(false));
                            *inst = IrInst::ConstBool { dst: dst_id, val: false };
                            stats.algebraic += 1;
                        }
                        (BinaryOp::Or, _, Some(ConstVal::Bool(false))) => {
                            replace.insert(dst_id, lv);
                            *inst = IrInst::Copy { dst: dst_id, ty: Type::Bool, src: lv };
                            stats.algebraic += 1;
                        }
                        (BinaryOp::Or, Some(ConstVal::Bool(false)), _) => {
                            replace.insert(dst_id, rv);
                            *inst = IrInst::Copy { dst: dst_id, ty: Type::Bool, src: rv };
                            stats.algebraic += 1;
                        }
                        (BinaryOp::Or, _, Some(ConstVal::Bool(true)))
                        | (BinaryOp::Or, Some(ConstVal::Bool(true)), _) => {
                            consts.insert(dst_id, ConstVal::Bool(true));
                            *inst = IrInst::ConstBool { dst: dst_id, val: true };
                            stats.algebraic += 1;
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
        }
        bb.terminator.remap_uses(&replace);
    }

    if !replace.is_empty() {
        apply_replacements(func, &replace);
    }
}

fn eval_const_binary(
    dst: ValueId,
    ty: &Type,
    op: BinaryOp,
    l: ConstVal,
    r: ConstVal,
) -> Option<(ConstVal, IrInst)> {
    match (l, r) {
        (ConstVal::Int(a, _), ConstVal::Int(b, _)) => match op {
            BinaryOp::Add => {
                let v = a.wrapping_add(b);
                Some((ConstVal::Int(v, ty.clone()), IrInst::ConstInt { dst, ty: ty.clone(), val: v }))
            }
            BinaryOp::Sub => {
                let v = a.wrapping_sub(b);
                Some((ConstVal::Int(v, ty.clone()), IrInst::ConstInt { dst, ty: ty.clone(), val: v }))
            }
            BinaryOp::Mul => {
                let v = a.wrapping_mul(b);
                Some((ConstVal::Int(v, ty.clone()), IrInst::ConstInt { dst, ty: ty.clone(), val: v }))
            }
            BinaryOp::Div if b != 0 => {
                let v = a.wrapping_div(b);
                Some((ConstVal::Int(v, ty.clone()), IrInst::ConstInt { dst, ty: ty.clone(), val: v }))
            }
            BinaryOp::Mod if b != 0 => {
                let v = a.wrapping_rem(b);
                Some((ConstVal::Int(v, ty.clone()), IrInst::ConstInt { dst, ty: ty.clone(), val: v }))
            }
            BinaryOp::BitAnd => {
                let v = a & b;
                Some((ConstVal::Int(v, ty.clone()), IrInst::ConstInt { dst, ty: ty.clone(), val: v }))
            }
            BinaryOp::BitOr => {
                let v = a | b;
                Some((ConstVal::Int(v, ty.clone()), IrInst::ConstInt { dst, ty: ty.clone(), val: v }))
            }
            BinaryOp::BitXor => {
                let v = a ^ b;
                Some((ConstVal::Int(v, ty.clone()), IrInst::ConstInt { dst, ty: ty.clone(), val: v }))
            }
            BinaryOp::Shl => {
                let v = a.wrapping_shl(b as u32);
                Some((ConstVal::Int(v, ty.clone()), IrInst::ConstInt { dst, ty: ty.clone(), val: v }))
            }
            BinaryOp::Shr => {
                let v = a.wrapping_shr(b as u32);
                Some((ConstVal::Int(v, ty.clone()), IrInst::ConstInt { dst, ty: ty.clone(), val: v }))
            }
            BinaryOp::Eq => Some((ConstVal::Bool(a == b), IrInst::ConstBool { dst, val: a == b })),
            BinaryOp::Ne => Some((ConstVal::Bool(a != b), IrInst::ConstBool { dst, val: a != b })),
            BinaryOp::Lt => Some((ConstVal::Bool(a < b), IrInst::ConstBool { dst, val: a < b })),
            BinaryOp::Le => Some((ConstVal::Bool(a <= b), IrInst::ConstBool { dst, val: a <= b })),
            BinaryOp::Gt => Some((ConstVal::Bool(a > b), IrInst::ConstBool { dst, val: a > b })),
            BinaryOp::Ge => Some((ConstVal::Bool(a >= b), IrInst::ConstBool { dst, val: a >= b })),
            _ => None,
        },
        (ConstVal::Float(a, _), ConstVal::Float(b, _)) => match op {
            BinaryOp::Add => {
                let v = a + b;
                Some((ConstVal::Float(v, ty.clone()), IrInst::ConstFloat { dst, ty: ty.clone(), val: v }))
            }
            BinaryOp::Sub => {
                let v = a - b;
                Some((ConstVal::Float(v, ty.clone()), IrInst::ConstFloat { dst, ty: ty.clone(), val: v }))
            }
            BinaryOp::Mul => {
                let v = a * b;
                Some((ConstVal::Float(v, ty.clone()), IrInst::ConstFloat { dst, ty: ty.clone(), val: v }))
            }
            BinaryOp::Div if b != 0.0 => {
                let v = a / b;
                Some((ConstVal::Float(v, ty.clone()), IrInst::ConstFloat { dst, ty: ty.clone(), val: v }))
            }
            BinaryOp::Eq => Some((ConstVal::Bool(a == b), IrInst::ConstBool { dst, val: a == b })),
            BinaryOp::Ne => Some((ConstVal::Bool(a != b), IrInst::ConstBool { dst, val: a != b })),
            BinaryOp::Lt => Some((ConstVal::Bool(a < b), IrInst::ConstBool { dst, val: a < b })),
            BinaryOp::Le => Some((ConstVal::Bool(a <= b), IrInst::ConstBool { dst, val: a <= b })),
            BinaryOp::Gt => Some((ConstVal::Bool(a > b), IrInst::ConstBool { dst, val: a > b })),
            BinaryOp::Ge => Some((ConstVal::Bool(a >= b), IrInst::ConstBool { dst, val: a >= b })),
            _ => None,
        },
        (ConstVal::Bool(a), ConstVal::Bool(b)) => match op {
            BinaryOp::And => Some((ConstVal::Bool(a && b), IrInst::ConstBool { dst, val: a && b })),
            BinaryOp::Or => Some((ConstVal::Bool(a || b), IrInst::ConstBool { dst, val: a || b })),
            BinaryOp::Eq => Some((ConstVal::Bool(a == b), IrInst::ConstBool { dst, val: a == b })),
            BinaryOp::Ne => Some((ConstVal::Bool(a != b), IrInst::ConstBool { dst, val: a != b })),
            _ => None,
        },
        _ => None,
    }
}

fn pass_simplify_cfg_and_phis(func: &mut IrFunction, stats: &mut OptStats) {
    let mut bool_consts: HashMap<ValueId, bool> = HashMap::new();
    for bb in &func.blocks {
        for inst in &bb.instructions {
            if let IrInst::ConstBool { dst, val } = inst {
                bool_consts.insert(*dst, *val);
            }
        }
    }

    // Simplify constant conditional branches
    for bb in &mut func.blocks {
        if let IrTerminator::Cbr {
            cond,
            then_bb,
            else_bb,
        } = bb.terminator
        {
            if let Some(&b) = bool_consts.get(&cond) {
                bb.terminator = IrTerminator::Br(if b { then_bb } else { else_bb });
                stats.cfg_simplified += 1;
            } else if then_bb == else_bb {
                bb.terminator = IrTerminator::Br(then_bb);
                stats.cfg_simplified += 1;
            }
        }
    }

    prune_unreachable_blocks(func, stats);

    // Simplify trivial Phis (single incoming or all incoming equal)
    let mut replace: HashMap<ValueId, ValueId> = HashMap::new();
    for bb in &mut func.blocks {
        for inst in &mut bb.instructions {
            if let IrInst::Phi { dst, ty, incoming } = inst {
                let unique: Vec<ValueId> = incoming
                    .iter()
                    .map(|(_, v)| *v)
                    .filter(|v| *v != *dst)
                    .collect();
                if let Some(&first) = unique.first() {
                    if unique.iter().all(|v| *v == first) {
                        let d = *dst;
                        let t = ty.clone();
                        replace.insert(d, first);
                        *inst = IrInst::Copy {
                            dst: d,
                            ty: t,
                            src: first,
                        };
                        stats.cfg_simplified += 1;
                    }
                }
            }
        }
    }

    if !replace.is_empty() {
        apply_replacements(func, &replace);
    }
}

fn prune_unreachable_blocks(func: &mut IrFunction, stats: &mut OptStats) {
    if func.blocks.is_empty() {
        return;
    }
    let id_to_idx: HashMap<BlockId, usize> = func
        .blocks
        .iter()
        .enumerate()
        .map(|(i, b)| (b.id, i))
        .collect();

    let mut reachable: HashSet<BlockId> = HashSet::new();
    let mut queue = VecDeque::new();
    let entry_id = func.blocks[0].id;
    reachable.insert(entry_id);
    queue.push_back(entry_id);

    while let Some(bid) = queue.pop_front() {
        if let Some(&idx) = id_to_idx.get(&bid) {
            for succ in func.blocks[idx].terminator.successors() {
                if reachable.insert(succ) {
                    queue.push_back(succ);
                }
            }
        }
    }

    let orig_len = func.blocks.len();
    if reachable.len() < orig_len {
        func.blocks.retain(|b| reachable.contains(&b.id));
        stats.cfg_simplified += orig_len - func.blocks.len();
    }

    // Clean up Phi incoming edges from removed predecessors
    let mut actual_preds: HashMap<BlockId, HashSet<BlockId>> = HashMap::new();
    for b in &func.blocks {
        for succ in b.terminator.successors() {
            actual_preds.entry(succ).or_default().insert(b.id);
        }
    }
    for b in &mut func.blocks {
        let preds = actual_preds.get(&b.id);
        for inst in &mut b.instructions {
            if let IrInst::Phi { incoming, .. } = inst {
                incoming.retain(|(p, _)| preds.map(|s| s.contains(p)).unwrap_or(false));
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum CseKey {
    ConstInt(Type, i64),
    ConstFloat(Type, u64),
    ConstBool(bool),
    Unary(Type, UnaryOp, ValueId),
    Binary(Type, BinaryOp, ValueId, ValueId),
    Cast(Type, Type, ValueId),
    FieldGet(Type, ValueId, String),
    SoaLen(ValueId),
}

fn pass_local_cse(func: &mut IrFunction, stats: &mut OptStats) {
    let mut replace: HashMap<ValueId, ValueId> = HashMap::new();

    for bb in &mut func.blocks {
        let mut table: HashMap<CseKey, ValueId> = HashMap::new();
        for inst in &mut bb.instructions {
            inst.remap_uses(&replace);

            let key_opt = match inst {
                IrInst::ConstInt { ty, val, .. } => Some(CseKey::ConstInt(ty.clone(), *val)),
                IrInst::ConstFloat { ty, val, .. } => {
                    Some(CseKey::ConstFloat(ty.clone(), val.to_bits()))
                }
                IrInst::ConstBool { val, .. } => Some(CseKey::ConstBool(*val)),
                IrInst::Unary {
                    ty, op, operand, ..
                } => Some(CseKey::Unary(ty.clone(), *op, *operand)),
                IrInst::Binary {
                    ty,
                    op,
                    left,
                    right,
                    ..
                } => {
                    let (a, b) = if is_commutative(*op) && left > right {
                        (*right, *left)
                    } else {
                        (*left, *right)
                    };
                    Some(CseKey::Binary(ty.clone(), *op, a, b))
                }
                IrInst::Cast {
                    from_ty,
                    to_ty,
                    src,
                    ..
                } => Some(CseKey::Cast(from_ty.clone(), to_ty.clone(), *src)),
                IrInst::FieldGet {
                    ty, object, field, ..
                } => Some(CseKey::FieldGet(ty.clone(), *object, field.clone())),
                IrInst::SoaLen { object, .. } => Some(CseKey::SoaLen(*object)),
                _ => None,
            };

            if let (Some(key), Some(dst)) = (key_opt, inst.dst()) {
                if let Some(&existing) = table.get(&key) {
                    replace.insert(dst, existing);
                    let ty = func.value_types[dst].clone();
                    *inst = IrInst::Copy {
                        dst,
                        ty,
                        src: existing,
                    };
                    stats.cse_eliminated += 1;
                } else {
                    table.insert(key, dst);
                }
            }
        }
        bb.terminator.remap_uses(&replace);
    }

    if !replace.is_empty() {
        apply_replacements(func, &replace);
    }
}

fn is_commutative(op: BinaryOp) -> bool {
    matches!(
        op,
        BinaryOp::Add
            | BinaryOp::Mul
            | BinaryOp::Eq
            | BinaryOp::Ne
            | BinaryOp::And
            | BinaryOp::Or
    )
}

fn pass_dce(func: &mut IrFunction, stats: &mut OptStats) {
    loop {
        let mut used: HashSet<ValueId> = HashSet::new();
        for bb in &func.blocks {
            for inst in &bb.instructions {
                inst.visit_uses(|v| {
                    used.insert(v);
                });
            }
            bb.terminator.visit_uses(|v| {
                used.insert(v);
            });
        }

        let mut removed_this_round = 0;
        for bb in &mut func.blocks {
            let before = bb.instructions.len();
            bb.instructions.retain(|inst| {
                if !inst.is_pure() {
                    return true;
                }
                match inst.dst() {
                    Some(d) => used.contains(&d),
                    None => true,
                }
            });
            removed_this_round += before - bb.instructions.len();
        }
        stats.dce_removed += removed_this_round;
        if removed_this_round == 0 {
            break;
        }
    }
}

fn apply_replacements(func: &mut IrFunction, map: &HashMap<ValueId, ValueId>) {
    for bb in &mut func.blocks {
        for inst in &mut bb.instructions {
            inst.remap_uses(map);
        }
        bb.terminator.remap_uses(map);
    }
}

// ============================================================
// Canonical Text Pretty-Printer (`genesis ir`)
// ============================================================

impl fmt::Display for IrModule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "; GenesisIR v0.4 (canonical 3-address SSA)")?;
        if let Some(ref st) = self.opt_stats {
            writeln!(
                f,
                "; Optimized: folded={}, algebraic={}, cse={}, dce={}, cfg={}",
                st.folded, st.algebraic, st.cse_eliminated, st.dce_removed, st.cfg_simplified
            )?;
        }
        for (name, fields) in &self.structs {
            let fl: Vec<String> = fields.iter().map(|(k, t)| format!("{}: {}", k, t)).collect();
            writeln!(f, "struct {} {{ {} }}", name, fl.join(", "))?;
        }
        for (name, fields) in &self.soas {
            let fl: Vec<String> = fields.iter().map(|(k, t)| format!("{}: {}", k, t)).collect();
            writeln!(f, "soa {} {{ {} }}", name, fl.join(", "))?;
        }
        for func in &self.functions {
            writeln!(f)?;
            write!(f, "{}", func)?;
        }
        Ok(())
    }
}

impl fmt::Display for IrFunction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let kw = if self.is_kernel { "kernel" } else { "fn" };
        let params: Vec<String> = self
            .params
            .iter()
            .map(|(vid, name, is_mut, ty)| {
                if *is_mut {
                    format!("%{} /*{}*/: mut {}", vid, name, ty)
                } else {
                    format!("%{} /*{}*/: {}", vid, name, ty)
                }
            })
            .collect();
        writeln!(
            f,
            "{} @{}({}) -> {} {{",
            kw,
            self.name,
            params.join(", "),
            self.ret_type
        )?;
        for bb in &self.blocks {
            writeln!(f, "bb{}:", bb.id)?;
            for inst in &bb.instructions {
                writeln!(f, "  {}", format_inst(inst))?;
            }
            writeln!(f, "  {}", format_term(&bb.terminator))?;
        }
        writeln!(f, "}}")
    }
}

fn format_inst(inst: &IrInst) -> String {
    match inst {
        IrInst::Phi { dst, ty, incoming } => {
            let inc: Vec<String> = incoming
                .iter()
                .map(|(b, v)| format!("[bb{}: %{}]", b, v))
                .collect();
            format!("%{} = phi {} {}", dst, ty, inc.join(", "))
        }
        IrInst::ConstInt { dst, ty, val } => format!("%{} = const.{} {}", dst, ty, val),
        IrInst::ConstFloat { dst, ty, val } => format!("%{} = const.{} {:?}", dst, ty, val),
        IrInst::ConstBool { dst, val } => format!("%{} = const.bool {}", dst, val),
        IrInst::ConstStr { dst, val } => format!("%{} = const.str {:?}", dst, val),
        IrInst::ConstNil { dst, ty } => format!("%{} = const.nil {}", dst, ty),
        IrInst::StyleRef { dst, name } => format!("%{} = style.ref @{}", dst, name),
        IrInst::Copy { dst, ty, src } => format!("%{} = copy {} %{}", dst, ty, src),
        IrInst::Unary {
            dst,
            ty,
            op,
            operand,
        } => {
            let opname = match op {
                UnaryOp::Neg => {
                    if *ty == Type::Vec3 {
                        "vneg"
                    } else if ty.is_float() {
                        "fneg"
                    } else {
                        "ineg"
                    }
                }
                UnaryOp::Not => "not",
            };
            format!("%{} = {} {} %{}", dst, opname, ty, operand)
        }
        IrInst::Binary {
            dst,
            ty,
            op,
            left,
            right,
        } => {
            let is_v = *ty == Type::Vec3;
            let is_f = ty.is_float();
            let opname = match op {
                BinaryOp::Add => if is_v { "vadd" } else if is_f { "fadd" } else { "iadd" },
                BinaryOp::Sub => if is_v { "vsub" } else if is_f { "fsub" } else { "isub" },
                BinaryOp::Mul => if is_v { "vmul" } else if is_f { "fmul" } else { "imul" },
                BinaryOp::Div => if is_v { "vdiv" } else if is_f { "fdiv" } else { "idiv" },
                BinaryOp::Mod => "irem",
                BinaryOp::BitAnd => "bit.and",
                BinaryOp::BitOr => "bit.or",
                BinaryOp::BitXor => "bit.xor",
                BinaryOp::Shl => "shl",
                BinaryOp::Shr => "shr",
                BinaryOp::Eq => "cmp.eq",
                BinaryOp::Ne => "cmp.ne",
                BinaryOp::Lt => "cmp.lt",
                BinaryOp::Le => "cmp.le",
                BinaryOp::Gt => "cmp.gt",
                BinaryOp::Ge => "cmp.ge",
                BinaryOp::And => "and",
                BinaryOp::Or => "or",
            };
            format!("%{} = {} {} %{}, %{}", dst, opname, ty, left, right)
        }
        IrInst::Cast {
            dst,
            from_ty,
            to_ty,
            src,
        } => format!("%{} = cast {} -> {} %{}", dst, from_ty, to_ty, src),
        IrInst::StructInit {
            dst,
            struct_name,
            args,
        } => {
            let a: Vec<String> = args.iter().map(|v| format!("%{}", v)).collect();
            format!("%{} = struct.init {} ({})", dst, struct_name, a.join(", "))
        }
        IrInst::RefAlloc {
            dst,
            ref_name,
            args,
        } => {
            let a: Vec<String> = args.iter().map(|v| format!("%{}", v)).collect();
            format!("%{} = ref.alloc {} ({})", dst, ref_name, a.join(", "))
        }
        IrInst::FieldGet {
            dst,
            ty,
            object,
            field,
        } => format!("%{} = field.get {} %{}.{}", dst, ty, object, field),
        IrInst::FieldSet {
            dst,
            ty,
            object,
            field,
            val,
        } => format!(
            "%{} = field.set {} %{}.{}, %{}",
            dst, ty, object, field, val
        ),
        IrInst::RefFieldSet {
            ty,
            object,
            field,
            val,
        } => format!(
            "ref.set {} %{}.{}, %{}",
            ty, object, field, val
        ),
        IrInst::IndexLoad {
            dst,
            ty,
            object,
            index,
        } => format!("%{} = index.load {} %{}[%{}]", dst, ty, object, index),
        IrInst::IndexStore {
            ty,
            object,
            index,
            val,
        } => format!("index.store {} %{}[%{}], %{}", ty, object, index, val),
        IrInst::ArenaEnter { name } => format!("arena.enter @{}", name),
        IrInst::ArenaExit { name } => format!("arena.exit @{}", name),
        IrInst::SoaAlloc {
            dst,
            soa_name,
            arena_name,
            count,
        } => format!(
            "%{} = soa.alloc {} @{}, %{}",
            dst, soa_name, arena_name, count
        ),
        IrInst::SoaLen { dst, object } => format!("%{} = soa.len i32 %{}", dst, object),
        IrInst::SoaCol {
            dst,
            ty,
            object,
            field,
        } => format!("%{} = soa.col {} %{}.{}", dst, ty, object, field),
        IrInst::SoaLoad {
            dst,
            ty,
            object,
            field,
            index,
        } => format!(
            "%{} = soa.load {} %{}.{}[%{}]",
            dst, ty, object, field, index
        ),
        IrInst::SoaStore {
            ty,
            object,
            field,
            index,
            val,
        } => format!(
            "soa.store {} %{}.{}[%{}], %{}",
            ty, object, field, index, val
        ),
        IrInst::Call {
            dst,
            ret_ty,
            callee,
            args,
        } => {
            let a: Vec<String> = args.iter().map(|v| format!("%{}", v)).collect();
            match dst {
                Some(d) => format!("%{} = call {} {}({})", d, ret_ty, callee, a.join(", ")),
                None => format!("call void {}({})", callee, a.join(", ")),
            }
        }
        IrInst::ContractCheck {
            kind,
            cond,
            text,
            line,
        } => format!("contract.{} %{}, {:?} ; line {}", kind, cond, text, line),
    }
}

fn format_term(term: &IrTerminator) -> String {
    match term {
        IrTerminator::Br(b) => format!("br bb{}", b),
        IrTerminator::Cbr {
            cond,
            then_bb,
            else_bb,
        } => format!("cbr %{}, bb{}, bb{}", cond, then_bb, else_bb),
        IrTerminator::Ret(Some(v)) => format!("ret %{}", v),
        IrTerminator::Ret(None) => "ret void".to_string(),
        IrTerminator::Unreachable => "unreachable".to_string(),
    }
}

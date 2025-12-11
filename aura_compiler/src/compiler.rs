use inkwell::context::Context;
use inkwell::builder::Builder;
use inkwell::module::Module;
use inkwell::values::{BasicValue, BasicValueEnum, FunctionValue, PointerValue};
use inkwell::types::BasicType;
use inkwell::IntPredicate;
use either::Either;
use crate::ast::{Program, Function, Stmt, Expr, Op};
use std::collections::HashMap;

pub struct Compiler<'ctx> {
    pub context: &'ctx Context,
    pub builder: Builder<'ctx>,
    pub module: Module<'ctx>,
    pub variables: HashMap<String, PointerValue<'ctx>>,
}

impl<'ctx> Compiler<'ctx> {
    pub fn new(context: &'ctx Context, module_name: &str) -> Self {
        let module = context.create_module(module_name);
        let builder = context.create_builder();
        
        // Declare printf
        let i32_type = context.i32_type();
        let i8_ptr_type = context.i8_type().ptr_type(inkwell::AddressSpace::default());
        let printf_type = i32_type.fn_type(&[i8_ptr_type.into()], true);
        module.add_function("printf", printf_type, None);

        Self {
            context,
            builder,
            module,
            variables: HashMap::new(),
        }
    }

    fn get_printf(&self) -> FunctionValue<'ctx> {
        self.module.get_function("printf").expect("printf not declared")
    }

    fn compile_expr(&self, expr: &Expr) -> BasicValueEnum<'ctx> {
        match expr {
            Expr::Number(n) => self.context.i64_type().const_int(*n as u64, false).into(),
            Expr::Variable(name) => {
                let ptr = self.variables.get(name).expect("Variable not found");
                self.builder.build_load(*ptr, name).unwrap()
            }
            Expr::BinaryOp(lhs, op, rhs) => {
                let lhs_val = self.compile_expr(lhs).into_int_value();
                let rhs_val = self.compile_expr(rhs).into_int_value();
                let res = match op {
                    Op::Add => self.builder.build_int_add(lhs_val, rhs_val, "add"),
                    Op::Sub => self.builder.build_int_sub(lhs_val, rhs_val, "sub"),
                    Op::Mul => self.builder.build_int_mul(lhs_val, rhs_val, "mul"),
                    Op::Div => self.builder.build_int_signed_div(lhs_val, rhs_val, "div"),
                };
                res.unwrap().into()
            }
            Expr::Call(name, args) => {
                if name == "print" {
                    // Special case for print
                    let arg_val = self.compile_expr(&args[0]);
                    let printf = self.get_printf();
                    let fmt_str = self.builder.build_global_string_ptr("%d\n", "fmt").unwrap();
                    let call = self.builder.build_call(printf, &[fmt_str.as_pointer_value().into(), arg_val.into()], "print_call");
                    match call.unwrap().try_as_basic_value() {
                        Either::Left(v) => v,
                        Either::Right(_) => self.context.i64_type().const_int(0, false).into(),
                    }
                } else {
                    // Generic function call (simplified for no args or matching args)
                    let func = self.module.get_function(name).expect("Function not found");
                    let compiled_args: Vec<BasicValueEnum> = args.iter().map(|a| self.compile_expr(a)).collect();
                    let call = self.builder.build_call(func, &[], "call"); 
                    match call.unwrap().try_as_basic_value() {
                        Either::Left(v) => v,
                        Either::Right(_) => self.context.i64_type().const_int(0, false).into(),
                    }
                }
            }
        }
    }

    fn compile_stmt(&mut self, stmt: &Stmt) {
        match stmt {
            Stmt::Let(name, expr) => {
                let val = self.compile_expr(expr);
                let alloca = self.builder.build_alloca(self.context.i64_type(), name).unwrap();
                self.builder.build_store(alloca, val).unwrap();
                self.variables.insert(name.clone(), alloca);
            }
            Stmt::Expr(expr) => {
                self.compile_expr(expr);
            }
        }
    }

    pub fn compile_function(&mut self, function: &Function) {
        let i64_type = self.context.i64_type();
        let fn_types = if function.name == "main" {
             // fn main() -> () or i32? Standard main returns i32 usually.
             self.context.i32_type().fn_type(&[], false)
        } else {
             // For simplicity, other functions return i64 (void not supported easily in expressions)
             i64_type.fn_type(&[], false)
        };
        
        let func = self.module.add_function(&function.name, fn_types, None);
        let entry = self.context.append_basic_block(func, "entry");
        self.builder.position_at_end(entry);

        self.variables.clear(); // Scope reset for function
        
        for stmt in &function.body {
            self.compile_stmt(stmt);
        }
        
        if function.name == "main" {
             self.builder.build_return(Some(&self.context.i32_type().const_int(0, false))).unwrap();
        } else {
             // Return 0 by default for void-like
             self.builder.build_return(Some(&i64_type.const_int(0, false))).unwrap();
        }
    }

    pub fn compile_program(&mut self, program: &Program) {
        for func in &program.functions {
            self.compile_function(func);
        }
    }
}

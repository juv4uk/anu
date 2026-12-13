use cml::c_backend::{CBackend, CompileError as CCompileError};
use cml::compiler::{CompileError as FpgaCompileError, Compiler};
use cml::ir::{Ir, Quoted};

#[test]
fn unadmitted_two_part_cond_is_rejected_by_both_legacy_backends() {
    let program = [Ir::Cond {
        branches: vec![(Ir::PredicateBit(true), Ir::Int(7))],
    }];

    assert!(matches!(
        CBackend::new().compile_program(&program),
        Err(CCompileError::UnsupportedVariant(
            "conditional mechanism not admitted"
        ))
    ));
    assert!(matches!(
        Compiler::new().compile(&program),
        Err(FpgaCompileError::UnsupportedVariant(
            "FPGA D1 conditional mechanism not admitted"
        ))
    ));
}

#[test]
fn retired_three_part_cond_match_is_rejected_by_both_backends() {
    let program = [Ir::CondMatch {
        branches: vec![(Ir::PredicateBit(true), Quoted::Int(1), Ir::Int(7))],
    }];

    assert!(matches!(
        CBackend::new().compile_program(&program),
        Err(CCompileError::UnsupportedVariant(
            "three-part COND retired by SENS Contract 12"
        ))
    ));
    assert!(matches!(
        Compiler::new().compile(&program),
        Err(FpgaCompileError::UnsupportedVariant(
            "three-part COND retired by SENS Contract 12"
        ))
    ));
}

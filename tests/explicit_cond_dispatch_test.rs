use cml::c_backend::CBackend;
use cml::compiler::Compiler;
use cml::ir::Ir;
use cml::x86_freestanding::X86FreestandingBackend;
use cml::{canon, lower, parser};

#[test]
fn unadmitted_cond_surface_retains_identity_without_operation_metadata() {
    let source = "(за-умовою (t 1))";
    let expressions = parser::parse(source).expect("source syntax must parse");
    let program = lower::lower_program(&expressions).expect("legacy source remains inspectable");
    let [Ir::App { func, .. }] = program.as_slice() else {
        panic!("unadmitted surface must not lower to executable control IR: {program:?}");
    };
    let Ir::Sid(identity) = func.as_ref() else {
        panic!("legacy call must retain exact domain identity: {func:?}");
    };

    assert_eq!(
        *identity,
        sens::DomainIdentity::D3(sens::Bija3::from_word(sens::Bit3::new(0b110).unwrap()))
    );
    assert!(canon::find_operation_by_id(*identity).is_none());
}

#[test]
fn unadmitted_cond_surface_fails_closed_in_every_backend() {
    let source = "(за-умовою (t 1))";
    let expressions = parser::parse(source).expect("source syntax must parse");
    let program = lower::lower_program(&expressions).expect("legacy IR remains inspectable");

    assert!(CBackend::new().compile_program(&program).is_err());
    assert!(Compiler::new().compile(&program).is_err());
    assert!(
        X86FreestandingBackend::new()
            .compile_program(&program)
            .is_err()
    );
}

use cml::ir::Ir;
use cml::x86_freestanding::{CompileError, X86FreestandingBackend};
use cml::{lower, parser};

#[test]
fn d5_times_identity_does_not_dispatch_to_x86_imul_without_admission() {
    let expressions = parser::parse("(* 3 7)").expect("surface source must parse");
    let program = lower::lower_program(&expressions).expect("surface source must lower");
    let [Ir::App { func, args }] = program.as_slice() else {
        panic!("expected a call carrying the resolved identity, got {program:?}");
    };
    assert!(matches!(
        func.as_ref(),
        Ir::Sid(sens::DomainIdentity::D5(identity))
            if identity == &sens::CoreD5::from_word(sens::Bit5::new(0b10110).unwrap())
    ));
    assert_eq!(args, &[Ir::Int(3), Ir::Int(7)]);
    assert_eq!(
        X86FreestandingBackend::new().compile_program(&program),
        Err(CompileError::LegacyIdentityForbidden)
    );
}

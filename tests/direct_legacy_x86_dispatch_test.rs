use cml::{
    ir::Ir,
    parser,
    x86_freestanding::{CompileError, X86FreestandingBackend},
};

#[test]
fn flat_eight_bit_callable_spellings_are_rejected_by_the_reader() {
    for source in [
        "(00000101 (quote (A B)))",
        "(00000100 (quote A) (quote B))",
        "(11111111 (quote A))",
    ] {
        let error = parser::parse(source)
            .expect_err("flat-eight source must be rejected before backend dispatch");
        assert!(
            error.to_string().contains("retired eight-bit SID token"),
            "{source}: unexpected parser error: {error}"
        );
    }
}

#[test]
fn transitional_domain_identity_call_is_rejected_without_x86_mechanism() {
    let car = sens::DomainIdentity::D3(sens::Bija3::from_word(
        sens::Bit3::new(0b100).unwrap(),
    ));
    let program = [Ir::App {
        func: Box::new(Ir::Sid(car)),
        args: vec![Ir::Nil],
    }];

    assert_eq!(
        X86FreestandingBackend::new().compile_program(&program),
        Err(CompileError::LegacyIdentityForbidden)
    );
}

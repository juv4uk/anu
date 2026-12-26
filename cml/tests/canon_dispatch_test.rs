//! Contract 12 does not admit executable callable mechanisms for these old
//! surface aliases. Keep their reader/lowering behavior visible without
//! treating spelling or legacy identity as compiler authority.

use cml::{canon, ir::Ir, lower::lower_program, parser};

#[test]
fn legacy_surfaces_resolve_identity_but_have_no_compiler_operation_metadata() {
    for surface in ["як-є", "за-умовою", "функція", "визначити"] {
        let identity = canon::callable_semantic_id(surface)
            .unwrap_or_else(|| panic!("SENS registry should provide identity for {surface:?}"));
        assert!(
            canon::find_operation_by_id(identity).is_none(),
            "SENS identity for {surface:?} must not imply a CML compiler mechanism"
        );
    }
}

#[test]
fn legacy_surfaces_remain_non_executable_without_verified_sens_roles() {
    for source in [
        "(як-є (1 2))",
        "(за-умовою (t 1))",
        "(функція (x) x)",
        "(визначити f (функція (x) x))",
    ] {
        let expressions = parser::parse(source).expect("legacy source should remain inspectable");
        let program = lower_program(&expressions).expect("legacy source should remain lowerable");
        assert!(
            matches!(program.as_slice(), [Ir::App { .. }]),
            "{source}: unadmitted form must not become executable IR: {program:?}"
        );
    }
}

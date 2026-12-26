use sens::{Bija3, Bit3, CompilerLoweringRole, CoreDomainIdentity};

fn cond_identity() -> CoreDomainIdentity {
    CoreDomainIdentity::D3(Bija3::from_word(Bit3::new(0b110).unwrap()))
}

#[test]
fn current_cond_role_comes_from_sens_contract12_authority() {
    let input = sens::compiler_semantic_input_from_sens(cond_identity())
        .expect("SENS compiler-role law must execute and validate");
    let input = input.expect("SENS must admit the current COND identity");

    assert_eq!(input.identity, cond_identity());
    assert_eq!(input.lowering_role, CompilerLoweringRole::CondForm);
    assert_eq!(input.semantic_status, "current");
    assert_eq!(input.language_contract_version, "12.0");
    assert_eq!(input.authority_path, "language-contract.lisp");
    assert_eq!(input.authority_sha256.len(), 64);
    assert!(!input.authority_ref.is_empty());
    assert!(!input.proof_ref.is_empty());
}

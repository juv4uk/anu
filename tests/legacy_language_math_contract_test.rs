//! Contract 12 boundaries for the historical human reader and current exact-domain identities.

use cml::ast::Expr;
use cml::parser;

#[test]
fn every_flat_eight_bit_token_is_rejected_before_lowering() {
    for byte in 0u16..=255 {
        let bits = format!("{byte:08b}");
        let source = format!("(+ {bits} 1)");
        let error = parser::parse(&source)
            .expect_err("retired flat-eight identity must not enter arithmetic or lowering");
        assert!(
            error.to_string().contains("retired eight-bit SID token"),
            "{source}: unexpected parser error: {error}"
        );
    }
}

#[test]
fn equal_payloads_with_different_domain_widths_remain_distinct() {
    let expressions = parser::parse_canonical_binary("001 0001")
        .expect("canonical exact-domain words must parse");
    let [Expr::DomainIdentity(d3), Expr::DomainIdentity(d4)] = expressions.as_slice() else {
        panic!("expected one D3 and one D4 identity, got {expressions:?}");
    };

    assert_eq!(d3.packed_bits(), d4.packed_bits());
    assert_eq!((d3.width(), d4.width()), (3, 4));
    assert_ne!(d3, d4);
}

#[test]
fn decimal_values_and_quoted_bytes_do_not_mint_domain_identity() {
    assert_eq!(parser::parse("101").unwrap(), vec![Expr::Integer(101)]);
    assert_eq!(
        parser::parse("\"00000101\"").unwrap(),
        vec![Expr::String("00000101".to_string())]
    );
}

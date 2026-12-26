use cml::parser;

#[test]
fn c_backend_input_cannot_use_flat_eight_bit_car_alias() {
    let error = parser::parse("(00000101 (quote (A B)))")
        .expect_err("flat-eight byte must not reach C backend dispatch");
    assert!(error.to_string().contains("retired eight-bit SID token"));
}

#[test]
fn c_backend_input_cannot_use_flat_eight_bit_cons_alias() {
    let error = parser::parse("(00000100 (quote A) (quote B))")
        .expect_err("flat-eight byte must not reach C backend dispatch");
    assert!(error.to_string().contains("retired eight-bit SID token"));
}

#[test]
fn c_backend_input_cannot_use_unknown_flat_eight_bit_alias() {
    let error = parser::parse("(11111111 (quote A))")
        .expect_err("unknown flat-eight byte must be rejected before backend dispatch");
    assert!(error.to_string().contains("retired eight-bit SID token"));
}

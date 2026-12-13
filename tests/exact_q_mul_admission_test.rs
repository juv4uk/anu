use cml::canon;

#[test]
fn d5_times_residency_does_not_imply_compiler_mechanism_admission() {
    let times = sens::DomainIdentity::D5(sens::CoreD5::from_word(
        sens::Bit5::new(0b10110).unwrap(),
    ));

    assert_eq!((times.width(), times.packed_bits()), (5, 0b10110));
    assert!(
        canon::find_operation_by_id(times).is_none(),
        "D5:10110 identity is not evidence of an admitted compiler operation"
    );
}

use histogram_core::{parse_values, HistError, Histogram};

#[test]
fn empty_input_is_rejected() {
    let values = parse_values("   \n# only comments\n").unwrap();
    assert!(values.is_empty());
    assert_eq!(
        Histogram::build(&values, 5, None),
        Err(HistError::EmptyInput)
    );
}

#[test]
fn width_flag_must_be_positive() {
    let values = vec![1.0, 2.0, 3.0];
    assert_eq!(
        Histogram::build(&values, 3, Some(-2.0)),
        Err(HistError::BadWidth)
    );
}

use histogram_core::{parse_values, render, HistError, Histogram};

fn sample() -> Vec<f64> {
    vec![120.0, 300.0, 600.0, 900.0, 3600.0, 3600.0, 3600.0]
}

#[test]
fn bins_cover_every_sample() {
    let hist = Histogram::build(&sample(), 4, None).unwrap();
    assert_eq!(hist.total, 7);
    assert_eq!(hist.bins.len(), 4);
    let counted: usize = hist.bins.iter().map(|bin| bin.count).sum();
    assert_eq!(counted, 7);
}

#[test]
fn right_edge_lands_in_last_bin() {
    let hist = Histogram::build(&sample(), 4, None).unwrap();
    assert_eq!(hist.bins[0].count, 4);
    assert_eq!(hist.bins[3].count, 3);
    assert_eq!(hist.bins[3].high, 3600.0);
}

#[test]
fn equal_samples_fall_back_to_unit_width() {
    let hist = Histogram::build(&[5.0, 5.0, 5.0], 3, None).unwrap();
    assert_eq!(hist.bins[0].count, 3);
    assert_eq!(hist.bins[0].low, 5.0);
    assert_eq!(hist.bins[0].high, 6.0);
}

#[test]
fn fixed_width_overrides_the_span() {
    let hist = Histogram::build(&sample(), 4, Some(1000.0)).unwrap();
    assert_eq!(hist.bins[0].high, 1120.0);
    assert_eq!(hist.bins[3].count, 3);
}

#[test]
fn rejects_bad_arguments() {
    assert_eq!(Histogram::build(&[], 4, None), Err(HistError::EmptyInput));
    assert_eq!(
        Histogram::build(&[1.0], 0, None),
        Err(HistError::BadBinCount(0))
    );
    assert_eq!(
        Histogram::build(&[1.0], 4, Some(0.0)),
        Err(HistError::BadWidth)
    );
}

#[test]
fn parses_comments_and_commas() {
    let values = parse_values("1, 2 # trailing\n3\n\n").unwrap();
    assert_eq!(values, vec![1.0, 2.0, 3.0]);
}

#[test]
fn reports_offending_line() {
    let err = parse_values("1\nnope\n").unwrap_err();
    assert_eq!(err.line, 2);
    assert_eq!(err.token, "nope");
}

#[test]
fn render_has_one_line_per_bin() {
    let hist = Histogram::build(&sample(), 4, None).unwrap();
    let chart = render(&hist, 20);
    assert_eq!(chart.lines().count(), 4);
    assert!(chart.contains('#'));
}

//! Core histogram construction for numeric samples.
//!
//! The bucketing maths lives here so the CLI wrapper in `main.rs` stays thin
//! and the bin assignment rules can be tested without touching the filesystem.

use std::fmt;

/// Hard upper bound on the number of bins.
pub const MAX_BINS: usize = 200;

/// Default bin count when the flag is omitted.
pub const DEFAULT_BINS: usize = 10;

/// Errors returned while building a [`Histogram`].
#[derive(Debug, PartialEq, Eq)]
pub enum HistError {
    /// No samples were supplied.
    EmptyInput,
    /// The requested bin count is zero or above [`MAX_BINS`].
    BadBinCount(usize),
    /// A width of zero, a negative width, or a non-finite width.
    BadWidth,
}

impl fmt::Display for HistError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HistError::EmptyInput => write!(f, "input contained no samples"),
            HistError::BadBinCount(n) => write!(f, "bin count {n} is outside 1..={MAX_BINS}"),
            HistError::BadWidth => write!(f, "bin width must be greater than zero"),
        }
    }
}

impl std::error::Error for HistError {}

/// A parse failure, reported with the offending 1-based line number.
#[derive(Debug, PartialEq, Eq)]
pub struct ParseError {
    pub line: usize,
    pub token: String,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {:?} is not a number", self.line, self.token)
    }
}

impl std::error::Error for ParseError {}

/// One bucket: the half-open range `[low, high)` and how many samples it holds.
#[derive(Debug, Clone, PartialEq)]
pub struct Bin {
    pub low: f64,
    pub high: f64,
    pub count: usize,
}

/// Bucketed view of a numeric sample set.
#[derive(Debug, Clone, PartialEq)]
pub struct Histogram {
    pub bins: Vec<Bin>,
    pub min: f64,
    pub max: f64,
    pub total: usize,
}

impl Histogram {
    /// Bucket `values` into `count` bins.
    ///
    /// When `width` is `None` the span `max - min` is split evenly. A
    /// degenerate span, where every sample is equal, falls back to a width of
    /// `1.0` so the single occupied bucket still renders.
    pub fn build(values: &[f64], count: usize, width: Option<f64>) -> Result<Self, HistError> {
        if values.is_empty() {
            return Err(HistError::EmptyInput);
        }
        if count == 0 || count > MAX_BINS {
            return Err(HistError::BadBinCount(count));
        }

        let min = values.iter().copied().fold(f64::INFINITY, f64::min);
        let max = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);

        let width = match width {
            Some(w) if w > 0.0 && w.is_finite() => w,
            Some(_) => return Err(HistError::BadWidth),
            None => {
                let span = max - min;
                if span <= 0.0 {
                    1.0
                } else {
                    span / count as f64
                }
            }
        };

        let mut bins: Vec<Bin> = (0..count)
            .map(|i| Bin {
                low: min + width * i as f64,
                high: min + width * (i + 1) as f64,
                count: 0,
            })
            .collect();

        for value in values {
            let mut index = ((value - min) / width).floor() as usize;
            if index >= count {
                index = count - 1;
            }
            bins[index].count += 1;
        }

        Ok(Histogram {
            bins,
            min,
            max,
            total: values.len(),
        })
    }

    /// Highest per-bin count, used to scale the drawn bars.
    pub fn peak(&self) -> usize {
        self.bins.iter().map(|bin| bin.count).max().unwrap_or(0)
    }
}

/// Parse whitespace or comma separated numbers.
///
/// `#` starts a comment that runs to the end of the line, which keeps the
/// sample files self-documenting.
pub fn parse_values(text: &str) -> Result<Vec<f64>, ParseError> {
    let mut values = Vec::new();
    for (index, raw) in text.lines().enumerate() {
        let line = raw.split('#').next().unwrap_or("");
        for token in line.split(|c: char| c.is_whitespace() || c == ',') {
            if token.is_empty() {
                continue;
            }
            match token.parse::<f64>() {
                Ok(value) if value.is_finite() => values.push(value),
                _ => {
                    return Err(ParseError {
                        line: index + 1,
                        token: token.to_string(),
                    })
                }
            }
        }
    }
    Ok(values)
}

/// Render an ASCII chart, one line per bin.
pub fn render(hist: &Histogram, bar_width: usize) -> String {
    let peak = hist.peak().max(1);
    let mut out = String::new();
    for bin in &hist.bins {
        let filled = (bin.count * bar_width) / peak;
        let bar: String = std::iter::repeat('#').take(filled).collect();
        out.push_str(&format!(
            "{:>8.2} .. {:>8.2} | {:<width$} {}\n",
            bin.low,
            bin.high,
            bar,
            bin.count,
            width = bar_width
        ));
    }
    out
}

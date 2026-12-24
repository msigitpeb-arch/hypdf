use super::outline::{short, Outline, Token};

/// Largest allowed move of a point: 1/6000 inch, invisible in print and on screen.
const MAX_ERROR: f64 = 0.012;
const SAMPLE: usize = 800;
const MIN_SAMPLE: usize = 200;
const SMALLEST_STEP: f64 = 0.06;
const LARGEST_STEP: f64 = 1.0;
const SEARCH_RATIO: f64 = 1.0002;
/// Share of points that must lie on the grid; the rest is a few hand-placed outlines.
const ON_GRID: f64 = 0.98;

/// Converted outlines usually sit on a coarse grid (for example 1/450 inch). Whole grid
/// steps are much shorter to store than decimals.
pub struct Grid {
    step: Option<(f64, f64)>,
}

impl Grid {
    pub fn detect(outlines: &[Outline]) -> Self {
        let axis = |parity| {
            let values: Vec<f64> = outlines
                .iter()
                .flat_map(|o| coordinates(o).skip(parity).step_by(2))
                .map(f64::abs)
                .filter(|v| *v > SMALLEST_STEP)
                .take(SAMPLE)
                .collect();
            largest_step(&values)
        };
        Self { step: axis(0).zip(axis(1)) }
    }

    /// Returns the scale to draw with and the path, in grid steps if every point fits.
    pub fn path(&self, outline: &Outline) -> ((String, String), Vec<u8>) {
        match self.step.filter(|step| fits(outline, *step)) {
            Some(step) => ((short(step.0, 6), short(step.1, 6)), write(outline, step, 0)),
            None => (("1".into(), "1".into()), write(outline, (1.0, 1.0), 2)),
        }
    }
}

fn coordinates(outline: &Outline) -> impl Iterator<Item = f64> + '_ {
    outline.path.iter().filter_map(|token| match token {
        Token::Number(value) => Some(*value),
        Token::Operator(_) => None,
    })
}

fn error(value: f64, step: f64) -> f64 {
    (value - (value / step).round() * step).abs()
}

fn largest_step(values: &[f64]) -> Option<f64> {
    if values.len() < MIN_SAMPLE {
        return None;
    }
    let share = |step: f64| {
        let hits = values.iter().filter(|v| error(**v, step) <= MAX_ERROR).count();
        hits as f64 / values.len() as f64
    };
    let mut best: Option<(f64, f64)> = None;
    let mut step = LARGEST_STEP;
    while step > SMALLEST_STEP {
        let hits = share(step);
        match best {
            Some((_, hits_before)) if hits <= hits_before => {}
            _ if hits >= ON_GRID => best = Some((step, hits)),
            // Past the first match, only its close neighbours can be the same grid.
            Some((found, _)) if step < found * 0.98 => break,
            _ => {}
        }
        step /= SEARCH_RATIO;
    }
    best.map(|(step, _)| step)
}

fn fits(outline: &Outline, step: (f64, f64)) -> bool {
    coordinates(outline)
        .enumerate()
        .all(|(index, v)| error(v, if index % 2 == 0 { step.0 } else { step.1 }) <= MAX_ERROR)
}

fn write(outline: &Outline, step: (f64, f64), decimals: usize) -> Vec<u8> {
    let mut parts = Vec::with_capacity(outline.path.len());
    let mut horizontal = true;
    for token in &outline.path {
        parts.push(match token {
            Token::Operator(name) => (*name).to_owned(),
            Token::Number(value) => {
                let unit = if horizontal { step.0 } else { step.1 };
                horizontal = !horizontal;
                short(value / unit, decimals)
            }
        });
    }
    parts.join(" ").into_bytes()
}

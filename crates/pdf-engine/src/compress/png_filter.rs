const FILTERS: u8 = 5;

#[derive(Debug, Clone, Copy)]
pub struct Layout {
    width: usize,
    height: usize,
    components: usize,
}

impl Layout {
    pub fn new(width: i32, height: i32) -> Option<Self> {
        let (width, height) = (usize::try_from(width).ok()?, usize::try_from(height).ok()?);
        (width > 0 && height > 0).then_some(Self { width, height, components: 1 })
    }

    pub fn with_components_for(self, bytes: usize) -> Option<Self> {
        let pixels = self.width.checked_mul(self.height)?;
        let components = bytes / pixels;
        let exact = bytes.is_multiple_of(pixels) && matches!(components, 1 | 3 | 4);
        exact.then_some(Self { components, ..self })
    }

    pub fn decode_parms(&self) -> String {
        format!(
            "<</Predictor 15/Colors {}/BitsPerComponent 8/Columns {}>>",
            self.components, self.width
        )
    }
}

/// Picks the PNG filter with the smallest absolute residual for each row.
pub fn encode(plain: &[u8], layout: Layout) -> Vec<u8> {
    let stride = layout.width * layout.components;
    let mut out = Vec::with_capacity(plain.len() + layout.height);
    let mut previous = vec![0; stride];
    let mut candidate = vec![0; stride];
    let mut best = vec![0; stride];
    for row in plain.chunks_exact(stride) {
        let mut best_cost = u64::MAX;
        let mut best_filter = 0;
        for filter in 0..FILTERS {
            let cost = apply(filter, row, &previous, layout.components, &mut candidate);
            if cost < best_cost {
                best_cost = cost;
                best_filter = filter;
                std::mem::swap(&mut best, &mut candidate);
            }
        }
        out.push(best_filter);
        out.extend_from_slice(&best);
        previous.copy_from_slice(row);
    }
    out
}

fn apply(filter: u8, row: &[u8], up: &[u8], bpp: usize, out: &mut [u8]) -> u64 {
    let mut cost = 0;
    for i in 0..row.len() {
        let (left, corner) = if i >= bpp { (row[i - bpp], up[i - bpp]) } else { (0, 0) };
        let predicted = match filter {
            0 => 0,
            1 => left,
            2 => up[i],
            3 => ((u16::from(left) + u16::from(up[i])) / 2) as u8,
            _ => paeth(left, up[i], corner),
        };
        out[i] = row[i].wrapping_sub(predicted);
        cost += u64::from((out[i] as i8).unsigned_abs());
    }
    cost
}

fn paeth(left: u8, up: u8, corner: u8) -> u8 {
    let estimate = i16::from(left) + i16::from(up) - i16::from(corner);
    let distance = |v: u8| (estimate - i16::from(v)).abs();
    if distance(left) <= distance(up) && distance(left) <= distance(corner) {
        left
    } else if distance(up) <= distance(corner) {
        up
    } else {
        corner
    }
}

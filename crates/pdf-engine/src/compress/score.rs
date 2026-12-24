use image::DynamicImage;

/// Block side and blur at `BASE_DPI`. In coarser scans each pixel is printed larger, so
/// both shrink and smaller damage counts.
const BLOCK: f32 = 24.0;
const BLUR_SIGMA: f32 = 0.7;
const BASE_DPI: f32 = 150.0;
const MIN_SCALE: f32 = 0.75;
/// Blocks flatter than this are paper texture, not content.
const MIN_CONTRAST: f32 = 7.0;
/// Colour counts only where it is clearly part of the content, such as a stamp; the eye
/// sees colour detail less sharply, so its errors weigh half.
const MIN_COLOUR_CONTRAST: f32 = 16.0;
const COLOUR_WEIGHT: f32 = 0.5;
const RELATIVE_CONTRAST: f32 = 0.25;
/// Judging by the worst part of a page: an average once hid a blurred page.
const WORST_SHARE: f32 = 0.05;
const MIN_BLOCKS: usize = 5;

struct Block {
    values: Vec<f32>,
    contrast: f32,
}

#[derive(Clone, Copy)]
struct Grain {
    block: usize,
    kernel: [f32; 5],
}

impl Grain {
    fn at(dpi: f32) -> Self {
        let scale = (dpi / BASE_DPI).clamp(MIN_SCALE, 1.0);
        let sigma = BLUR_SIGMA * scale;
        let weights = [2.0_f32, 1.0, 0.0, 1.0, 2.0].map(|d| (-d * d / (2.0 * sigma * sigma)).exp());
        let total: f32 = weights.iter().sum();
        Self { block: (BLOCK * scale).round() as usize, kernel: weights.map(|w| w / total) }
    }
}

/// Reference image split into blocks, for luma (text) and two colour differences (stamps).
pub struct Reference {
    planes: Vec<Vec<Block>>,
    grain: Grain,
}

impl Reference {
    pub fn new(image: &DynamicImage, dpi: f32) -> Self {
        let grain = Grain::at(dpi);
        Self { planes: planes(image, grain), grain }
    }

    /// 1.0 means the worst blocks are indistinguishable from the original.
    pub fn score(&self, test: &DynamicImage) -> f32 {
        self.planes
            .iter()
            .zip(planes(test, self.grain))
            .enumerate()
            .filter_map(|(index, (reference, test))| match index {
                0 => plane_score(reference, &test, MIN_CONTRAST),
                _ => plane_score(reference, &test, MIN_COLOUR_CONTRAST)
                    .map(|score| 1.0 - (1.0 - score) * COLOUR_WEIGHT),
            })
            .fold(1.0, f32::min)
    }
}

fn plane_score(reference: &[Block], test: &[Block], min_contrast: f32) -> Option<f32> {
    let mut contrasts: Vec<f32> = reference.iter().map(|b| b.contrast).collect();
    contrasts.sort_by(f32::total_cmp);
    let high = *contrasts.get(contrasts.len() * 95 / 100)?;
    let threshold = min_contrast.max(RELATIVE_CONTRAST * high);
    let mut scores: Vec<f32> = reference
        .iter()
        .zip(test)
        .filter(|(r, _)| r.contrast > threshold)
        .map(|(r, t)| 1.0 - mean_square(&r.values, &t.values) / (r.contrast * r.contrast))
        .collect();
    if scores.len() < MIN_BLOCKS {
        return None;
    }
    scores.sort_by(f32::total_cmp);
    let worst = ((scores.len() as f32 * WORST_SHARE) as usize).max(3);
    Some(scores[..worst].iter().sum::<f32>() / worst as f32)
}

fn mean_square(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b).map(|(x, y)| (x - y) * (x - y)).sum::<f32>() / a.len() as f32
}

fn planes(image: &DynamicImage, grain: Grain) -> Vec<Vec<Block>> {
    let (width, height) = (image.width() as usize, image.height() as usize);
    let split = |plane: Vec<f32>| {
        blocks(&blur(&plane, width, height, grain.kernel), width, height, grain.block)
    };
    if !image.color().has_color() {
        return vec![split(image.to_luma8().iter().map(|v| f32::from(*v)).collect())];
    }
    let rgb = image.to_rgb8();
    let plane = |weights: [f32; 3]| {
        let mix = |p: &image::Rgb<u8>| (0..3).map(|i| weights[i] * f32::from(p.0[i])).sum();
        split(rgb.pixels().map(mix).collect())
    };
    vec![plane([0.299, 0.587, 0.114]), plane([0.5, -0.419, -0.081]), plane([-0.169, -0.331, 0.5])]
}

fn blur(plane: &[f32], width: usize, height: usize, kernel: [f32; 5]) -> Vec<f32> {
    let clamp = |i: usize, k: usize, max: usize| (i + k).saturating_sub(2).min(max - 1);
    let mut rows = vec![0.0; plane.len()];
    let mut out = vec![0.0; plane.len()];
    for y in 0..height {
        for x in 0..width {
            rows[y * width + x] =
                (0..5).map(|k| kernel[k] * plane[y * width + clamp(x, k, width)]).sum();
        }
    }
    for y in 0..height {
        for x in 0..width {
            out[y * width + x] =
                (0..5).map(|k| kernel[k] * rows[clamp(y, k, height) * width + x]).sum();
        }
    }
    out
}

fn blocks(plane: &[f32], width: usize, height: usize, block: usize) -> Vec<Block> {
    let mut out = Vec::with_capacity((width / block) * (height / block));
    for top in (0..height / block).map(|y| y * block) {
        for left in (0..width / block).map(|x| x * block) {
            let mut values = Vec::with_capacity(block * block);
            for y in top..top + block {
                values.extend_from_slice(&plane[y * width + left..y * width + left + block]);
            }
            let mean = values.iter().sum::<f32>() / values.len() as f32;
            values.iter_mut().for_each(|v| *v -= mean);
            let contrast = (values.iter().map(|v| v * v).sum::<f32>() / values.len() as f32).sqrt();
            out.push(Block { values, contrast });
        }
    }
    out
}

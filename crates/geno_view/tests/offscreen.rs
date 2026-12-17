//! The renderer checked by numbers, off screen, on the software adapter: a known cell must show
//! at the right place, with the right size and colour.

use geno_gpu::{Adapter, GpuSim};
use geno_sim::shape::{grow_along, sphere};
use geno_sim::{Cells, EngineError, Params};
use geno_view::{Camera, Look, Mode, Renderer, STILL, still};

const SIZE: u32 = 200;

/// A soil surface so far below that it stays out of the picture.
fn no_ground() -> Params {
    Params {
        surface: -1000.0,
        ..Params::default()
    }
}

/// One cell of radius 1 at the origin, seen level from 20 away.
fn scene(youth: f32, stretch: f32) -> (Cells, Look) {
    let centre = [0.0; 3];
    let mut cells = Cells::empty(4);
    cells.count = 1;
    cells.pr[0] = [centre[0], centre[1], centre[2], 1.0];
    cells.shape[0] = grow_along(&sphere(1.0, [0.0, 1.0, 0.0]), &[0.0, 1.0, 0.0], stretch);
    cells.youth[0] = youth;
    let look = Look {
        mode: Mode::Youth,
        ..Look::new(Camera {
            target: centre,
            yaw: 0.0,
            pitch: 0.0,
            distance: 20.0,
        })
    };
    (cells, look)
}

/// One picture at a time: creating several software devices at once crashed the test binary
/// (access violation, 2026-11-25), like the hang noted in geno_gpu's tests.
fn picture(p: &Params, cells: &Cells, look: &Look) -> Result<Vec<u8>, EngineError> {
    static ONE_AT_A_TIME: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _turn = ONE_AT_A_TIME
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let mut sim = GpuSim::new(p, cells, Adapter::Software)?;
    let renderer = Renderer::new(sim.device(), STILL);
    still(&mut sim, &renderer, p, look, SIZE, SIZE)
}

fn pixel(picture: &[u8], x: u32, y: u32) -> [u8; 4] {
    let at = ((y * SIZE + x) * 4) as usize;
    [picture[at], picture[at + 1], picture[at + 2], picture[at + 3]]
}

/// Width and height, in pixels, of what is not the air colour.
fn covered(picture: &[u8]) -> (u32, u32) {
    let air = pixel(picture, 2, 2);
    let (mut x, mut y) = ((SIZE, 0), (SIZE, 0));
    for py in 0..SIZE {
        for px in 0..SIZE {
            if pixel(picture, px, py) != air {
                x = (x.0.min(px), x.1.max(px));
                y = (y.0.min(py), y.1.max(py));
            }
        }
    }
    (x.1.saturating_sub(x.0) + 1, y.1.saturating_sub(y.0) + 1)
}

#[test]
fn a_young_cell_shows_yellow_in_the_middle_and_air_around() -> Result<(), EngineError> {
    let p = no_ground();
    let (cells, look) = scene(1.0, 0.0);
    let picture = picture(&p, &cells, &look)?;
    // Top of the scale is yellow (253, 231, 37), dimmed a little by the shading.
    let [r, g, b, _] = pixel(&picture, SIZE / 2, SIZE / 2);
    assert!(r > 180 && g > 160 && b < 90, "middle is {r} {g} {b}");
    assert_eq!(pixel(&picture, 3, 3), [246, 244, 238, 255]);
    Ok(())
}

#[test]
fn a_mature_cell_shows_dark_purple() -> Result<(), EngineError> {
    let p = no_ground();
    let (cells, look) = scene(0.0, 0.0);
    let picture = picture(&p, &cells, &look)?;
    let [r, g, b, _] = pixel(&picture, SIZE / 2, SIZE / 2);
    assert!(r < 90 && g < 40 && b > 50 && b > r, "middle is {r} {g} {b}");
    Ok(())
}

#[test]
fn a_cell_has_its_true_size_and_shape() -> Result<(), EngineError> {
    let p = no_ground();
    // The outline of a sphere of radius 1 seen from 20 away, in a 0.6 rad field of view.
    let wide = SIZE as f32 * (1.0f32 / 20.0).asin().tan() / 0.3f32.tan();
    let (cells, look) = scene(1.0, 0.0);
    let (w, h) = covered(&picture(&p, &cells, &look)?);
    assert!(
        (w as f32 - wide).abs() <= 2.5 && (h as f32 - wide).abs() <= 2.5,
        "{w} x {h}, expected {wide}"
    );
    // Twice as long upward: twice as tall, no wider.
    let (cells, look) = scene(1.0, 1.0);
    let (w2, h2) = covered(&picture(&p, &cells, &look)?);
    assert!(
        (h2 as f32 - 2.0 * wide).abs() <= 3.0 && (w2 as f32 - wide).abs() <= 2.5,
        "{w2} x {h2}"
    );
    Ok(())
}

#[test]
fn cutting_hides_the_near_half() -> Result<(), EngineError> {
    let p = no_ground();
    let (mut cells, look) = scene(1.0, 0.0);
    // Nudge the cell toward the camera (which stands on -x at yaw 0): it is on the near side.
    cells.pr[0][0] -= 0.5;
    let cut = Look { cut: true, ..look };
    let picture = picture(&p, &cells, &cut)?;
    assert!(
        picture
            .as_chunks::<4>()
            .0
            .iter()
            .all(|px| *px == [246, 244, 238, 255])
    );
    // Pushed to the far side, it shows again.
    cells.pr[0][0] += 1.0;
    let (w, _) = covered(&self::picture(&p, &cells, &cut)?);
    assert!(w > 20, "only {w} pixels wide");
    Ok(())
}

/// Pixels that are not the air colour, as a mask.
fn mask(picture: &[u8]) -> Vec<bool> {
    let air = pixel(picture, 2, 2);
    picture.as_chunks::<4>().0.iter().map(|px| *px != air).collect()
}

#[test]
fn a_division_does_not_change_the_silhouette() -> Result<(), EngineError> {
    use geno_sim::shape::{PLATE, PLATE_DIR};
    let p = no_ground();
    // A cell twice as long upward, its plate across its length about to reach its wall.
    let (mut cells, look) = scene(1.0, 1.0);
    let up = [0.0, 1.0, 0.0];
    cells.shape[0][PLATE_DIR..PLATE_DIR + 3].copy_from_slice(&up);
    let rim = geno_sim::cut::rim(&cells.shape[0], &up);
    cells.shape[0][PLATE] = rim - 0.5 * p.plate_speed;
    let before = mask(&picture(&p, &cells, &look)?);
    geno_sim::rules::divide(&mut cells, &p, 0);
    assert_eq!(cells.count, 2);
    let after = mask(&picture(&p, &cells, &look)?);
    let changed = before.iter().zip(&after).filter(|(a, b)| a != b).count();
    let shown = before.iter().filter(|&&a| a).count();
    assert!(shown > 1000, "only {shown} pixels of cell");
    assert!(
        changed as f32 <= 0.005 * before.len() as f32,
        "{changed} pixels changed out of {}",
        before.len()
    );
    Ok(())
}

#[test]
fn a_plate_shows_through_the_cell() -> Result<(), EngineError> {
    use geno_sim::shape::{PLATE, PLATE_DIR};
    let p = no_ground();
    let (mut cells, look) = scene(1.0, 0.0);
    let plain = pixel(&picture(&p, &cells, &look)?, SIZE / 2, SIZE / 2);
    // A plate facing the camera (which stands on -x), half way to the wall.
    cells.shape[0][PLATE_DIR..PLATE_DIR + 3].copy_from_slice(&[1.0, 0.0, 0.0]);
    cells.shape[0][PLATE] = 0.5;
    let laid = pixel(&picture(&p, &cells, &look)?, SIZE / 2, SIZE / 2);
    let sum = |px: [u8; 4]| u32::from(px[0]) + u32::from(px[1]) + u32::from(px[2]);
    assert!(
        sum(laid) as f32 <= 0.75 * sum(plain) as f32,
        "{laid:?} against {plain:?}"
    );
    Ok(())
}

#[test]
fn a_half_cell_shows_its_flat_face() -> Result<(), EngineError> {
    use geno_sim::shape::FACES;
    let p = no_ground();
    let (cells, look) = scene(1.0, 0.0);
    let (w, h) = covered(&picture(&p, &cells, &look)?);
    // Only the lower half of the ball is left: a flat face upward, through the centre.
    let mut half = cells.clone();
    let f = FACES[0];
    half.shape[0][f..f + 4].copy_from_slice(&[0.0, 1.0, 0.0, 0.0]);
    let (w2, h2) = covered(&picture(&p, &half, &look)?);
    assert!(
        (h2 as f32 - 0.5 * h as f32).abs() <= 2.5 && (w2 as f32 - w as f32).abs() <= 2.5,
        "{w2} x {h2} against {w} x {h}"
    );
    Ok(())
}

/// The view reads the card's per-cell buffer of life directly: its copy of the layout must be
/// the card's, or every cell after the first reads another cell's youth (2026-12-17: a sixth row
/// added on the card scattered young cells across the drawn hypocotyl).
#[test]
fn the_view_reads_the_cells_life_laid_out_as_the_card_writes_it() {
    let line = |source: &str| {
        source
            .lines()
            .find(|l| l.starts_with("struct Life "))
            .map(str::to_owned)
    };
    let card = line(include_str!("../../geno_gpu/shaders/common.wgsl"));
    let view = line(include_str!("../shaders/cells.wgsl"));
    assert!(card.is_some());
    assert_eq!(card, view);
}

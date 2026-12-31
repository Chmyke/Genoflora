//! Pictures drawn without a window, judged by their pixels.

use geno_plant::{Genome, Plant};
use geno_view::scene::{Mode, Scene};
use geno_view::{Camera, Renderer, STILL, card};
use std::sync::{LazyLock, Mutex};

const WIDE: u32 = 300;
const HIGH: u32 = 400;

struct Studio {
    plant: Plant,
    renderer: Mutex<Renderer>,
}

static STUDIO: LazyLock<Studio> = LazyLock::new(|| {
    let mut plant = Plant::seed(Genome::default());
    (0..160).for_each(|_| plant.step());
    let (device, queue) = card().expect("a graphics card");
    Studio {
        plant,
        renderer: Mutex::new(Renderer::new(device, queue, STILL)),
    }
});

fn camera(scene: &Scene) -> Camera {
    Camera::framing(scene.low, scene.high, WIDE as f32 / HIGH as f32)
}

fn picture(scene: &Scene, camera: &Camera) -> Vec<[u8; 4]> {
    let rgba = STUDIO
        .renderer
        .lock()
        .expect("the renderer")
        .still(scene, camera, WIDE, HIGH)
        .expect("a picture");
    rgba.as_chunks().0.to_vec()
}

fn green(p: &[u8; 4]) -> bool {
    let [r, g, b, _] = p.map(f32::from);
    g > 1.12 * r && g > 1.4 * b
}

#[test]
fn a_seedling_is_green_above_the_soil_and_not_under_it() {
    let scene = Scene::of(&STUDIO.plant, Mode::Natural, false);
    let shot = picture(&scene, &camera(&scene));
    let rows: Vec<usize> = shot
        .as_chunks::<{ WIDE as usize }>()
        .0
        .iter()
        .map(|row| row.iter().filter(|p| green(p)).count())
        .collect();
    let (top, bottom) = rows.split_at(HIGH as usize / 2);
    // WHY only 200: the whole plant is framed, and its thin stem is now far higher than its leaves are
    // wide. It covers 436 points.
    assert!(
        top.iter().sum::<usize>() > 200,
        "{} green points in the upper half",
        top.iter().sum::<usize>()
    );
    assert!(
        bottom[HIGH as usize / 4..].iter().sum::<usize>() < 20,
        "the root is drawn green"
    );
}

#[test]
fn the_camera_sees_the_whole_plant() {
    let scene = Scene::of(&STUDIO.plant, Mode::Natural, false);
    let shot = picture(&scene, &camera(&scene));
    let edge = |x: usize, y: usize| green(&shot[y * WIDE as usize + x]);
    let (w, h) = (WIDE as usize, HIGH as usize);
    assert!((0..w).all(|x| !edge(x, 0)) && (0..h).all(|y| !edge(0, y) && !edge(w - 1, y)));
}

#[test]
fn the_same_scene_gives_the_same_picture() {
    let scene = Scene::of(&STUDIO.plant, Mode::Natural, false);
    assert!(picture(&scene, &camera(&scene)) == picture(&scene, &camera(&scene)));
}

/// The roadmap wants cells, never a smooth surface laid over them: near by, the skin must show the
/// grooves between its cells. Seen from all around: from one side alone, a stem that leaned another way in
/// the sun halved the figure, its cells as plain as ever. Smoothed over on purpose: 6.2 and
/// 6.6 on two plants; with its grooves, 11.2 and 11.6.
#[test]
fn cells_stand_out_near_by() {
    let scene = Scene::of(&STUDIO.plant, Mode::Natural, false);
    let all = camera(&scene);
    // The middle of the stem, between the soil and the top, wherever its curve takes it there.
    let t = &STUDIO.plant.tissue;
    let middle = all.target.with_y(scene.high.y * 0.4);
    let nearest = (0..t.len()).map(|i| t.pos[i]).min_by(|a, b| {
        let off = |p: &glam::Vec3| (p.y - middle.y).abs();
        off(a).total_cmp(&off(b))
    });
    let stem = Camera {
        target: nearest.unwrap_or(middle),
        distance: 60.0,
        ..all
    };
    // Mean difference of brightness between a point and the next one, over the green points.
    let light = |p: &[u8; 4]| f32::from(p[0]) + f32::from(p[1]) + f32::from(p[2]);
    let grain = |side: u8| {
        let camera = Camera {
            yaw: all.yaw + f32::from(side) * std::f32::consts::FRAC_PI_4,
            ..stem
        };
        let steps: Vec<f32> = picture(&scene, &camera)
            .windows(2)
            .filter(|w| green(&w[0]) && green(&w[1]))
            .map(|w| (light(&w[0]) - light(&w[1])).abs())
            .collect();
        steps.iter().sum::<f32>() / steps.len().max(1) as f32
    };
    let sides: Vec<f32> = (0..8).map(grain).collect();
    let mean = sides.iter().sum::<f32>() / 8.0;
    assert!(
        mean > 10.0,
        "near by, the skin is as smooth as clay, side by side: {sides:?}"
    );
}

#[test]
fn every_colour_draws_every_cell_of_a_plant_cut_open() {
    for mode in Mode::ALL {
        let scene = Scene::of(&STUDIO.plant, mode, true);
        assert_eq!(scene.bodies.len(), STUDIO.plant.tissue.len());
    }
}

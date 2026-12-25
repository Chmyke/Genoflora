//! Films of a plant grown without a window: several cameras watch the same growth.

use geno_plant::measure::{Motion, report};
use geno_plant::{Genome, Plant};
use geno_view::scene::{Mode, Scene};
use geno_view::{Camera, Renderer, STILL, card, framing, png};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

type Failure = Box<dyn std::error::Error>;

/// Pictures per second of a film.
const PACE: &str = "25";

/// Where a camera stands.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Stand {
    /// The whole plant, seen from this many degrees above the horizon.
    Whole(f32),
    /// Follows a tip closely: 0 for the shoot, 1 for the root.
    Tip(usize),
}

/// One film: its camera, what its colours show, the video it feeds and the pictures it keeps.
struct View {
    folder: PathBuf,
    stand: Stand,
    cut: bool,
    mode: Mode,
    camera: Option<Camera>,
    video: Child,
}

impl View {
    /// `name` or `name:colour`, colours being numbered as the keys of the window.
    fn open(word: &str, dir: &Path, size: (u32, u32)) -> Result<Self, Failure> {
        let (name, mode) = word.split_once(':').unwrap_or((word, "1"));
        let (stand, cut) = match name {
            "side" => (Stand::Whole(9.0), false),
            "top" => (Stand::Whole(80.0), false),
            "cut" => (Stand::Whole(9.0), true),
            "tip" => (Stand::Tip(0), false),
            "tipcut" => (Stand::Tip(0), true),
            "root" => (Stand::Tip(1), false),
            "rootcut" => (Stand::Tip(1), true),
            _ => return Err(format!("no view is called {name}").into()),
        };
        let mode = *Mode::ALL
            .get(mode.parse::<usize>()?.wrapping_sub(1))
            .ok_or("colours go from 1 to 7")?;
        let folder = dir.join(word.replace(':', "-"));
        std::fs::create_dir_all(&folder)?;
        let video = Command::new("ffmpeg")
            .args(["-y", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "rgba"])
            .args(["-s", &format!("{}x{}", size.0, size.1), "-r", PACE, "-i", "-"])
            .args(["-c:v", "libx264", "-crf", "18", "-pix_fmt", "yuv420p"])
            .args(["-movflags", "+faststart"])
            .arg(folder.with_extension("mp4"))
            .stdin(Stdio::piped())
            .spawn()
            .map_err(|e| format!("ffmpeg writes the films, and did not start: {e}"))?;
        Ok(Self {
            folder,
            stand,
            cut,
            mode,
            camera: None,
            video,
        })
    }

    /// Where the camera stands now; `share`: how much of the way it goes to its best place.
    fn aim(&mut self, scene: &Scene, aspect: f32, near: f32, share: f32) -> Camera {
        let mut wanted = framing(scene, aspect);
        let mut share = share;
        match self.stand {
            Stand::Whole(pitch) => wanted.pitch = pitch.to_radians(),
            Stand::Tip(k) => {
                if let Some(tip) = scene.tips[k] {
                    wanted.target = tip;
                    wanted.distance = near / 0.5;
                    share = 1.0;
                }
            }
        }
        wanted.cut = self.cut;
        let camera = self.camera.get_or_insert(wanted);
        camera.follow(&wanted, share);
        *camera
    }
}

pub fn film(args: &[String]) -> Result<(), Failure> {
    let dir = Path::new(args.first().ok_or("missing output folder")?);
    let (mut steps, mut frames, mut stills, mut size) = (1000u32, 250u32, 6u32, (720u32, 960u32));
    let (mut words, mut turn, mut near) = ("side", 0.0f32, 30.0f32);
    let (mut g, mut start) = (Genome::default(), Plant::seed as fn(Genome) -> Plant);
    for arg in &args[1..] {
        match arg.split_once('=') {
            Some(("steps", v)) => steps = v.parse()?,
            Some(("frames", v)) => frames = v.parse()?,
            Some(("stills", v)) => stills = v.parse()?,
            Some(("turn", v)) => turn = v.parse()?,
            Some(("near", v)) => near = v.parse()?,
            Some(("views", v)) => words = v,
            Some(("size", v)) => {
                let (w, h) = v.split_once('x').ok_or("size is WIDTHxHEIGHT")?;
                size = (w.parse()?, h.parse()?);
            }
            None if arg == "tip" => start = Plant::tip,
            Some((name, v)) => g.set(name, v)?,
            None => return Err(format!("unknown argument {arg}").into()),
        }
    }
    let mut views: Vec<View> = words
        .split(',')
        .map(|word| View::open(word, dir, size))
        .collect::<Result<_, _>>()?;
    let mut lines = std::fs::File::create(dir.join("measures.txt"))?;
    let (device, queue) = card()?;
    let mut renderer = Renderer::new(device, queue, STILL);
    let mut plant = start(g);
    let mut motion = Motion::default();
    let every = (steps / frames.max(1)).max(1);
    let keep = (frames / stills.max(1)).max(1);
    let aspect = size.0 as f32 / size.1 as f32;
    // Smooth, yet quick enough for a seedling that shoots up: it stays whole in the picture.
    let share = 1.0 - 0.9f32.powi(every as i32);
    for frame in 0..=frames {
        let mut scenes: Vec<(Mode, bool, Scene)> = Vec::new();
        for view in &mut views {
            let known = scenes.iter().position(|s| (s.0, s.1) == (view.mode, view.cut));
            let k = known.unwrap_or_else(|| {
                scenes.push((view.mode, view.cut, Scene::of(&plant, view.mode, view.cut)));
                scenes.len() - 1
            });
            let scene = &scenes[k].2;
            let mut camera = view.aim(scene, aspect, near, share);
            camera.yaw += turn.to_radians() * frame as f32 / frames.max(1) as f32;
            let rgba = renderer.still(scene, &camera, size.0, size.1)?;
            let pipe = view.video.stdin.as_mut().ok_or("ffmpeg takes no picture")?;
            pipe.write_all(&rgba)?;
            if stills > 0 && frame % keep == 0 {
                let to = view.folder.join(format!("{:05}.png", plant.step));
                std::fs::write(to, png::encode(size.0, size.1, &rgba))?;
            }
        }
        writeln!(lines, "{} | {}", report(&plant), motion.told())?;
        if plant.is_too_big() {
            println!("stopped at step {}: too many cells", plant.step);
            break;
        }
        if frame < frames {
            for _ in 0..every {
                plant.step();
                motion.watch(&plant);
            }
        }
    }
    for mut view in views {
        // Closing its input is what tells ffmpeg the film is over.
        drop(view.video.stdin.take());
        if !view.video.wait()?.success() {
            return Err(format!("ffmpeg failed on {}", view.folder.display()).into());
        }
    }
    println!("{}: {}", dir.display(), report(&plant));
    Ok(())
}

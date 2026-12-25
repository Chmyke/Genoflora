//! Watch a plant grow.
//!
//! Usage: geno_view [gene=value ...]
//!            opens the window
//!        geno_view --film <dir> [steps=1500] [frames=150] [size=720x960] [modes=1] [turn=0]
//!                  [near=0] [pitch=9] [cut] [tip] [gene=value ...]
//!            grows a plant without a window and writes one picture per colour (dir/<mode>/0001.png)
//!            every steps/frames steps, with one line of measures each. The camera backs off as the
//!            plant grows (`turn`: degrees it turns over the film; `near`: follows the shoot tip,
//!            seeing that many cells around it; `tip`: a shoot tip alone instead of a seed).
//!
//! Keys: space pauses, right arrow runs one step, up and down change the pace, 1 to 7 choose what
//! the colour shows, C cuts the plant open, F follows the plant again, R sows another seed.
//! Mouse: left drag turns, right drag moves up and down, wheel zooms.

use geno_plant::{Genome, Plant};
use geno_view::pace::Pace;
use geno_view::scene::{Mode, Scene};
use geno_view::{Camera, Renderer, STILL, card, open, png};
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;
use winit::application::ApplicationHandler;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Window, WindowId};

type Failure = Box<dyn std::error::Error>;

fn film(args: &[String]) -> Result<(), Failure> {
    let dir = std::path::Path::new(args.first().ok_or("missing output folder")?);
    let (mut steps, mut frames, mut size) = (1500u32, 150u32, (720u32, 960u32));
    let (mut modes, mut turn, mut cut, mut near, mut pitch) =
        (vec![Mode::Natural], 0.0f32, false, 0.0f32, None);
    let (mut g, mut start) = (Genome::default(), Plant::seed as fn(Genome) -> Plant);
    for arg in &args[1..] {
        match arg.split_once('=') {
            Some(("steps", v)) => steps = v.parse()?,
            Some(("frames", v)) => frames = v.parse()?,
            Some(("turn", v)) => turn = v.parse()?,
            Some(("near", v)) => near = v.parse()?,
            Some(("pitch", v)) => pitch = Some(v.parse::<f32>()?.to_radians()),
            Some(("size", v)) => {
                let (w, h) = v.split_once('x').ok_or("size is WIDTHxHEIGHT")?;
                size = (w.parse()?, h.parse()?);
            }
            Some(("modes", v)) => {
                let one = |n: &str| -> Result<Mode, Failure> {
                    let n = n.parse::<usize>()?.wrapping_sub(1);
                    Ok(*Mode::ALL.get(n).ok_or("modes go from 1 to 7")?)
                };
                modes = v.split(',').map(one).collect::<Result<_, _>>()?;
            }
            None if arg == "cut" => cut = true,
            None if arg == "tip" => start = Plant::tip,
            Some((name, v)) => g.set(name, v)?,
            None => return Err(format!("unknown argument {arg}").into()),
        }
    }
    for &mode in &modes {
        std::fs::create_dir_all(dir.join((mode as u32 + 1).to_string()))?;
    }
    let (device, queue) = card()?;
    let mut renderer = Renderer::new(device, queue, STILL);
    let mut plant = start(g);
    let every = (steps / frames.max(1)).max(1);
    let aspect = size.0 as f32 / size.1 as f32;
    let mut camera: Option<Camera> = None;
    let mut pictures = 0;
    for frame in 0..=frames {
        let scene = Scene::of(&plant, Mode::Natural, cut);
        let mut wanted = framing(&scene, aspect);
        if let (true, Some(tip)) = (near > 0.0, scene.tips[0]) {
            wanted = Camera {
                distance: near / 0.5,
                target: tip,
                ..wanted
            };
        }
        let c = camera.get_or_insert(wanted);
        // Smooth, yet quick enough for a seedling that shoots up: it stays whole in the picture.
        let share = if near > 0.0 {
            1.0
        } else {
            1.0 - 0.9f32.powi(every as i32)
        };
        c.follow(&wanted, share);
        c.pitch = pitch.unwrap_or(c.pitch);
        c.cut = cut;
        c.yaw = wanted.yaw + turn.to_radians() * frame as f32 / frames.max(1) as f32;
        for &mode in &modes {
            let rgba = renderer.still(&Scene::of(&plant, mode, cut), c, size.0, size.1)?;
            let to = dir
                .join((mode as u32 + 1).to_string())
                .join(format!("{frame:04}.png"));
            std::fs::write(to, png::encode(size.0, size.1, &rgba))?;
        }
        pictures += 1;
        println!("{}", geno_plant::measure::report(&plant));
        if plant.is_too_big() {
            println!("stopped at step {}: too many cells", plant.step);
            break;
        }
        if frame < frames {
            (0..every).for_each(|_| plant.step());
        }
    }
    println!(
        "{}: {pictures} pictures, {} cells",
        dir.display(),
        plant.tissue.len()
    );
    Ok(())
}

/// The whole plant and the surface of the soil.
fn framing(scene: &Scene, aspect: f32) -> Camera {
    Camera::framing(
        scene.low.min(scene.low.with_y(-56.0)),
        scene.high.max(scene.high.with_y(24.0)),
        aspect,
    )
}

/// What the window asks of the thread that grows the plant.
struct Orders {
    pace: Pace,
    mode: Mode,
    cut: bool,
    sow: bool,
}

/// Grows the plant away from the window, so that the picture never waits for the cells.
fn grow(mut genome: Genome, orders: Arc<Mutex<Orders>>, scenes: mpsc::SyncSender<(Scene, u32, usize)>) {
    let mut plant = Plant::seed(genome);
    loop {
        let (steps, mode, cut, sow) = {
            let Ok(mut o) = orders.lock() else { return };
            (
                o.pace.steps_for_picture(),
                o.mode,
                o.cut,
                std::mem::take(&mut o.sow),
            )
        };
        if sow {
            genome.seed += 1.0;
            plant = Plant::seed(genome);
        }
        let steps = if plant.is_too_big() { 0 } else { steps };
        (0..steps).for_each(|_| plant.step());
        if scenes
            .send((Scene::of(&plant, mode, cut), plant.step, plant.tissue.len()))
            .is_err()
        {
            return;
        }
        if steps == 0 {
            std::thread::sleep(Duration::from_millis(16));
        }
    }
}

struct Live {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    renderer: Renderer,
}

struct App {
    orders: Arc<Mutex<Orders>>,
    scenes: mpsc::Receiver<(Scene, u32, usize)>,
    scene: Scene,
    camera: Camera,
    live: Option<Live>,
    follow: bool,
    cursor: (f64, f64),
    turning: bool,
    lifting: bool,
    failure: Option<String>,
}

impl App {
    fn open(&self, event_loop: &ActiveEventLoop) -> Result<Live, Failure> {
        let attributes = Window::default_attributes()
            .with_title("Genoflora")
            .with_inner_size(winit::dpi::LogicalSize::new(900.0, 1000.0));
        let window = Arc::new(event_loop.create_window(attributes)?);
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
        let surface = instance.create_surface(window.clone())?;
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: Some(&surface),
            ..Default::default()
        }))?;
        let (device, queue) = open(&adapter)?;
        let size = window.inner_size();
        let formats = surface.get_capabilities(&adapter).formats;
        // The shader writes display colours: take a format that does not convert them again.
        let format = formats
            .iter()
            .copied()
            .find(|f| !f.is_srgb())
            .or(formats.first().copied())
            .ok_or("the window offers no colour format")?;
        let mut config = surface
            .get_default_config(&adapter, size.width.max(1), size.height.max(1))
            .ok_or("the graphics card cannot draw in this window")?;
        config.format = format;
        surface.configure(&device, &config);
        Ok(Live {
            window,
            surface,
            config,
            renderer: Renderer::new(device, queue, format),
        })
    }

    fn draw(&mut self) {
        let Some(live) = self.live.as_mut() else { return };
        if let Some((scene, step, cells)) = self.scenes.try_iter().last() {
            self.scene = scene;
            if let Ok(o) = self.orders.lock() {
                let cut = if o.cut { " | coupe" } else { "" };
                live.window.set_title(&format!(
                    "Genoflora | {} | {cells} cellules | pas {step} | {}{cut}",
                    o.mode.label(),
                    o.pace.label(),
                ));
                self.camera.cut = o.cut;
            }
        }
        if self.scene.bodies.is_empty() {
            return;
        }
        let size = (live.config.width, live.config.height);
        if self.follow {
            self.camera
                .follow(&framing(&self.scene, size.0 as f32 / size.1 as f32), 0.04);
        }
        use wgpu::CurrentSurfaceTexture as T;
        match live.surface.get_current_texture() {
            T::Success(frame) | T::Suboptimal(frame) => {
                let view = frame.texture.create_view(&Default::default());
                live.renderer.draw(&self.scene, &self.camera, &view, size);
                live.renderer.queue().present(frame);
            }
            T::Outdated | T::Lost => live.surface.configure(live.renderer.device(), &live.config),
            _ => {}
        }
    }

    fn key(&mut self, code: KeyCode) {
        const DIGITS: [KeyCode; 7] = [
            KeyCode::Digit1,
            KeyCode::Digit2,
            KeyCode::Digit3,
            KeyCode::Digit4,
            KeyCode::Digit5,
            KeyCode::Digit6,
            KeyCode::Digit7,
        ];
        let Ok(mut o) = self.orders.lock() else { return };
        match code {
            KeyCode::Space => o.pace.toggle_pause(),
            KeyCode::ArrowRight => o.pace.step_once(),
            KeyCode::ArrowUp => o.pace.faster(),
            KeyCode::ArrowDown => o.pace.slower(),
            KeyCode::KeyC => o.cut = !o.cut,
            KeyCode::KeyR => o.sow = true,
            KeyCode::KeyF => self.follow = true,
            _ => {
                if let Some(k) = DIGITS.iter().position(|d| *d == code) {
                    o.mode = Mode::ALL[k];
                }
            }
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.live.is_some() {
            return;
        }
        match self.open(event_loop) {
            Ok(live) => {
                live.window.request_redraw();
                self.live = Some(live);
            }
            Err(e) => {
                self.failure = Some(e.to_string());
                event_loop.exit();
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                if let Some(live) = self.live.as_mut() {
                    live.config.width = size.width.max(1);
                    live.config.height = size.height.max(1);
                    live.surface.configure(live.renderer.device(), &live.config);
                }
            }
            WindowEvent::RedrawRequested => {
                self.draw();
                if let Some(live) = self.live.as_ref() {
                    live.window.request_redraw();
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if let (ElementState::Pressed, PhysicalKey::Code(code)) = (event.state, event.physical_key) {
                    self.key(code);
                }
            }
            WindowEvent::MouseInput { state, button, .. } => {
                let down = state == ElementState::Pressed;
                match button {
                    MouseButton::Left => self.turning = down,
                    MouseButton::Right => self.lifting = down,
                    _ => {}
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                let (dx, dy) = (
                    (position.x - self.cursor.0) as f32,
                    (position.y - self.cursor.1) as f32,
                );
                self.cursor = (position.x, position.y);
                let c = &mut self.camera;
                if self.turning {
                    c.yaw -= dx * 0.008;
                    c.pitch = (c.pitch + dy * 0.008).clamp(-0.2, 1.5);
                }
                if self.lifting {
                    c.target.y += dy * c.distance * 0.0006;
                    self.follow = false;
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let notches = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(p) => p.y as f32 / 40.0,
                };
                self.camera.distance = (self.camera.distance * 0.88f32.powf(notches)).clamp(8.0, 6000.0);
                self.follow = false;
            }
            _ => {}
        }
    }
}

fn main() -> Result<(), Failure> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|a| a == "--film") {
        return film(&args[1..]);
    }
    let mut genome = Genome::default();
    for arg in &args {
        let (name, value) = arg.split_once('=').ok_or("expected gene=value")?;
        genome.set(name, value)?;
    }
    let orders = Arc::new(Mutex::new(Orders {
        pace: Pace::default(),
        mode: Mode::Natural,
        cut: false,
        sow: false,
    }));
    let (sender, scenes) = mpsc::sync_channel(1);
    let theirs = orders.clone();
    std::thread::spawn(move || grow(genome, theirs, sender));
    let scene = Scene::default();
    let low = glam::Vec3::new(-20.0, -40.0, -20.0);
    let mut app = App {
        camera: Camera::framing(low, glam::Vec3::splat(16.0), 0.9),
        orders,
        scenes,
        scene,
        live: None,
        follow: true,
        cursor: (0.0, 0.0),
        turning: false,
        lifting: false,
        failure: None,
    };
    EventLoop::new()?.run_app(&mut app)?;
    app.failure.map_or(Ok(()), |why| Err(why.into()))
}

//! The window: one seed grows live on the graphics card and is drawn where it lives.
//!
//! Usage: geno_view                      opens the window
//!        geno_view --capture out.png [steps=21000] [mode=1..10] [cut] [parameter=value]
//!                                       grows a seed without a window and writes one picture
//!        geno_view --sheet out.png [steps=24000] [shots=3] [parameter=value]
//!                                       same, and writes one picture of the plant cut open per
//!                                       age (rows) and per colour (columns), to judge it at a glance
//!
//!        geno_view --film dir [steps=24000] [frames=48] [modes=1,2,9] [cut] [up=130] [down=70]
//!                                       [sugar_top=0.1] [seed_relay=0] [parameter=value]
//!                                       same, and writes one picture per colour every
//!                                       steps/frames steps (dir/<mode>/0001.png...), all framed
//!                                       alike from first to last so
//!                                       that the films of two plants compare; tools/Film.py
//!                                       turns them into a GIF
//!
//! Keys: space pauses, right arrow runs one step (and pauses), 1 to 9 and 0 choose what the colour
//! shows, C cuts the plant open, up and down change the pace (down to one step every 64 pictures),
//! F follows the plant again. Mouse: left drag turns, right drag moves up and
//! down, wheel zooms.

use geno_gpu::{Adapter, GpuSim};
use geno_sim::{Cells, Engine, EngineError, Params};
use geno_view::pace::Pace;
use geno_view::{Camera, DEPTH, Look, Mode, Renderer, STILL, png, still, target};
use std::sync::Arc;
use std::time::{Duration, Instant};
use winit::application::ApplicationHandler;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Window, WindowId};

/// Most cells the plant can hold.
const CAPACITY: usize = 1 << 17;

type Failure = Box<dyn std::error::Error>;

/// A camera that frames the whole plant, from the cells read back.
fn framing(cells: &Cells, p: &Params) -> Camera {
    let height = |q: &[f32; 4]| -(q[0] * p.gravity[0] + q[1] * p.gravity[1] + q[2] * p.gravity[2]);
    let (mut up, mut down) = (2.0f32, 2.0f32);
    for q in cells.alive() {
        up = up.max(height(q));
        down = down.max(-height(q));
    }
    Camera::framing(up + 2.0, down + 2.0)
}

fn film(args: &[String]) -> Result<(), Failure> {
    let dir = std::path::Path::new(args.first().ok_or("missing output folder")?);
    let (mut steps, mut frames, mut cut) = (24_000u32, 48u32, false);
    let mut modes = vec![Mode::Light];
    let (mut up, mut down) = (130.0f32, 70.0f32);
    let mut sugar_top = Look::new(Camera::framing(1.0, 1.0)).sugar_top;
    let mut seed_relay = 0.0f32;
    let mut p = Params::default();
    for arg in &args[1..] {
        match arg.split_once('=') {
            Some(("steps", v)) => steps = v.parse()?,
            Some(("frames", v)) => frames = v.parse()?,
            Some(("up", v)) => up = v.parse()?,
            Some(("down", v)) => down = v.parse()?,
            Some(("sugar_top", v)) => sugar_top = v.parse()?,
            Some(("seed_relay", v)) => seed_relay = v.parse()?,
            Some(("modes", v)) => {
                modes = v
                    .split(',')
                    .map(|n| -> Result<Mode, Failure> {
                        let n: usize = n.parse()?;
                        Ok(*Mode::ALL.get(n.wrapping_sub(1)).ok_or("modes go from 1 to 10")?)
                    })
                    .collect::<Result<_, _>>()?;
            }
            None if arg == "cut" => cut = true,
            Some((name, v)) => p.set(name, v)?,
            None => return Err(format!("unknown argument {arg}").into()),
        }
    }
    for &mode in &modes {
        std::fs::create_dir_all(dir.join((mode as u32 + 1).to_string()))?;
    }
    let frames = frames.max(1);
    let mut seed = Cells::start(&p, CAPACITY, 1.0)?;
    seed.seed_relay(seed_relay);
    let mut sim = GpuSim::new(&p, &seed, Adapter::Hardware)?;
    let renderer = Renderer::new(sim.device(), STILL);
    let mut look = Look {
        cut,
        sugar_top,
        ..Look::new(Camera::framing(up, down))
    };
    let (width, height) = (480, 720);
    for frame in 1..=frames {
        geno_sim::checks::run(&mut sim, steps / frames, Some(p.divide_every));
        if modes.iter().any(|m| m.hormone().is_some()) {
            let cells = sim.snapshot()?;
            look.tops = [0, 1, 2, 3].map(|hormone| high(&cells, hormone));
        }
        for &mode in &modes {
            look.mode = mode;
            let rgba = still(&mut sim, &renderer, &p, &look, width, height)?;
            let to = dir
                .join((mode as u32 + 1).to_string())
                .join(format!("{frame:04}.png"));
            std::fs::write(to, png::encode(width, height, &rgba))?;
        }
    }
    let names: Vec<&str> = modes.iter().map(|m| m.label()).collect();
    println!("{}: {frames} pictures of {}", dir.display(), names.join(", "));
    Ok(())
}

fn capture(args: &[String]) -> Result<(), Failure> {
    let out = args.first().ok_or("missing output file")?;
    let (mut steps, mut mode, mut cut) = (21_000u32, Mode::Light, false);
    let mut p = Params::default();
    for arg in &args[1..] {
        match arg.split_once('=') {
            Some(("steps", v)) => steps = v.parse()?,
            Some(("mode", v)) => {
                let n: usize = v.parse()?;
                mode = *Mode::ALL.get(n.wrapping_sub(1)).ok_or("mode goes from 1 to 10")?;
            }
            None if arg == "cut" => cut = true,
            Some((name, v)) => p.set(name, v)?,
            None => return Err(format!("unknown argument {arg}").into()),
        }
    }
    let mut sim = GpuSim::new(&p, &Cells::start(&p, CAPACITY, 1.0)?, Adapter::Hardware)?;
    geno_sim::checks::run(&mut sim, steps, Some(p.divide_every));
    let cells = sim.snapshot()?;
    let renderer = Renderer::new(sim.device(), STILL);
    let look = Look {
        mode,
        cut,
        ..Look::new(framing(&cells, &p))
    };
    let (width, height) = (800, 1000);
    let rgba = still(&mut sim, &renderer, &p, &look, width, height)?;
    std::fs::write(out, png::encode(width, height, &rgba))?;
    println!("{out}: {} cells, {}", cells.count, mode.label());
    Ok(())
}

/// The colours of a sheet, left to right.
const SHEET: [Mode; 6] = [
    Mode::Light,
    Mode::Youth,
    Mode::Auxin,
    Mode::Cytokinin,
    Mode::Relay,
    Mode::Restraint,
];
/// Size of one picture of a sheet.
const TILE: (u32, u32) = (420, 560);

/// Concentration that 98 cells in 100 stay under, for one hormone: the top of its colour scale,
/// so that one extreme cell does not flatten it.
fn high(cells: &Cells, hormone: usize) -> f32 {
    let mut all: Vec<f32> = (0..cells.count)
        .map(|i| cells.h[i][hormone] / cells.pr[i][3].powi(3))
        .collect();
    all.sort_by(f32::total_cmp);
    all.get(all.len() * 98 / 100).copied().unwrap_or(1.0).max(1e-6)
}

fn sheet(args: &[String]) -> Result<(), Failure> {
    let out = args.first().ok_or("missing output file")?;
    let (mut steps, mut shots) = (24_000u32, 3u32);
    let mut p = Params::default();
    for arg in &args[1..] {
        match arg.split_once('=') {
            Some(("steps", v)) => steps = v.parse()?,
            Some(("shots", v)) => shots = v.parse()?,
            Some((name, v)) => p.set(name, v)?,
            None => return Err(format!("unknown argument {arg}").into()),
        }
    }
    let shots = shots.max(1);
    let mut sim = GpuSim::new(&p, &Cells::start(&p, CAPACITY, 1.0)?, Adapter::Hardware)?;
    let renderer = Renderer::new(sim.device(), STILL);
    let (tile_w, tile_h) = TILE;
    let (width, height) = (tile_w * SHEET.len() as u32, tile_h * shots);
    let mut rgba = vec![0u8; (width * height * 4) as usize];
    let names: Vec<&str> = SHEET.iter().map(|m| m.label()).collect();
    println!("columns: {}", names.join(" | "));
    for row in 0..shots {
        geno_sim::checks::run(&mut sim, steps / shots, Some(p.divide_every));
        let cells = sim.snapshot()?;
        let mut look = Look {
            cut: true,
            ..Look::new(framing(&cells, &p))
        };
        look.tops = [0, 1, 2, 3].map(|hormone| high(&cells, hormone));
        println!(
            "row {}: step {}, {} cells, top of the scales: auxin {:.2}, cytokinin {:.2}, restraint {:.3}, relay {:.2}",
            row + 1,
            (row + 1) * (steps / shots),
            cells.count,
            look.tops[0],
            look.tops[1],
            look.tops[2],
            look.tops[3],
        );
        for (col, &mode) in SHEET.iter().enumerate() {
            look.mode = mode;
            let tile = still(&mut sim, &renderer, &p, &look, tile_w, tile_h)?;
            for y in 0..tile_h {
                let from = (y * tile_w * 4) as usize;
                let to = (((row * tile_h + y) * width + col as u32 * tile_w) * 4) as usize;
                let len = (tile_w * 4) as usize;
                rgba[to..to + len].copy_from_slice(&tile[from..from + len]);
            }
        }
    }
    std::fs::write(out, png::encode(width, height, &rgba))?;
    println!("{out}");
    Ok(())
}

/// Everything that lives as long as the window.
struct Live {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    depth: wgpu::TextureView,
    sim: GpuSim,
    renderer: Renderer,
}

struct App {
    p: Params,
    look: Look,
    live: Option<Live>,
    pace: Pace,
    /// The camera keeps the whole plant in view until the user moves it.
    follow: bool,
    steps: u64,
    cells: usize,
    last_look: Instant,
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
        let sim = GpuSim::on_adapter(&self.p, &Cells::start(&self.p, CAPACITY, 1.0)?, &adapter)?;
        let size = window.inner_size();
        let caps = surface.get_capabilities(&adapter);
        // The shader writes display colours: take a format that does not convert them again.
        let format = caps
            .formats
            .iter()
            .copied()
            .find(|f| !f.is_srgb())
            .or(caps.formats.first().copied())
            .ok_or("the window offers no colour format")?;
        let mut config = surface
            .get_default_config(&adapter, size.width.max(1), size.height.max(1))
            .ok_or("the graphics card cannot draw in this window")?;
        config.format = format;
        surface.configure(sim.device(), &config);
        let renderer = Renderer::new(sim.device(), format);
        let depth = depth_view(sim.device(), &config);
        Ok(Live {
            window,
            surface,
            config,
            depth,
            sim,
            renderer,
        })
    }

    fn title(&self) -> String {
        format!(
            "Genoflora | {} | {} cellules | pas {} | {}{}",
            self.look.mode.label(),
            self.cells,
            self.steps,
            self.pace.label(),
            if self.look.cut { " | coupe" } else { "" },
        )
    }

    /// Once a second: reads the cells back to count them and, when following, to frame them.
    fn look_again(&mut self) -> Result<(), EngineError> {
        let Some(live) = self.live.as_mut() else {
            return Ok(());
        };
        let cells = live.sim.snapshot()?;
        self.cells = cells.count;
        if self.follow {
            let wanted = framing(&cells, &self.p);
            let c = &mut self.look.camera;
            c.distance += 0.2 * (wanted.distance - c.distance);
            for k in 0..3 {
                c.target[k] += 0.2 * (wanted.target[k] - c.target[k]);
            }
        }
        let title = self.title();
        if let Some(live) = self.live.as_ref() {
            live.window.set_title(&title);
        }
        Ok(())
    }

    fn draw(&mut self) -> Result<(), Failure> {
        if self.last_look.elapsed() >= Duration::from_secs(1) {
            self.last_look = Instant::now();
            self.look_again()?;
        }
        let Some(live) = self.live.as_mut() else {
            return Ok(());
        };
        let steps = self.pace.steps_for_picture();
        for _ in 0..steps {
            live.sim.step();
            live.sim.divide();
        }
        self.steps += u64::from(steps);
        use wgpu::CurrentSurfaceTexture as T;
        let frame = match live.surface.get_current_texture() {
            T::Success(frame) | T::Suboptimal(frame) => frame,
            T::Outdated | T::Lost => {
                live.surface.configure(live.sim.device(), &live.config);
                return Ok(());
            }
            _ => return Ok(()),
        };
        let aspect = live.config.width as f32 / live.config.height as f32;
        let view = frame.texture.create_view(&Default::default());
        live.renderer
            .draw(&mut live.sim, &self.p, &self.look, &view, &live.depth, aspect);
        live.sim.queue().present(frame);
        Ok(())
    }

    fn key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Space => self.pace.toggle_pause(),
            KeyCode::ArrowRight => self.pace.step_once(),
            KeyCode::KeyC => self.look.cut = !self.look.cut,
            KeyCode::KeyF => self.follow = true,
            KeyCode::ArrowUp => self.pace.faster(),
            KeyCode::ArrowDown => self.pace.slower(),
            KeyCode::Digit1 | KeyCode::Numpad1 => self.look.mode = Mode::ALL[0],
            KeyCode::Digit2 | KeyCode::Numpad2 => self.look.mode = Mode::ALL[1],
            KeyCode::Digit3 | KeyCode::Numpad3 => self.look.mode = Mode::ALL[2],
            KeyCode::Digit4 | KeyCode::Numpad4 => self.look.mode = Mode::ALL[3],
            KeyCode::Digit5 | KeyCode::Numpad5 => self.look.mode = Mode::ALL[4],
            KeyCode::Digit6 | KeyCode::Numpad6 => self.look.mode = Mode::ALL[5],
            KeyCode::Digit7 | KeyCode::Numpad7 => self.look.mode = Mode::ALL[6],
            KeyCode::Digit8 | KeyCode::Numpad8 => self.look.mode = Mode::ALL[7],
            KeyCode::Digit9 | KeyCode::Numpad9 => self.look.mode = Mode::ALL[8],
            KeyCode::Digit0 | KeyCode::Numpad0 => self.look.mode = Mode::ALL[9],
            _ => return,
        }
        let title = self.title();
        if let Some(live) = self.live.as_ref() {
            live.window.set_title(&title);
        }
    }
}

fn depth_view(device: &wgpu::Device, config: &wgpu::SurfaceConfiguration) -> wgpu::TextureView {
    target(
        device,
        config.width,
        config.height,
        DEPTH,
        wgpu::TextureUsages::RENDER_ATTACHMENT,
    )
    .create_view(&Default::default())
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
                    live.surface.configure(live.sim.device(), &live.config);
                    live.depth = depth_view(live.sim.device(), &live.config);
                }
            }
            WindowEvent::RedrawRequested => {
                if let Err(e) = self.draw() {
                    self.failure = Some(e.to_string());
                    event_loop.exit();
                }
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
                let (dx, dy) = (position.x - self.cursor.0, position.y - self.cursor.1);
                self.cursor = (position.x, position.y);
                let c = &mut self.look.camera;
                if self.turning {
                    c.yaw -= dx as f32 * 0.008;
                    c.pitch = (c.pitch + dy as f32 * 0.008).clamp(-1.5, 1.5);
                }
                if self.lifting {
                    let lift = dy as f32 * c.distance * 0.0012;
                    for k in 0..3 {
                        c.target[k] -= lift * self.p.gravity[k];
                    }
                    self.follow = false;
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let notches = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(p) => p.y as f32 / 40.0,
                };
                let c = &mut self.look.camera;
                c.distance = (c.distance * 0.88f32.powf(notches)).clamp(3.0, 3000.0);
                self.follow = false;
            }
            _ => {}
        }
    }
}

fn main() -> Result<(), Failure> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|a| a == "--sheet") {
        return sheet(&args[1..]);
    }
    if args.first().is_some_and(|a| a == "--film") {
        return film(&args[1..]);
    }
    if args.first().is_some_and(|a| a == "--capture") {
        return capture(&args[1..]);
    }
    let p = Params::default();
    let mut app = App {
        p,
        look: Look::new(Camera::framing(6.0, 6.0)),
        live: None,
        pace: Pace::default(),
        follow: true,
        steps: 0,
        cells: 1,
        last_look: Instant::now(),
        cursor: (0.0, 0.0),
        turning: false,
        lifting: false,
        failure: None,
    };
    EventLoop::new()?.run_app(&mut app)?;
    match app.failure {
        Some(why) => Err(why.into()),
        None => Ok(()),
    }
}

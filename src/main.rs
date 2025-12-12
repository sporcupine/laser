use ggez::conf::WindowMode;
use ggez::event;
use ggez::glam::*;
use ggez::graphics::{self, Color};
use ggez::{Context, GameResult};
use rand::Rng;
use rand::rngs::ThreadRng;

// Clock ticks between laser position select
const AVERAGE_WAIT: usize = 100;
const AVERAGE_HOLD: usize = 20;
const DEBUG: bool = true;
const REDUCE_T: usize = 4;

#[derive(Debug)]
enum Curve {
    Linear,
    Smoothstep,
}

#[derive(Debug)]
struct MainState {
    rand: ThreadRng,
    
    // Tick counter
    c: usize,

    // Current position
    pos_x: i32,
    pos_y: i32,

    // Target position
    goto_x: i32,
    goto_y: i32,

    // Position when target set
    start_x: i32,
    start_y: i32,

    // Motion curve
    curve: Curve,
    n: f32,

    // Ticks until next laser position select
    next_jump: usize,

    // Ticks to hold pos before moving
    hold_t: usize,

    // How long we have been interpolating this segment
    interp_t: usize,

    // Window dimensions
    width: usize,
    height: usize
}

impl MainState {
    fn new() -> GameResult<MainState> {
        let rand = rand::rng();
        let s = MainState {
            pos_x: 0,
            pos_y: 0,
            rand,
            width: 800,
            height: 500,
            next_jump: AVERAGE_WAIT,
            hold_t: AVERAGE_HOLD,
            interp_t: 0,
            goto_x: 0,
            goto_y: 0,
            start_x: 0,
            start_y: 0,
            curve: Curve::Smoothstep,
            n: 1.0,
            c: 0,
        };
        Ok(s)
    }
}

impl event::EventHandler<ggez::GameError> for MainState {
    fn update(&mut self, _ctx: &mut Context) -> GameResult {
        self.c += 1;
        self.interp_t += 1;

        // Choose next location
        if self.c % self.next_jump == 0 {
            self.start_x = self.pos_x;
            self.start_y = self.pos_y;

            self.goto_x = self.rand.random_range(0..self.width) as i32;
            self.goto_y = self.rand.random_range(0..self.height) as i32;

            self.next_jump = self.rand.random_range((AVERAGE_WAIT - AVERAGE_WAIT/2)..(AVERAGE_WAIT + AVERAGE_WAIT/2));
            self.hold_t = self.rand.random_range((AVERAGE_HOLD - AVERAGE_HOLD/2)..(AVERAGE_HOLD + AVERAGE_HOLD/2));
            
            self.n = self.rand.random_range(2.5..4.5);
            self.interp_t = 0;
            
            if DEBUG {
                println!("{:#?}", self);
            }
        }

        let dx = (self.goto_x - self.start_x) as f32;
        let dy = (self.goto_y - self.start_y) as f32;
        let t = (self.interp_t as f32 * REDUCE_T as f32 / self.next_jump as f32)
            .clamp(0.0, 1.0);

        // Apply motion curve
        let k = match self.curve {
            Curve::Linear => {
                t
            },
            Curve::Smoothstep => {
                t.powf(self.n) / (t.powf(self.n) + (1.0 - t).powf(self.n))
            },
        };

        // Apply interpolation
        self.pos_x = (self.start_x as f32 + dx * k) as i32;
        self.pos_y = (self.start_y as f32 + dy * k) as i32;

        Ok(())
    }

    fn draw(&mut self, ctx: &mut Context) -> GameResult {
        let mut canvas =
            graphics::Canvas::from_frame(ctx, graphics::Color::from([0.0, 0.0, 0.0, 1.0]));

        let circle = graphics::Mesh::new_circle(
            ctx,
            graphics::DrawMode::fill(),
            Vec2::new(0.0, 0.0),
            5.0,
            2.0,
            Color::RED,
        )?;
        canvas.draw(&circle, Vec2::new(self.pos_x as f32, self.pos_y as f32));

        canvas.finish(ctx)?;
        Ok(())
    }

    fn resize_event(&mut self, _ctx: &mut Context, width: f32, height: f32) -> GameResult {
        self.width = width as usize;
        self.height = height as usize;
        println!("Resized");
        Ok(())
    }
}

pub fn main() -> GameResult {
    let window = WindowMode {
        maximized: true,
        fullscreen_type: ggez::conf::FullscreenType::True,
        ..Default::default()
    };

    let cb = ggez::ContextBuilder::new("laser", "sporcupine13")
        .window_mode(window);
    let mut state = MainState::new()?;
    state.width = window.width as usize;
    state.height = window.height as usize;
    state.pos_x = state.rand.random_range(0..state.width) as i32;
    state.pos_y = state.rand.random_range(0..state.height) as i32;
    state.start_x = state.pos_x;
    state.start_y = state.pos_y;
    let (ctx, event_loop) = cb.build()?;
    event::run(ctx, event_loop, state)
}

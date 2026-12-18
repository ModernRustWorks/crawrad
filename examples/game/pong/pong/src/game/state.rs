// Put your game state here (scores, velocities, timers, etc.).

#[derive(Default)]
pub struct State {
    pub ball_vx: f64,
    pub ball_vy: f64,
    pub left_score: u32,
    pub right_score: u32,
}

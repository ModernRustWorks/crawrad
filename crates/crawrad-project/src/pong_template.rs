//! Generator and wizard options for the built-in Pong game template.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use crawrad_codegen::{Arquivo, Dono};
use crawrad_game::{CollideHandler, Entity, Flow, Key, Rect, Scene, Transition, Trigger, Visual};
use crawrad_note::note;

use crate::project_template::families_of_template;
use crate::template_options::{Answers, OptionChoice, TemplateOption};

const PLAYER_CHOICES: &[OptionChoice] = &[
    OptionChoice {
        value: "two",
        label: "Two players, one keyboard (W/S and ↑/↓)",
    },
    OptionChoice {
        value: "computer",
        label: "You against the computer (W/S or ↑/↓)",
    },
];

const WIN_SCORE_CHOICES: &[OptionChoice] = &[
    OptionChoice {
        value: "3",
        label: "3 points",
    },
    OptionChoice {
        value: "5",
        label: "5 points",
    },
    OptionChoice {
        value: "7",
        label: "7 points",
    },
    OptionChoice {
        value: "11",
        label: "11 points",
    },
];

const BALL_SPEED_CHOICES: &[OptionChoice] = &[
    OptionChoice {
        value: "slow",
        label: "Slow",
    },
    OptionChoice {
        value: "normal",
        label: "Normal",
    },
    OptionChoice {
        value: "fast",
        label: "Fast",
    },
];

/// Wizard options for the built-in `game_pong` template.
pub(crate) const PONG_OPTIONS: &[TemplateOption] = &[
    TemplateOption {
        id: "players",
        label: "Players",
        teaches: "Every frame, OnUpdate asks which keys are held down (ctx.down) and moves the paddles. Against the computer, the right paddle follows the ball itself — a little slower than the ball, so it can be beaten.",
        choices: PLAYER_CHOICES,
        default: "two",
    },
    TemplateOption {
        id: "win_score",
        label: "Points to win",
        teaches: "The score lives in State, the struct you own. The transition \"If someone_won\" leaves Playing for Game Over on the frame that function answers true.",
        choices: WIN_SCORE_CHOICES,
        default: "5",
    },
    TemplateOption {
        id: "ball_speed",
        label: "Ball speed",
        teaches: "Speeds are constants at the top of playing.rs, ready to change by hand. OnCollide ball × paddle bounces the ball and makes it 5% faster on every hit.",
        choices: BALL_SPEED_CHOICES,
        default: "normal",
    },
];

fn is_computer(answers: &Answers) -> bool {
    answers.get("players").map(String::as_str) == Some("computer")
}

fn win_score_value(answers: &Answers) -> u32 {
    answers
        .get("win_score")
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(5)
}

fn ball_speeds(answers: &Answers) -> (f64, f64) {
    match answers.get("ball_speed").map(String::as_str) {
        Some("slow") => (240.0, 170.0),
        Some("fast") => (420.0, 290.0),
        _ => (320.0, 220.0),
    }
}

/// Builds the `.crawflow` scene graph for Pong from resolved `answers`.
#[note("pong-template-pong-flow")]
pub fn pong_flow(answers: &Answers) -> Flow {
    let prompt_text = if is_computer(answers) {
        "Space to play · W/S or ↑/↓"
    } else {
        "Space to play · W/S and ↑/↓"
    };
    let win_score = win_score_value(answers);

    Flow {
        version: 1,
        start: "Title".into(),
        scenes: vec![
            Scene {
                name: "Title".into(),
                entities: vec![
                    Entity {
                        name: "title".into(),
                        rect: Rect {
                            x: 300.0,
                            y: 180.0,
                            w: 200.0,
                            h: 70.0,
                        },
                        visual: Visual::Text {
                            text: "PONG".into(),
                            size: 64.0,
                            color: "#ffffff".into(),
                        },
                        collides: false,
                    },
                    Entity {
                        name: "prompt".into(),
                        rect: Rect {
                            x: 310.0,
                            y: 310.0,
                            w: 200.0,
                            h: 30.0,
                        },
                        visual: Visual::Text {
                            text: prompt_text.into(),
                            size: 24.0,
                            color: "#a0b4d0".into(),
                        },
                        collides: false,
                    },
                    Entity {
                        name: "goal".into(),
                        rect: Rect {
                            x: 310.0,
                            y: 350.0,
                            w: 200.0,
                            h: 28.0,
                        },
                        visual: Visual::Text {
                            text: format!("First to {win_score}"),
                            size: 20.0,
                            color: "#a0b4d0".into(),
                        },
                        collides: false,
                    },
                ],
                ..Default::default()
            },
            Scene {
                name: "Playing".into(),
                entities: vec![
                    Entity {
                        name: "ball".into(),
                        rect: Rect {
                            x: 392.0,
                            y: 292.0,
                            w: 16.0,
                            h: 16.0,
                        },
                        visual: Visual::Box {
                            color: "#ffffff".into(),
                        },
                        collides: true,
                    },
                    Entity {
                        name: "left".into(),
                        rect: Rect {
                            x: 32.0,
                            y: 250.0,
                            w: 16.0,
                            h: 100.0,
                        },
                        visual: Visual::Box {
                            color: "#4fd1c5".into(),
                        },
                        collides: true,
                    },
                    Entity {
                        name: "right".into(),
                        rect: Rect {
                            x: 752.0,
                            y: 250.0,
                            w: 16.0,
                            h: 100.0,
                        },
                        visual: Visual::Box {
                            color: "#f6ad55".into(),
                        },
                        collides: true,
                    },
                    Entity {
                        name: "score".into(),
                        rect: Rect {
                            x: 355.0,
                            y: 24.0,
                            w: 120.0,
                            h: 40.0,
                        },
                        visual: Visual::Text {
                            text: "0 - 0".into(),
                            size: 32.0,
                            color: "#ffffff".into(),
                        },
                        collides: false,
                    },
                ],
                on_enter: Some("playing_enter".into()),
                on_update: Some("playing_update".into()),
                on_exit: None,
                on_key: Vec::new(),
                on_collide: vec![
                    CollideHandler {
                        a: "ball".into(),
                        b: "left".into(),
                        handler: "ball_hits_paddle".into(),
                    },
                    CollideHandler {
                        a: "ball".into(),
                        b: "right".into(),
                        handler: "ball_hits_paddle".into(),
                    },
                ],
                ..Default::default()
            },
            Scene {
                name: "GameOver".into(),
                entities: vec![Entity {
                    name: "banner".into(),
                    // Text is drawn from the box's left edge: room for "The computer wins 11-9".
                    rect: Rect {
                        x: 150.0,
                        y: 260.0,
                        w: 500.0,
                        h: 60.0,
                    },
                    visual: Visual::Text {
                        text: "Game over".into(),
                        size: 40.0,
                        color: "#fc8181".into(),
                    },
                    collides: false,
                }],
                on_enter: Some("game_over_enter".into()),
                ..Default::default()
            },
        ],
        transitions: vec![
            Transition {
                from: "Title".into(),
                to: "Playing".into(),
                trigger: Trigger::Key(Key::Space),
            },
            Transition {
                from: "Playing".into(),
                to: "GameOver".into(),
                trigger: Trigger::Condition("someone_won".into()),
            },
            Transition {
                from: "GameOver".into(),
                to: "Title".into(),
                trigger: Trigger::Key(Key::Enter),
            },
            Transition {
                from: "GameOver".into(),
                to: "Title".into(),
                trigger: Trigger::Timer(3.0),
            },
        ],
    }
}

/// Generates `src/game/playing.rs` for Pong from resolved `answers`.
#[note("pong-template-pong-playing-rs")]
pub fn pong_playing_rs(answers: &Answers) -> String {
    let win_score = win_score_value(answers);
    let (speed_x, speed_y) = ball_speeds(answers);
    let computer = is_computer(answers);

    let mut out = String::new();
    out.push_str("use super::flow::*;\n");
    out.push_str("use super::state::State;\n");
    out.push_str("use crawrad_runtime_makepad::game::*;\n\n");
    out.push_str("const PADDLE_SPEED: f64 = 380.0;\n");
    if computer {
        out.push_str("const COMPUTER_SPEED: f64 = PADDLE_SPEED * 0.75;\n");
    }
    let _ = writeln!(out, "const BALL_SPEED_X: f64 = {speed_x:.1};");
    let _ = writeln!(out, "const BALL_SPEED_Y: f64 = {speed_y:.1};");
    let _ = writeln!(out, "const WIN_SCORE: u32 = {win_score};\n");

    out.push_str(
        "fn reset_ball(world: &mut World, state: &mut State, dir_x: f64) {\n\
    world.playing.ball.x = 392.0;\n\
    world.playing.ball.y = 292.0;\n\
    state.ball_vx = BALL_SPEED_X * dir_x;\n\
    state.ball_vy = BALL_SPEED_Y;\n\
}\n\n\
fn update_score_text(world: &mut World, state: &State) {\n\
    if let Look::Text { text, .. } = &mut world.playing.score.look {\n\
        *text = format!(\"{} - {}\", state.left_score, state.right_score);\n\
    }\n\
}\n\n",
    );

    if computer {
        out.push_str(
            "fn computer_paddle(world: &mut World, state: &State, ctx: &Ctx) {\n\
    // Follow the ball while it travels toward the right paddle; otherwise ease back to center.\n\
    let target_y = if state.ball_vx > 0.0 {\n\
        let (_, ball_cy) = world.playing.ball.center();\n\
        ball_cy - world.playing.right.h * 0.5\n\
    } else {\n\
        (ctx.height - world.playing.right.h) * 0.5\n\
    };\n\
    let diff = target_y - world.playing.right.y;\n\
    let step = COMPUTER_SPEED * ctx.dt;\n\
    let max_y = ctx.height - world.playing.right.h;\n\
    world.playing.right.y =\n\
        (world.playing.right.y + diff.clamp(-step, step)).clamp(0.0, max_y);\n\
}\n\n",
        );
    }

    out.push_str(
        "pub fn playing_enter(world: &mut World, state: &mut State, _ctx: &Ctx) {\n\
    state.left_score = 0;\n\
    state.right_score = 0;\n\
    world.playing.left.y = 250.0;\n\
    world.playing.right.y = 250.0;\n\
    reset_ball(world, state, 1.0);\n\
    update_score_text(world, state);\n\
}\n\n",
    );

    out.push_str("pub fn playing_update(world: &mut World, state: &mut State, ctx: &Ctx) {\n");
    if computer {
        out.push_str(
            "    // Keys read every frame: W/S or Up/Down move the left paddle.\n\
    let move_left = if ctx.down(Key::W) || ctx.down(Key::Up) {\n\
        -1.0\n\
    } else if ctx.down(Key::S) || ctx.down(Key::Down) {\n\
        1.0\n\
    } else {\n\
        0.0\n\
    };\n\n\
    // Clamp paddles to the field height so they never leave the screen.\n\
    let max_y = ctx.height - world.playing.left.h;\n\
    world.playing.left.y =\n\
        (world.playing.left.y + move_left * PADDLE_SPEED * ctx.dt).clamp(0.0, max_y);\n\
    computer_paddle(world, state, ctx);\n\n",
        );
    } else {
        out.push_str(
            "    // Keys read every frame: W/S move the left paddle, Up/Down move the right paddle.\n\
    let move_left = if ctx.down(Key::W) {\n\
        -1.0\n\
    } else if ctx.down(Key::S) {\n\
        1.0\n\
    } else {\n\
        0.0\n\
    };\n\
    let move_right = if ctx.down(Key::Up) {\n\
        -1.0\n\
    } else if ctx.down(Key::Down) {\n\
        1.0\n\
    } else {\n\
        0.0\n\
    };\n\n\
    // Clamp paddles to the field height so they never leave the screen.\n\
    let max_y = ctx.height - world.playing.left.h;\n\
    world.playing.left.y =\n\
        (world.playing.left.y + move_left * PADDLE_SPEED * ctx.dt).clamp(0.0, max_y);\n\
    world.playing.right.y =\n\
        (world.playing.right.y + move_right * PADDLE_SPEED * ctx.dt).clamp(0.0, max_y);\n\n",
        );
    }

    out.push_str(
        "    world.playing.ball.x += state.ball_vx * ctx.dt;\n\
    world.playing.ball.y += state.ball_vy * ctx.dt;\n\n\
    // Bounce on the top and bottom walls by flipping vertical velocity.\n\
    if world.playing.ball.y <= 0.0 {\n\
        world.playing.ball.y = 0.0;\n\
        state.ball_vy = state.ball_vy.abs();\n\
    } else if world.playing.ball.y + world.playing.ball.h >= ctx.height {\n\
        world.playing.ball.y = ctx.height - world.playing.ball.h;\n\
        state.ball_vy = -state.ball_vy.abs();\n\
    }\n\n\
    // Award a point when the ball leaves the left or right edge of the field.\n\
    if world.playing.ball.x + world.playing.ball.w < 0.0 {\n\
        state.right_score += 1;\n\
        update_score_text(world, state);\n\
        reset_ball(world, state, 1.0);\n\
    } else if world.playing.ball.x > ctx.width {\n\
        state.left_score += 1;\n\
        update_score_text(world, state);\n\
        reset_ball(world, state, -1.0);\n\
    }\n\
}\n\n\
pub fn ball_hits_paddle(world: &mut World, state: &mut State, _ctx: &Ctx) {\n\
    let (bx, _) = world.playing.ball.center();\n\
    if bx < 400.0 && state.ball_vx < 0.0 {\n\
        world.playing.ball.x = world.playing.left.x + world.playing.left.w;\n\
        state.ball_vx = state.ball_vx.abs() * 1.05;\n\
    } else if bx >= 400.0 && state.ball_vx > 0.0 {\n\
        world.playing.ball.x = world.playing.right.x - world.playing.ball.w;\n\
        state.ball_vx = -state.ball_vx.abs() * 1.05;\n\
    }\n\
}\n\n\
pub fn someone_won(_world: &World, state: &State, _ctx: &Ctx) -> bool {\n\
    state.left_score >= WIN_SCORE || state.right_score >= WIN_SCORE\n\
}\n\n\
// crawrad:handlers\n",
    );

    out
}

/// Generates `src/game/game_over.rs` for Pong from resolved `answers`.
#[note("pong-template-pong-game-over-rs")]
pub fn pong_game_over_rs(answers: &Answers) -> String {
    let (left_wins, right_wins) = if is_computer(answers) {
        (
            "format!(\"You win {l}-{r}\")",
            "format!(\"The computer wins {r}-{l}\")",
        )
    } else {
        (
            "format!(\"Left wins {l}-{r}\")",
            "format!(\"Right wins {r}-{l}\")",
        )
    };

    format!(
        "use super::flow::*;\n\
use super::state::State;\n\
use crawrad_runtime_makepad::game::*;\n\n\
pub fn game_over_enter(world: &mut World, state: &mut State, _ctx: &Ctx) {{\n\
    if let Look::Text {{ text, .. }} = &mut world.game_over.banner.look {{\n\
        let l = state.left_score;\n\
        let r = state.right_score;\n\
        *text = if l >= r {{\n\
            {left_wins}\n\
        }} else {{\n\
            {right_wins}\n\
        }};\n\
    }}\n\
}}\n\n\
// crawrad:handlers\n"
    )
}

/// Returns `src/game/state.rs` for the Pong template.
#[note("pong-template-pong-state-rs")]
pub fn pong_state_rs() -> String {
    concat!(
        "// Put your game state here (scores, velocities, timers, etc.).\n\n",
        "#[derive(Default)]\n",
        "pub struct State {\n",
        "    pub ball_vx: f64,\n",
        "    pub ball_vy: f64,\n",
        "    pub left_score: u32,\n",
        "    pub right_score: u32,\n",
        "}\n",
    )
    .to_string()
}

fn replace_or_push_user_file(files: &mut Vec<Arquivo>, rel_path: &str, contents: String) {
    let path = PathBuf::from(rel_path);
    if let Some(existing) = files.iter_mut().find(|f| f.caminho == path) {
        existing.conteudo = contents;
    } else {
        files.push(Arquivo {
            caminho: path,
            conteudo: contents,
            dono: Dono::Usuario,
            adicoes: Vec::new(),
        });
    }
}

pub(crate) fn write_pong_template(
    folder: &Path,
    name: &str,
    manifest: &dyn Fn(crawrad_codegen::AlvoGerador, bool, bool) -> String,
    answers: &Answers,
) -> Result<(), String> {
    let mut toml = manifest(crawrad_codegen::AlvoGerador::Makepad, true, false);
    toml.push_str(&crate::platforms::manifest_block(families_of_template(
        "game_pong",
    )));
    std::fs::write(folder.join("Cargo.toml"), toml)
        .map_err(|e| format!("Failed to write Cargo.toml: {e}"))?;

    let flow = pong_flow(answers);
    let flow_json = flow
        .to_json()
        .map_err(|e| format!("Failed to serialize Pong .crawflow: {e}"))?;
    std::fs::write(folder.join(format!("{name}.crawflow")), flow_json)
        .map_err(|e| format!("Failed to write {name}.crawflow: {e}"))?;

    let crate_name = name.replace('-', "_");
    let mut files =
        crawrad_game::emit(&flow, &crate_name).map_err(|problems| problems[0].to_string())?;
    replace_or_push_user_file(&mut files, "src/game/playing.rs", pong_playing_rs(answers));
    replace_or_push_user_file(
        &mut files,
        "src/game/game_over.rs",
        pong_game_over_rs(answers),
    );
    replace_or_push_user_file(&mut files, "src/game/state.rs", pong_state_rs());
    crawrad_codegen::escrever(folder, &files).map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
#[path = "test/pong_template/test.rs"]
mod tests;

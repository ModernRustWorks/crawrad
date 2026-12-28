use std::path::{Path, PathBuf};

use crawrad_codegen::Dono;

use crate::emit::{dependencies, emit};
use crate::flow::{Entity, Flow, Key, Rect, Scene, Transition, Trigger, Visual};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("canonicalize repo root")
}

fn pong_flow() -> Flow {
    let path = repo_root().join("examples/games/pong/pong/pong.crawflow");
    let json = std::fs::read_to_string(&path).expect("read pong.crawflow");
    Flow::from_json(&json).expect("parse pong.crawflow")
}

#[test]
fn dependencies_lists_makepad_and_runtime() {
    assert_eq!(
        dependencies(),
        &["makepad-widgets", "crawrad-runtime-makepad"]
    );
}

#[test]
fn emitted_rust_files_parse_with_syn() {
    let flow = pong_flow();
    let files = emit(&flow, "pong").expect("emit pong");
    for file in &files {
        if file.caminho.extension().and_then(|s| s.to_str()) == Some("rs") {
            syn::parse_file(&file.conteudo).unwrap_or_else(|e| {
                panic!("syn failed to parse {}: {e}", file.caminho.display());
            });
        }
    }
}

#[test]
fn the_example_games_match_what_is_generated() {
    for (name, title) in [("pong", "pong"), ("dusk_drive", "Dusk Drive")] {
        matches_what_is_committed(name, title);
    }
}

fn matches_what_is_committed(name: &str, title: &str) {
    let root = repo_root().join(format!("examples/games/{name}/{name}"));
    let json = std::fs::read_to_string(root.join(format!("{name}.crawflow"))).expect("the flow");
    let flow = Flow::from_json(&json).expect("a flow");
    let files = emit(&flow, title).expect("emit");

    let mut checked = 0usize;
    for file in &files {
        if file.dono == Dono::Gerador {
            // CRAWRAD_BLESS=1 writes the example again after a change of the generator.
            if std::env::var_os("CRAWRAD_BLESS").is_some() {
                std::fs::write(root.join(&file.caminho), &file.conteudo).expect("bless");
            }
            let disk = std::fs::read_to_string(root.join(&file.caminho))
                .unwrap_or_else(|e| panic!("read {}: {e}", file.caminho.display()))
                .replace("\r\n", "\n");
            let generated = file.conteudo.replace("\r\n", "\n");
            assert_eq!(
                disk,
                generated,
                "{name}: committed {} disagrees with emit()",
                file.caminho.display()
            );
            checked += 1;
        }
    }
    assert_eq!(checked, 3);
}

#[test]
fn a_game_has_the_title_bar_of_every_program_and_hands_over_its_sound() {
    let files = emit(&pong_flow(), "pong").expect("emit pong");
    let flow = files.iter().find(|f| f.caminho.ends_with("flow.rs"));
    let code = &flow.expect("flow.rs").conteudo;
    for part in [
        "max = <CrawradCaptionMax> {}, close = <CrawradCaptionClose> {}",
        "caption::make_room(cx, &self.ui, dvec2(800.0, 600.0));",
        "caption::show_maximized(cx, &self.ui, e.new_geom.is_fullscreen);",
        "let sound = std::mem::take(&mut self.world.sound);",
    ] {
        assert!(code.contains(part), "{part} is not in\n{code}");
    }
}

#[test]
fn adicao_names_match_scene_handlers() {
    let flow = pong_flow();
    let files = emit(&flow, "pong").expect("emit pong");
    let playing = files
        .iter()
        .find(|f| f.caminho == Path::new("src/game/playing.rs"))
        .expect("playing.rs emitted");

    let names: Vec<&str> = playing
        .adicoes
        .iter()
        .map(|a| a.nome_da_fn.as_str())
        .collect();
    assert_eq!(
        names,
        vec![
            "playing_enter",
            "playing_update",
            "ball_hits_paddle",
            "someone_won",
        ]
    );
}

#[test]
fn emit_refuses_invalid_flow() {
    let invalid = Flow {
        version: 1,
        start: "Missing".to_string(),
        scenes: vec![Scene {
            name: "Title".to_string(),
            entities: vec![Entity {
                name: "box_one".to_string(),
                rect: Rect {
                    x: 0.0,
                    y: 0.0,
                    w: 10.0,
                    h: 10.0,
                },
                visual: Visual::Box {
                    color: "#ffffff".to_string(),
                },
                collides: false,
            }],
            on_enter: None,
            on_update: None,
            on_exit: None,
            on_key: Vec::new(),
            on_collide: Vec::new(),
            at: None,
        }],
        transitions: vec![Transition {
            from: "Title".to_string(),
            to: "Missing".to_string(),
            trigger: Trigger::Key(Key::Space),
        }],
    };
    assert!(emit(&invalid, "bad_game").is_err());
}

#[test]
fn emit_flow_includes_sketch_clear_and_ordering() {
    let flow = pong_flow();
    let files = emit(&flow, "pong").expect("emit pong");
    let flow_rs = files
        .iter()
        .find(|f| f.caminho == Path::new("src/game/flow.rs"))
        .expect("flow.rs emitted");

    assert!(flow_rs.conteudo.contains("pub sketch: Sketch,"));
    assert!(flow_rs.conteudo.contains(
        "pub fn step(world: &mut World, state: &mut State, ctx: &Ctx) {\n    world.sketch.clear();"
    ));
    assert!(flow_rs.conteudo.contains(
        "pub fn entities(world: &World) -> Vec<&Entity> {\n    let mut all: Vec<&Entity> = world.sketch.shapes().iter().collect();\n    all.extend(match world.scene {"
    ));
}

#[test]
fn a_game_that_draws_everything_itself_has_nothing_idle() {
    let mut flow = pong_flow();
    let written = |flow: &Flow| {
        let files = emit(flow, "Pong").expect("a valid flow");
        let flow_rs = files.iter().find(|f| f.caminho.ends_with("flow.rs"));
        flow_rs.expect("the flow").conteudo.clone()
    };
    assert!(written(&flow).contains("Key, Look, Sketch, Sound, parse_hex_color}"));

    for scene in &mut flow.scenes {
        scene.entities.clear();
        scene.on_collide.clear();
    }
    let text = written(&flow);
    assert!(text.contains("{Ctx, Entity, GameViewWidgetRefExt, Key, Sketch, Sound};"));
    // An empty list for each scene has no type the compiler could tell
    assert!(!text.contains("vec![]"), "{text}");
    assert!(!text.contains("PlayingWorld"), "{text}");
    assert!(text.contains("    world.sketch.shapes().iter().collect()\n}"));
}

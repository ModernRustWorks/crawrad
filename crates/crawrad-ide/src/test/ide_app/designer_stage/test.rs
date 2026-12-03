//! The IDE must SHOW the gesture it is performing (issue #52).
//!
//! Placing a component is the Form Designer's whole motion: open the palette,
//! find the class, drop it on the form. Before this, `designer.add_component`
//! skipped to the last step. Forty-four calls were measured on the form built
//! for #50, every one accepted, and not one brought the palette up.
//!
//! The view was worse, and the issue did not know it: the `designer.*` tools
//! never went through `check_action_preconditions`, where `Action::view` is
//! honoured, so the `ViewAffinity::Design` declared on `component.add` did
//! nothing on this path. A design mutation sent while the IDE sat in Code
//! changed the form and showed NOTHING.
//!
//! These tests drive the real headless `IdeApp` through the real MCP server, so
//! they fail if the staging is removed, bypassed, or wired to the wrong panel.

use serde_json::{Value, json};

use super::mcp_server_tests::create_test_ide_app;
use crate::ide_app::mcp_host::McpServer;
use crate::ide_app::source::Center;
use crawrad_actions::Panel;

/// Sends one MCP `tools/call` and returns the parsed response.
fn call(
    server: &mut McpServer,
    app: &mut crate::ide_app::IdeApp,
    cx: &mut makepad_widgets::Cx,
    name: &str,
    arguments: Value,
) -> Value {
    let req = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/call",
        "params": { "name": name, "arguments": arguments }
    });
    let raw = server.handle_raw_request(app, cx, &req.to_string());
    serde_json::from_str(&raw).expect("valid json")
}

#[test]
fn placing_a_component_from_code_view_opens_the_designer_and_the_palette() {
    let (mut cx, mut app) = create_test_ide_app();
    let mut server = McpServer::new("test-inst");

    // The IDE is left where it hurts: the code editor, with the palette CLOSED.
    //
    // Closing it is not decoration. The default layout already shows the
    // Components panel, so a test that only asserts it is visible afterwards
    // passes whether or not the tool opens anything -- measured: removing the
    // `aplicar_arranjo` call left this test green until the panel was closed
    // here first. A test that cannot reproduce the condition proves nothing.
    app.aplicar_arranjo(
        &mut cx,
        crawrad_actions::LayoutCommand::Hide(Panel::Components),
    );
    app.set_center(Center::Code);
    assert_eq!(app.center(), Center::Code, "the premise did not hold");
    assert!(
        !app.painel_a_vista(&app.arranjo(), Panel::Components),
        "the premise did not hold: the palette was still up before the call"
    );

    let resp = call(
        &mut server,
        &mut app,
        &mut cx,
        "designer.add_component",
        json!({ "class": "Button", "parent": "form_main", "x": 10, "y": 20 }),
    );
    assert!(
        resp.get("error").is_none(),
        "the call itself failed, so it proves nothing about the view: {resp}"
    );

    assert_eq!(
        app.center(),
        Center::Design,
        "a component was placed while the IDE stayed in Code: the person watching \
         saw nothing happen"
    );
    assert!(
        app.painel_a_vista(&app.arranjo(), Panel::Components),
        "the component landed without the palette ever coming up: nothing on \
         screen says which class was picked, or that a palette was involved"
    );
    assert_eq!(
        app.filtro, "Button",
        "the palette must be filtered to the class being placed, so `Button` is \
         highlighted at the moment a Button lands on the form"
    );
}

#[test]
fn the_component_really_lands_while_the_view_moves() {
    // Guards the obvious way to make the test above pass for nothing: staging
    // the IDE and then refusing or dropping the mutation.
    let (mut cx, mut app) = create_test_ide_app();
    let mut server = McpServer::new("test-inst");
    app.set_center(Center::Code);
    let before = app.doc().expect("form").ir().nodes.len();

    call(
        &mut server,
        &mut app,
        &mut cx,
        "designer.add_component",
        json!({ "class": "Button", "parent": "form_main", "x": 10, "y": 20 }),
    );

    assert_eq!(
        app.doc().expect("form").ir().nodes.len(),
        before + 1,
        "the view moved but no component was added"
    );
}

#[test]
fn deleting_is_not_a_palette_gesture_but_still_ends_in_design() {
    // The decision the issue left open, locked so it is not quietly reversed:
    // you delete on the canvas and rename in the Inspector; forcing the palette
    // up for those would be ritual, not truth. The VIEW still moves, because
    // every design mutation must end where it can be seen.
    let (mut cx, mut app) = create_test_ide_app();
    let mut server = McpServer::new("test-inst");

    call(
        &mut server,
        &mut app,
        &mut cx,
        "designer.add_component",
        json!({ "class": "Button", "parent": "form_main", "x": 10, "y": 20 }),
    );
    let id = app
        .doc()
        .expect("form")
        .ir()
        .nodes
        .keys()
        .find(|k| *k != "form_main")
        .expect("the Button that was just placed")
        .clone();

    // Close the palette and go back to code, then delete.
    app.aplicar_arranjo(
        &mut cx,
        crawrad_actions::LayoutCommand::Hide(Panel::Components),
    );
    app.set_center(Center::Code);

    call(
        &mut server,
        &mut app,
        &mut cx,
        "designer.delete_component",
        json!({ "id": id }),
    );

    assert_eq!(
        app.center(),
        Center::Design,
        "a component was deleted behind the code editor"
    );
    assert!(
        !app.painel_a_vista(&app.arranjo(), Panel::Components),
        "deleting opened the palette: it is not a palette gesture"
    );
}

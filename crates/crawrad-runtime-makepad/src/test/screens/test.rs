use crate::screens::{content_size, is_input_event, is_slide_mode};
use makepad_widgets::makepad_platform::event::{
    KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseDownEvent, TimerEvent, WindowClosedEvent,
};
use makepad_widgets::{DVec2, Event, WindowId};

#[test]
fn slide_mode_matches_android_target() {
    assert_eq!(is_slide_mode(), cfg!(target_os = "android"));
}

#[test]
fn input_events_are_separated_from_lifecycle_and_timers() {
    let mouse_down = Event::MouseDown(MouseDownEvent {
        abs: DVec2::default(),
        button: MouseButton::PRIMARY,
        window_id: WindowId(0, 0),
        modifiers: KeyModifiers::default(),
        time: 0.0,
        handled: Default::default(),
    });
    let key_down = Event::KeyDown(KeyEvent {
        key_code: KeyCode::Escape,
        is_repeat: false,
        modifiers: KeyModifiers::default(),
        time: 0.0,
    });
    let timer = Event::Timer(TimerEvent {
        time: None,
        timer_id: 1,
    });
    let closed = Event::WindowClosed(WindowClosedEvent {
        window_id: WindowId(0, 0),
    });

    assert!(is_input_event(&mouse_down));
    assert!(is_input_event(&key_down));
    assert!(!is_input_event(&timer));
    assert!(!is_input_event(&closed));
    assert!(!is_input_event(&Event::Startup));
}

#[test]
fn a_sliding_screen_fills_the_window_and_a_modal_keeps_its_own_size() {
    let window = DVec2 {
        x: 1200.0,
        y: 900.0,
    };
    assert_eq!(content_size(true, (390.0, 844.0), window, true), window);
    assert_eq!(
        content_size(false, (390.0, 400.0), window, true),
        DVec2 { x: 390.0, y: 400.0 }
    );
    // Taller than the window: what is left under the title bar.
    assert_eq!(content_size(false, (390.0, 2000.0), window, true).y, 868.0);
    // With no title bar all the room is its own, and it may be as small as a toolbar.
    let bare = |designed| content_size(false, designed, window, false);
    assert_eq!(bare((390.0, 2000.0)).y, 900.0);
    assert_eq!(bare((160.0, 54.0)), DVec2 { x: 160.0, y: 54.0 });
}

#[test]
fn slide_mode_depends_on_platform_and_web_width() {
    use crate::screens::{SLIDE_WIDTH_THRESHOLD, ScreenPlatform, slide_mode_for};

    assert!(slide_mode_for(ScreenPlatform::Android, 390.0));
    assert!(slide_mode_for(ScreenPlatform::Android, 1280.0));

    assert!(slide_mode_for(ScreenPlatform::Web, 390.0));
    assert!(slide_mode_for(
        ScreenPlatform::Web,
        SLIDE_WIDTH_THRESHOLD - 1.0
    ));
    assert!(!slide_mode_for(ScreenPlatform::Web, SLIDE_WIDTH_THRESHOLD));
    assert!(!slide_mode_for(ScreenPlatform::Web, 1280.0));

    assert!(!slide_mode_for(ScreenPlatform::Desktop, 390.0));
    assert!(!slide_mode_for(ScreenPlatform::Desktop, 1280.0));
}

#[test]
fn a_closed_screen_takes_its_popups_out_of_the_overlay() {
    let mut cx = makepad_widgets::Cx::new(Box::new(|_, _| {}));
    let pool = &mut cx.draw_lists;
    let overlay = pool.alloc();
    let kept = pool.alloc();
    let closed = pool.alloc();
    let reused = pool.alloc();
    for list in [&kept, &closed, &reused] {
        pool[overlay.id()].append_sub_list(1, list.id());
    }

    drop(closed);
    let old = reused.id();
    drop(reused);
    // Its slot now belongs to another list, which the overlay does not hold.
    let taken = pool.alloc();
    assert_eq!(taken.id().index(), old.index());

    pool.forget_gone();

    let items = &pool[overlay.id()].draw_items;
    let held: Vec<_> = (0..items.len())
        .filter_map(|index| items[index].kind.sub_list())
        .collect();
    assert_eq!(held, [kept.id()]);
}

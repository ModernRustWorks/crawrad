use super::*;

fn rect(x: f64, y: f64, width: f64, height: f64) -> ScreenRect {
    ScreenRect {
        x,
        y,
        width,
        height,
    }
}

fn geom(at: (f64, f64), size: (f64, f64), maximized: bool) -> WindowGeom {
    WindowGeom {
        dpi_factor: 1.0,
        is_fullscreen: maximized,
        position: dvec2(at.0, at.1),
        inner_size: dvec2(size.0, size.1),
        outer_size: dvec2(size.0, size.1),
        ..Default::default()
    }
}

#[test]
fn what_is_written_is_read_back() {
    let kept = Kept {
        at: (-1200.0, 40.5),
        size: (800.0, 600.0),
        maximized: true,
    };
    assert_eq!(Kept::read(&kept.write()), Some(kept));
}

#[test]
fn a_broken_file_is_no_memory() {
    for text in [
        "",
        "another program\nat 1 2\nsize 3 4\n",
        "crawrad-window 1\nat 1 2\n",
        "crawrad-window 1\nat 1 2\nsize 0 0\n",
        "crawrad-window 1\nat x 2\nsize 3 4\n",
        "crawrad-window 1\nat NaN 2\nsize 3 4\n",
    ] {
        assert_eq!(Kept::read(text), None, "{text:?}");
    }
}

#[test]
fn a_window_on_the_monitor_stays_where_it_was() {
    let work = rect(0.0, 0.0, 1920.0, 1040.0);
    let snapped = rect(-7.0, 0.0, 974.0, 1047.0);
    assert_eq!(reachable(snapped, work), snapped);
    let half_out = rect(1500.0, 200.0, 800.0, 600.0);
    assert_eq!(reachable(half_out, work), half_out);
}

#[test]
fn a_window_of_a_monitor_that_is_gone_comes_inside() {
    let work = rect(0.0, 0.0, 1920.0, 1040.0);
    assert_eq!(
        reachable(rect(2500.0, 100.0, 800.0, 600.0), work),
        rect(1120.0, 100.0, 800.0, 600.0)
    );
    assert_eq!(
        reachable(rect(-3000.0, -900.0, 2600.0, 1500.0), work),
        rect(0.0, 0.0, 1920.0, 1040.0)
    );
}

#[test]
fn maximized_the_size_to_go_back_to_stays() {
    let mut memory = WindowMemory::default();
    memory.see(&geom((100.0, 80.0), (800.0, 600.0), false));
    memory.see(&geom((0.0, 0.0), (1920.0, 1040.0), true));
    assert_eq!(memory.now.size, (800.0, 600.0));
    assert_eq!(memory.now.at, (100.0, 80.0));
    assert!(memory.now.maximized);
}

#[test]
fn minimized_nothing_changes() {
    let mut memory = WindowMemory::default();
    memory.see(&geom((0.0, 0.0), (1920.0, 1040.0), true));
    memory.see(&geom((-32000.0, -32000.0), (160.0, 28.0), false));
    memory.see(&geom((10.0, 10.0), (0.0, 0.0), false));
    assert!(memory.now.maximized);
}

#[test]
fn the_file_is_made_with_its_folder() {
    let root = std::env::temp_dir().join(format!("crawrad-remember-{}", std::process::id()));
    let file = root.join("app").join("window.txt");
    let kept = Kept {
        at: (1.0, 2.0),
        size: (3.0, 4.0),
        maximized: false,
    };
    write(&file, kept);
    let back = read(&file);
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(back, Some(kept));
}

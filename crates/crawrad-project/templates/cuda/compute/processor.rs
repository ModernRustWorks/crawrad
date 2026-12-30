//! The count on the processor: a few cores, each with some lines of the picture.

use std::sync::atomic::{AtomicU32, Ordering};
use std::thread;

use super::View;

/// How many turns each point takes to escape, line by line.
pub fn count(view: View) -> Vec<u32> {
    let mut turns = vec![0; view.points()];
    if turns.is_empty() {
        return turns;
    }
    let helpers = thread::available_parallelism().map_or(1, usize::from);
    // Some lines take much longer than others, so nobody is given a share at the start: who
    // is free takes the next line.
    let next = AtomicU32::new(0);
    let done: Vec<Vec<(u32, Vec<u32>)>> = thread::scope(|scope| {
        let work = || {
            let mut lines = Vec::new();
            loop {
                let y = next.fetch_add(1, Ordering::Relaxed);
                if y >= view.height {
                    return lines;
                }
                lines.push((y, line(view, y)));
            }
        };
        let all: Vec<_> = (0..helpers).map(|_| scope.spawn(work)).collect();
        all.into_iter().flat_map(|one| one.join()).collect()
    });
    for (y, line) in done.into_iter().flatten() {
        let start = y as usize * view.width as usize;
        turns[start..start + line.len()].copy_from_slice(&line);
    }
    turns
}

fn line(view: View, y: u32) -> Vec<u32> {
    let imaginary = view.top + view.step * y as f32;
    (0..view.width)
        .map(|x| escape(view.left + view.step * x as f32, imaginary, view.limit))
        .collect()
}

/// `z = z² + c`, over and over: how many turns until `z` is further than 2 from the centre.
/// The points that never leave are the figure.
pub fn escape(real: f32, imaginary: f32, limit: u32) -> u32 {
    let (mut a, mut b) = (0.0_f32, 0.0_f32);
    let mut turn = 0;
    while turn < limit && a * a + b * b <= 4.0 {
        (a, b) = (a * a - b * b + real, 2.0 * a * b + imaginary);
        turn += 1;
    }
    turn
}

//! Mahdi tiling: new windows join the layout, freed space grows the rest, keyboard drives it.

#[path = "common/raw.rs"]
mod raw;

use raw::Raw;
use mahdios_gfx::Rect;
use mahdios_proto::{Event, Request};
use mahdios_wm::{Config, HostAction, Mode};

fn tiling_raw() -> Raw {
    Raw::with(Config { tiling: true, ..Config::default() })
}

/// The engine's tiling slots for `n` windows, computed exactly as `wm.rs` does (scale 100 %).
fn slots(work: Rect, n: usize) -> Vec<Rect> {
    let g = 6;
    let inner = Rect::new(work.x + g, work.y + g, (work.w - 2 * g).max(1), (work.h - 2 * g).max(1));
    if n <= 1 {
        return vec![inner];
    }
    let master_w = ((inner.w as f32 * 0.6) as i32).clamp(1, (inner.w - g).max(1));
    let k = (n - 1) as i32;
    let h = ((inner.h - (k - 1) * g) / k).max(1);
    let mut out = vec![Rect::new(inner.x, inner.y, master_w, inner.h)];
    for i in 0..k {
        out.push(Rect::new(inner.x + master_w + g, inner.y + i * (h + g), (inner.w - master_w - g).max(1), h));
    }
    out
}

#[test]
fn new_windows_tile_master_stack() {
    let mut r = tiling_raw();
    let c = r.client();
    let work = r.eng.work_area();
    r.window(c, 1, 400, 300);
    r.wait(400);
    let w1 = r.info(c, 1);
    assert_eq!(w1.mode, Mode::Tiled);
    assert_eq!(w1.frame, slots(work, 1)[0], "{:?}", w1.frame);

    r.window(c, 2, 300, 200);
    r.wait(400);
    let s2 = slots(work, 2);
    assert_eq!(r.info(c, 1).frame, s2[0], "master keeps its slot");
    assert_eq!(r.info(c, 2).frame, s2[1], "second window joins the stack");

    r.window(c, 3, 300, 200);
    r.wait(400);
    let s3 = slots(work, 3);
    assert_eq!(r.info(c, 1).frame, s3[0]);
    assert_eq!(r.info(c, 2).frame, s3[1]);
    assert_eq!(r.info(c, 3).frame, s3[2]);

    // The three frames tile the work area without overlaps.
    for a in &s3 {
        for b in &s3 {
            if a == b {
                continue;
            }
            assert!(a.intersect(b).is_empty(), "{a:?} overlaps {b:?}");
        }
    }
}

#[test]
fn closing_and_minimizing_free_their_space() {
    let mut r = tiling_raw();
    let c = r.client();
    let work = r.eng.work_area();
    r.window(c, 1, 400, 300);
    r.window(c, 2, 300, 200);
    r.wait(400);
    r.req(c, Request::DestroyWindow { window: 2 });
    r.wait(400);
    assert_eq!(r.info(c, 1).frame, slots(work, 1)[0], "closing the stack window grows the master");

    r.window(c, 3, 300, 200);
    r.wait(400);
    let s = slots(work, 2);
    assert_eq!(r.info(c, 1).frame, s[0]);
    assert_eq!(r.info(c, 3).frame, s[1]);
    // Minimizing (Logo+Down twice: first it floats, then it minimizes) hides the window
    // from the layout.
    r.key(125, true);
    r.key(108, true); // Down
    r.key(108, false);
    r.key(125, false);
    r.wait(400);
    r.key(125, true);
    r.key(108, true);
    r.key(108, false);
    r.key(125, false);
    r.wait(400);
    assert!(r.info(c, 3).minimized);
    assert_eq!(r.info(c, 1).frame, slots(work, 1)[0], "the master grows back");
}

#[test]
fn super_enter_launches_a_terminal() {
    let mut r = tiling_raw();
    let _c = r.client();
    r.key(125, true); // Logo down
    r.key(28, true); // Enter down
    r.key(28, false);
    r.key(125, false);
    r.wait(10);
    assert!(r.actions.contains(&HostAction::Launch { command: "/bin/terminal".into() }), "{:?}", r.actions);
}

#[test]
fn super_q_closes_the_focused_window() {
    let mut r = tiling_raw();
    let c = r.client();
    r.window(c, 1, 400, 300);
    r.wait(400);
    r.key(125, true);
    r.key(16, true); // 'q'
    r.key(16, false);
    r.key(125, false);
    let ev = r.take(c);
    assert!(ev.contains(&Event::CloseRequested { window: 1 }), "{ev:?}");
}

#[test]
fn super_t_floats_and_retiles() {
    let mut r = tiling_raw();
    let c = r.client();
    let work = r.eng.work_area();
    r.window(c, 1, 400, 300);
    r.window(c, 2, 300, 200);
    r.wait(400);
    // Focus the master (window 1): Super+K moves focus to the previous tiled window.
    r.key(125, true);
    r.key(37, true); // 'k'
    r.key(37, false);
    r.key(125, false);
    // Float it: Super+T.
    r.key(125, true);
    r.key(20, true); // 't'
    r.key(20, false);
    r.key(125, false);
    r.wait(400);
    let w1 = r.info(c, 1);
    assert_eq!(w1.mode, Mode::Normal);
    assert!(work.contains_rect(&w1.frame));
    assert_eq!(r.info(c, 2).frame, slots(work, 1)[0], "the last tiled window takes the full area");
    // Tile it back: it rejoins as the newest stack slot (like dwm/i3).
    r.key(125, true);
    r.key(20, true);
    r.key(20, false);
    r.key(125, false);
    r.wait(400);
    let s = slots(work, 2);
    assert_eq!(r.info(c, 1).frame, s[1], "re-tiled into the stack");
    assert_eq!(r.info(c, 2).frame, s[0]);
}

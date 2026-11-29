use crate::app::*;
use crate::canvas::*;
use crate::dialogs::Dialog;
use eframe::egui::{self, Key, Modifiers};
use egui_kittest::{Harness, kittest::Queryable};
use weftover_core::{Axis, Draft, sequence};

fn test_app() -> App {
    let mut app = App::new(None, None);
    app.home = false;
    app
}

fn harness() -> Harness<'static, App> {
    let mut h = Harness::builder()
        .with_size(egui::vec2(1280.0, 860.0))
        .build_eframe(|cc| {
            crate::theme::install(&cc.egui_ctx);
            test_app()
        });
    h.run();
    h
}

/// Finds a screen position whose status text matches.
fn find(h: &mut Harness<'_, App>, want: &str) -> egui::Pos2 {
    for y in (52..840).step_by(5) {
        for x in (280..1280).step_by(5) {
            let p = egui::pos2(x as f32, y as f32);
            h.hover_at(p);
            h.step();
            if h.state().canvas.status == want {
                return p;
            }
        }
    }
    panic!("nothing on screen says {want}");
}

/// Clicks where something keeps moving, so the screen never settles.
fn press(h: &mut Harness<'_, App>, p: egui::Pos2) {
    h.drag_at(p);
    h.step();
    h.drop_at(p);
    h.run_steps(3);
}

fn click(h: &mut Harness<'_, App>, p: egui::Pos2) {
    h.drag_at(p);
    h.step();
    h.drop_at(p);
    h.run();
}

#[test]
fn clicking_the_tieup_toggles_and_undoes() {
    let mut h = harness();
    let before = h.state().doc.draft().clone();
    let p = find(&mut h, "Treadle 3, shaft 8");
    click(&mut h, p);
    let bit = |h: &Harness<'_, App>| h.state().doc.draft().tieup[2] >> 7 & 1;
    assert_ne!(bit(&h), before.tieup[2] >> 7 & 1);
    h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    h.run();
    assert_eq!(*h.state().doc.draft(), before);
}

#[test]
fn dragging_the_threading_is_one_undo_step() {
    let mut h = harness();
    let before = h.state().doc.draft().clone();
    let a = find(&mut h, "End 2, shaft 8");
    let b = find(&mut h, "End 12, shaft 8");
    h.drag_at(a);
    h.step();
    h.hover_at(b);
    h.step();
    h.drop_at(b);
    h.run();
    let d = h.state().doc.draft();
    assert!(
        d.warp[1..12].iter().all(|t| t.set == 128),
        "gaps in the stroke"
    );
    h.state_mut().doc.undo();
    assert_eq!(*h.state().doc.draft(), before);
}

#[test]
fn dragging_the_numbers_selects_then_delete_removes() {
    let mut h = harness();
    let a = find(&mut h, "End 2: drag to select ends");
    let b = find(&mut h, "End 5: drag to select ends");
    h.drag_at(a);
    h.step();
    h.hover_at(b);
    h.step();
    h.drop_at(b);
    h.run();
    assert_eq!(h.state().ed.selection, Selection::along(Axis::Warp, 1..5));
    h.key_press(Key::Delete);
    h.run();
    assert_eq!(h.state().doc.draft().warp.len(), 52);
    assert_eq!(h.state().ed.selection, Selection::default());
}

fn drag(h: &mut Harness<'_, App>, a: egui::Pos2, b: egui::Pos2) {
    h.drag_at(a);
    h.step();
    h.hover_at(b);
    h.step();
    h.drop_at(b);
    h.run();
}

fn select_block(h: &mut Harness<'_, App>) {
    let on = |end, pick, d: &Draft| {
        let top = if d.warp_up(end, pick) { "warp" } else { "weft" };
        format!("End {}, pick {}: {top} on top", end + 1, pick + 1)
    };
    let a = on(2, 3, h.state().doc.draft());
    let b = on(7, 8, h.state().doc.draft());
    let (a, b) = (find(h, &a), find(h, &b));
    drag(h, a, b);
    let want = Selection {
        warp: Some(2..8),
        weft: Some(3..9),
    };
    assert_eq!(h.state().ed.selection, want);
}

#[test]
fn dragging_the_cloth_selects_a_block_and_buttons_repeat_it() {
    let mut h = harness();
    let before = h.state().doc.draft().clone();
    select_block(&mut h);
    assert_eq!(*h.state().doc.draft(), before, "selecting must not edit");
    h.get_by_label("both").click();
    h.run();
    let d = h.state().doc.draft();
    assert_eq!((d.warp.len(), d.weft.len()), (56, 56));
    assert!((6..56).all(|i| d.warp[i] == d.warp[i - 6]));
    assert!((6..56).all(|i| d.weft[i] == d.weft[i - 6]));
    assert_eq!(d.warp[2..8], before.warp[2..8]);
    h.state_mut().doc.undo();
    assert_eq!(*h.state().doc.draft(), before);
    h.get_by_label("Add across").click();
    h.run();
    assert_eq!(h.state().doc.draft().warp.len(), 62);
}

#[test]
fn pulling_a_handle_repeats_and_is_one_undo_step() {
    let mut h = harness();
    let before = h.state().doc.draft().clone();
    select_block(&mut h);
    // Row-major search meets the left handle first.
    let edge = find(&mut h, "Drag to repeat across, or double-click to fill");
    let cell = h.state().ed.cell;
    let far = egui::pos2(edge.x - cell * 11.0, edge.y);
    drag(&mut h, edge, far);
    let d = h.state().doc.draft().clone();
    assert_eq!(d.warp[8..14], before.warp[2..8]);
    assert_eq!(d.weft, before.weft);
    h.state_mut().doc.undo();
    assert_eq!(*h.state().doc.draft(), before);
}

#[test]
fn rulers_select_and_shift_extends() {
    let mut h = harness();
    let a = find(&mut h, "End 3: drag to select ends");
    let b = find(&mut h, "End 10: drag to select ends");
    click(&mut h, a);
    assert_eq!(h.state().ed.selection, Selection::along(Axis::Warp, 2..3));
    h.event(egui::Event::ModifiersChanged(Modifiers::SHIFT));
    h.event_modifiers(egui::Event::PointerMoved(b), Modifiers::SHIFT);
    for pressed in [true, false] {
        let event = egui::Event::PointerButton {
            pos: b,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Modifiers::SHIFT,
        };
        h.event_modifiers(event, Modifiers::SHIFT);
        h.step();
    }
    assert_eq!(h.state().ed.selection, Selection::along(Axis::Warp, 2..10));
}

#[test]
fn deleting_a_block_explains_instead_of_guessing() {
    let mut h = harness();
    let before = h.state().doc.draft().clone();
    select_block(&mut h);
    h.key_press(Key::Delete);
    h.run();
    assert_eq!(*h.state().doc.draft(), before);
    assert!(h.state().toast.as_ref().is_some_and(|t| t.error));
}

#[test]
fn large_draft_sequence_select_repeat_and_navigation() {
    let mut h = harness();
    h.state_mut().load(Draft::new(8, 10, 500, 300), None);
    h.state_mut().sequence = "3x(1-8, 7-2)".into();
    h.run();
    h.get_by_label("Fill").click_accesskit();
    h.run();
    let d = h.state().doc.draft();
    assert_eq!(d.warp.len(), 500);
    assert_eq!(sequence::period(&d.warp[..42]), Some(14));
    // Zooming in keeps the middle of the view in the middle.
    h.state_mut().canvas.scroll_to_test(200.0, 120.0);
    h.run();
    let mid = |h: &Harness<'_, App>| {
        let (e, p) = h.state().canvas.visible_test();
        ((e.start + e.end) / 2, (p.start + p.end) / 2)
    };
    let before = mid(&h);
    h.state_mut().ed.cell = 26.0;
    h.run();
    let after = mid(&h);
    assert!(
        before.0.abs_diff(after.0) < 6 && before.1.abs_diff(after.1) < 6,
        "{before:?} {after:?}"
    );
    // Selecting part of it and zooming there shows it.
    h.state_mut().ed.selection = Selection {
        warp: Some(300..340),
        weft: Some(200..220),
    };
    h.run();
    h.get_by_label("Zoom to it").click();
    h.run();
    let (e, p) = h.state().canvas.visible_test();
    assert!(
        e.start <= 300 && e.end >= 339 && p.start <= 200 && p.end >= 220,
        "{e:?} {p:?}"
    );
}

#[test]
fn paste_replaces_selection_including_everything() {
    let mut app = test_app();
    app.ed.selection = Selection::along(Axis::Warp, 0..56);
    app.paste("weftover warp\n1 1\n2 1\n");
    assert_eq!(
        app.doc
            .draft()
            .warp
            .iter()
            .map(|t| t.set)
            .collect::<Vec<_>>(),
        [1, 2]
    );
    assert_eq!(app.ed.selection.warp, Some(0..2));
}

#[test]
fn buttons_work_and_new_asks_before_discarding() {
    let mut h = harness();
    h.get_by_label("Plain").click_accesskit();
    h.run();
    assert_eq!(h.state().doc.draft().tieup[0], 0b01010101);
    h.key_press_modifiers(Modifiers::COMMAND, Key::N);
    h.run();
    assert!(matches!(h.state().dialog, Some(Dialog::Unsaved(_))));
    h.get_by_label("Don't save").click();
    h.run();
    h.get_by_label("Create").click();
    h.run();
    assert_eq!(h.state().doc.draft().warp.len(), 200);
    assert!(!h.state().doc.is_dirty());
}

#[test]
fn extreme_drafts_render() {
    for (s, t, e, p) in [(64, 64, 10_000, 10_000), (1, 1, 1, 1)] {
        let mut h = harness();
        h.state_mut().load(Draft::new(s, t, e, p), None);
        for cell in [MIN_CELL, 13.0, MAX_CELL] {
            h.state_mut().ed.cell = cell;
            h.run();
        }
    }
}

#[test]
fn a_weave_can_be_applied_and_undone_from_its_toast() {
    let mut h = harness();
    let before = h.state().doc.draft().clone();
    h.key_press_modifiers(Modifiers::COMMAND, Key::L);
    h.run();
    assert_eq!(h.state().places, [Place::Library]);
    h.get_by_label("Use in this draft").click();
    h.run();
    assert!(h.state().places.is_empty());
    let d = h.state().doc.draft();
    assert_eq!(
        (d.warp.len(), d.weft.len()),
        (before.warp.len(), before.weft.len())
    );
    assert_ne!(*d, before);
    // The toolbar has one too; the toast is drawn last.
    h.get_all_by_label("Undo").last().unwrap().click();
    h.run();
    assert_eq!(*h.state().doc.draft(), before);
}

#[test]
fn home_starts_a_draft_from_a_weave() {
    let mut h = Harness::builder()
        .with_size(egui::vec2(1280.0, 860.0))
        .build_eframe(|cc| {
            crate::theme::install(&cc.egui_ctx);
            App::new(None, None)
        });
    h.run();
    h.get_by_label("Start from a weave").click();
    h.run();
    h.get_by_label("Start a draft").click();
    h.run();
    assert!(!h.state().home && h.state().places.is_empty() && !h.state().doc.is_dirty());
}

#[test]
fn crash_recovery_brings_work_back_as_unsaved() {
    let dir = std::env::temp_dir().join(format!("weftover-app-{}", std::process::id()));
    let recovery = dir.join("recovery");
    std::fs::create_dir_all(&recovery).unwrap();
    let mut d = Draft::sample();
    d.title = "Nearly lost".into();
    let text = format!(
        "; recovered: scarf.wif\r\n{}",
        weftover_core::wif::write(&d)
    );
    std::fs::write(recovery.join("1-1.wif"), text).unwrap();
    std::fs::write(recovery.join("1-1.lock"), "").unwrap();
    let mut app = App::new(None, Some(dir.clone()));
    let found = app.found[0].clone();
    app.recover(&found);
    assert_eq!(app.doc.draft().title, "Nearly lost");
    assert!(app.doc.is_dirty() && !app.home);
    assert_eq!(app.name(), "scarf.wif");
    assert!(!recovery.join("1-1.wif").exists());
    assert_eq!(
        std::fs::read_dir(&recovery).unwrap().count(),
        2,
        "its own copy and lock"
    );
    drop(app);
    assert_eq!(std::fs::read_dir(&recovery).unwrap().count(), 0);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn every_tab_and_theme_draws() {
    let mut h = harness();
    for dark in [false, true] {
        h.state_mut().settings.dark = dark;
        for tab in [Tab::Threads, Tab::Color, Tab::Cloth] {
            h.state_mut().tab = tab;
            h.run();
        }
    }
}

#[test]
fn a_weave_can_go_in_the_selection_only() {
    let mut h = harness();
    let before = h.state().doc.draft().clone();
    h.state_mut().ed.selection = Selection {
        warp: Some(16..40),
        weft: Some(16..40),
    };
    h.run();
    h.get_by_label("Change weave").click();
    h.run();
    h.get_by_label("Use in the selection").click();
    h.run();
    assert!(h.state().places.is_empty());
    let d = h.state().doc.draft().clone();
    for e in 0..56 {
        for p in 0..56 {
            if !((16..40).contains(&e) && (16..40).contains(&p)) {
                assert_eq!(d.warp_up(e, p), before.warp_up(e, p));
            }
        }
    }
    assert!((16..39).all(|e| d.warp_up(e, 20) != d.warp_up(e + 1, 20)));
    h.state_mut().doc.undo();
    assert_eq!(*h.state().doc.draft(), before);
}

#[test]
fn a_selection_can_be_kept_and_placed_again() {
    let dir = std::env::temp_dir().join(format!("weftover-ui-{}", std::process::id()));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1280.0, 860.0))
        .build_eframe(|cc| {
            crate::theme::install(&cc.egui_ctx);
            let mut app = App::new(None, Some(dir.clone()));
            app.home = false;
            app
        });
    h.run();
    h.state_mut().ed.selection = Selection {
        warp: Some(0..8),
        weft: Some(0..8),
    };
    h.run();
    h.get_by_label("Save block").click();
    h.run();
    h.state_mut().blocks.name = "Star".into();
    h.run();
    h.get_by_label("Save it").click();
    h.run();
    assert_eq!(h.state().blocks.list.len(), 1);
    h.state_mut().ed.selection = Selection {
        warp: Some(11..30),
        weft: Some(3..20),
    };
    h.run();
    h.get_by_label("Fill selection").click();
    h.run();
    let (d, b) = (h.state().doc.draft(), &h.state().blocks.list[0].draft);
    for e in 11..30 {
        for p in 3..20 {
            assert_eq!(d.warp_up(e, p), b.warp_up((e - 11) % 8, (p - 3) % 8));
        }
    }
    drop(h);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_3d_view_opens_and_closes() {
    let mut h = harness();
    h.state_mut().ed.selection = Selection {
        warp: Some(4..20),
        weft: Some(2..30),
    };
    h.key_press(Key::Num4);
    h.run_steps(3);
    assert_eq!(h.state().places, [Place::Cloth]);
    h.get_by_label("Ends 5–20, picks 3–30");
    for label in [
        "Whole cloth, 56 × 56",
        "Back on the loom",
        "Hang",
        "Drape",
        "Small piece",
        "Your selection, 16 × 28",
        "Turn over",
        "Flat",
    ] {
        h.get_by_label(label).click();
        h.run_steps(3);
    }
    h.key_press(Key::Escape);
    h.run_steps(3);
    assert!(h.state().places.is_empty());
}

#[test]
fn a_drawn_huck_design_becomes_a_draft() {
    let mut h = harness();
    h.state_mut().visit(Place::Huck);
    h.run();
    h.get_by_label("Clear design").click();
    h.run();
    let before = h.state().huck.design.clone();
    let grid = h.get_by_label("Huck design").rect();
    click(&mut h, grid.center());
    assert_ne!(h.state().huck.design, before, "clicking draws");
    h.get_by_label("Heart").click();
    h.run();
    let want = h.state().huck.design.draft().unwrap();
    h.get_by_label("Use in this draft").click();
    h.run();
    assert!(h.state().places.is_empty());
    let d = h.state().doc.draft();
    for e in 0..56 {
        for p in 0..56 {
            assert_eq!(
                d.warp_up(e, p),
                want.warp_up(e % want.warp.len(), p % want.weft.len())
            );
        }
    }
}

#[test]
fn back_retraces_every_step() {
    let mut h = harness();
    h.state_mut().visit(Place::Library);
    h.state_mut().visit(Place::Huck);
    h.run();
    h.get_by_label("See in 3D").click();
    h.run_steps(3);
    assert_eq!(
        h.state().places,
        [Place::Library, Place::Huck, Place::Cloth]
    );
    h.get_by_label("Back to huck lace designer").click();
    h.run();
    h.get_by_label("Back to weave structures").click();
    h.run();
    h.get_by_label("Back to my draft").click();
    h.run();
    assert!(h.state().places.is_empty());
}

#[test]
fn the_start_screen_keeps_the_draft() {
    let mut h = harness();
    h.state_mut().started = true;
    h.state_mut().edit(|d| d.title = "Scarf".into());
    let before = h.state().doc.draft().clone();
    h.get_by_label("Start screen").click();
    h.run();
    assert!(h.state().home);
    h.get_by_label("Back to my draft (Scarf.wif, not saved yet)")
        .click();
    h.run();
    assert!(!h.state().home && h.state().doc.is_dirty());
    assert_eq!(*h.state().doc.draft(), before);
    assert!(h.state().doc.can_undo());
}

#[test]
fn a_drawn_huck_draft_is_not_lost_silently() {
    let mut h = harness();
    h.state_mut().visit(Place::Huck);
    h.run();
    h.get_by_label("Start a new draft").click();
    h.run();
    assert!(h.state().doc.is_dirty() && h.state().places.is_empty());
}

#[test]
fn a_smaller_weave_keeps_the_loom_and_renames_a_named_draft() {
    let mut h = harness();
    let find = |id| weftover_core::structures::find(id).unwrap();
    h.state_mut().apply_weave(find("huck-lace"), false);
    h.state_mut().edit(|d| d.title = "Huck lace".into());
    h.state_mut().apply_weave(find("plain"), false);
    let d = h.state().doc.draft();
    assert_eq!((d.shafts, d.treadles), (8, 8));
    assert_eq!(d.title, "Plain weave");
    h.state_mut().edit(|d| d.title = "Anna's scarf".into());
    h.state_mut().apply_weave(find("huck-lace"), false);
    assert_eq!(h.state().doc.draft().title, "Anna's scarf");
}

#[test]
fn everything_draws_small_and_with_the_largest_text() {
    for larger in [0, 3] {
        let mut h = harness();
        h.set_size(egui::vec2(1000.0, 640.0));
        h.state_mut().settings.larger = larger;
        let ctx = h.ctx.clone();
        h.state_mut().apply_theme(&ctx);
        h.state_mut().ed.selection = Selection {
            warp: Some(0..8),
            weft: Some(0..8),
        };
        h.run_steps(3);
        for place in [Place::Library, Place::Huck] {
            h.state_mut().visit(place);
            h.run_steps(3);
            assert!(h.query_by_label_contains("Back to").is_some());
            h.state_mut().back();
        }
    }
}

#[test]
fn the_3d_map_chooses_the_piece_shown() {
    let mut h = harness();
    let mut d = Draft::sample();
    weftover_core::ops::resize(&mut d, Axis::Warp, 300);
    weftover_core::ops::resize(&mut d, Axis::Weft, 200);
    h.state_mut().load(d, None);
    h.run();
    h.key_press(Key::Num4);
    h.run_steps(3);
    // Nothing selected: a medium piece from the middle, not the whole cloth.
    h.get_by_label("Ends 103–198, picks 53–148");
    let map = h.get_by_label("Map of the cloth").rect();
    // End 1 is on the right, so the left of the map is the last ends.
    press(&mut h, map.left_center() + egui::vec2(2.0, 0.0));
    h.run_steps(3);
    h.get_by_label("Ends 205–300, picks 53–148");
    h.get_by_label("Whole cloth, 300 × 200").click();
    h.run_steps(3);
    h.get_by_label("Ends 1–300, picks 1–200");
    // A click on the map goes back to looking closely.
    press(&mut h, map.right_top() + egui::vec2(-20.0, 4.0));
    h.run_steps(3);
    h.get_by_label("Ends 1–96, picks 1–96");
}

#[test]
fn the_tour_walks_through_every_step() {
    let mut h = harness();
    h.state_mut().home = true;
    h.run();
    h.get_by_label("Take the tour").click();
    h.run_steps(3);
    let steps = crate::tour::STEPS;
    for (i, step) in steps.iter().enumerate() {
        assert_eq!(h.state().tour.as_ref().map(|t| t.step), Some(i));
        assert_eq!(h.state().screen(), step.screen, "{}", step.title);
        h.get_by_label(step.title);
        if let Some(spot) = step.spot {
            let found = h
                .ctx
                .data(|d| d.get_temp::<egui::Rect>(egui::Id::unique(("tour-spot", spot))));
            assert!(found.is_some(), "{} points at nothing", step.title);
        }
        let next = if i + 1 == steps.len() {
            "Finish"
        } else {
            "Next"
        };
        h.get_by_label(next).click();
        h.run_steps(3);
    }
    assert!(h.state().tour.is_none());
    assert!(h.state().settings.toured);
}

#[test]
fn going_ahead_of_the_tour_moves_it_on() {
    let mut h = harness();
    h.state_mut().start_tour();
    let at = |title: &str| {
        crate::tour::STEPS
            .iter()
            .position(|s| s.title == title)
            .unwrap()
    };
    h.state_mut().enter_step(at("See it in 3D"));
    h.run();
    h.key_press(Key::Num4);
    h.run_steps(3);
    assert_eq!(
        h.state().tour.as_ref().unwrap().step,
        at("Choose what to see")
    );
    // Leaving the tour's screen offers the way back.
    h.key_press(Key::Escape);
    h.run_steps(3);
    h.get_by_label("Go to the 3D view").click();
    h.run_steps(3);
    assert_eq!(h.state().places, [Place::Cloth]);
    h.get_by_label("Stop the tour").click();
    h.run_steps(3);
    assert!(h.state().tour.is_none());
}

#[test]
fn tour_steps_set_up_what_they_show_and_notice_tries() {
    let mut h = harness();
    let at = |title: &str| {
        crate::tour::STEPS
            .iter()
            .position(|s| s.title == title)
            .unwrap()
    };
    h.state_mut().start_tour();
    h.state_mut().enter_step(at("Editing the threading"));
    h.run();
    assert!(h.query_by_label_contains("Well done").is_none());
    let p = find(&mut h, "Treadle 3, shaft 8");
    click(&mut h, p);
    h.get_by_label_contains("Well done");
    h.get_by_label("Next").click();
    h.run();
    h.get_by_label("Editing the treadling");
    assert!(h.query_by_label_contains("Well done").is_none());
    let p = find(&mut h, "Pick 3, treadle 2");
    click(&mut h, p);
    h.get_by_label_contains("Well done");
    for (title, tab) in [
        ("The Threads tab", Tab::Threads),
        ("The Color tab", Tab::Color),
        ("The Blocks tab", Tab::Blocks),
        ("The Details tab", Tab::Cloth),
    ] {
        h.state_mut().enter_step(at(title));
        h.run();
        assert!(h.state().tab == tab, "{title}");
        if tab == Tab::Color {
            // Painting the warp colors bar is what this step asks for.
            let before = h.state().doc.draft().warp[2].color;
            h.state_mut().ed.color = (before + 1) % 2;
            let p = find(&mut h, &format!("End 3, color {}", before + 1));
            click(&mut h, p);
            assert_ne!(h.state().doc.draft().warp[2].color, before);
            h.get_by_label_contains("Well done");
        }
    }
    // The map step zooms in until the draft is larger than the screen.
    h.get_by_label("Show all").click();
    h.run();
    h.state_mut().enter_step(at("The map"));
    h.run();
    let (e, _) = h.state().canvas.visible_test();
    assert!(e.len() < h.state().doc.draft().warp.len());
}

#[test]
fn the_library_filters_by_what_the_loom_can_do() {
    use crate::gallery::Limits;
    use weftover_core::structures::all;
    let limits = Limits {
        min_shafts: Some(4),
        max_shafts: Some(8),
        max_treadles: Some(10),
        max_float: Some(3),
    };
    let kept: Vec<_> = all().iter().filter(|s| limits.allow(s)).collect();
    assert!(!kept.is_empty() && kept.len() < all().len());
    for s in &kept {
        assert!((4..=8).contains(&s.shafts) && s.treadles() <= 10 && s.max_float <= 3);
    }
    let mut h = harness();
    h.state_mut().visit(Place::Library);
    h.run();
    for label in [
        "Shafts, at least",
        "Shafts, at most",
        "Treadles, at most",
        "Longest float, at most",
    ] {
        assert_eq!(
            h.get_all_by_label(label).count(),
            2,
            "{label}: words and choice"
        );
    }
    assert!(h.query_by_label("Draw huck lace").is_none());
}

#[test]
fn the_warp_worksheet_follows_the_numbers() {
    let mut h = harness();
    h.state_mut().tab = Tab::Cloth;
    h.run();
    h.get_by_label("Work out the warp length").scroll_to_me();
    h.run();
    h.get_by_label("Work out the warp length").click();
    h.run();
    assert_eq!(h.state().places, [Place::Warp]);
    // 200 + 10 + 15 = 225; +10% = 247.5; +10% = 272.25; +90 = 362.25.
    h.get_by_label("Wind each end 363 cm (3.63 m)");
    h.get_by_label("362.2 cm");
    h.state_mut().warp_plan.plan.pieces = 2;
    h.run();
    // 435 → 478.5 → 526.35 → 616.35
    h.get_by_label("Wind each end 617 cm (6.17 m)");
    h.get_by_label("Inches").click();
    h.run();
    h.get_by_label("Wind each end 243 in (6.8 yd)");
    h.state_mut().settings.inches = false;
    h.key_press(Key::Escape);
    h.run();
    assert!(h.state().places.is_empty());
}

/// The URL the last frame asked to open, if any.
fn opened(h: &Harness<'_, App>) -> Option<String> {
    h.output()
        .platform_output
        .commands
        .iter()
        .find_map(|c| match c {
            egui::OutputCommand::OpenUrl(o) => Some(o.url.clone()),
            _ => None,
        })
}

#[test]
fn start_screen_links_to_feedback_and_source() {
    let mut h = Harness::builder()
        .with_size(egui::vec2(1280.0, 860.0))
        .build_eframe(|cc| {
            crate::theme::install(&cc.egui_ctx);
            App::new(None, None)
        });
    h.run();
    h.get_by_label("Send feedback").click();
    h.run();
    assert!(matches!(h.state().dialog, Some(Dialog::Feedback)));
    h.get_by_label("Close").click();
    h.run();
    assert!(h.state().dialog.is_none());
    h.get_by_label("GitHub").click();
    h.step();
    assert_eq!(opened(&h).as_deref(), Some(crate::home::SOURCE));
    // The address is also written out, and is itself a mail link.
    h.get_by_label(crate::home::FEEDBACK).click();
    h.step();
    let mail = opened(&h).unwrap();
    assert!(mail.starts_with("mailto:hello@weftover.com"), "{mail}");
}

#[test]
fn editor_feedback_button_shows_the_address_as_a_mail_link() {
    let mut h = harness();
    h.get_by_label("Feedback").click();
    h.run();
    assert!(matches!(h.state().dialog, Some(Dialog::Feedback)));
    assert_eq!(opened(&h), None, "the button alone sends nothing");
    h.get_by_label(crate::home::FEEDBACK).click();
    h.step();
    let mail = opened(&h).unwrap();
    assert!(mail.starts_with("mailto:hello@weftover.com"), "{mail}");
    h.get_by_label("Close").click();
    h.run();
    assert!(h.state().dialog.is_none());
}

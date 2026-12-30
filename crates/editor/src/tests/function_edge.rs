//! The squares of the inputs and the outputs of the function, and the defaults outside of its frame (#1259; notation 2, 2.4 and 2.6):
//! the square is its terminal for every gesture, and the box of a default does there what it does on any terminal.

use super::*;
use crate::menu::Target;

/// `low` and `high` have a default, `reading` has none.
const LIMITS: &str = "labcraft 1

use core

fn main(reading: f64, low: f64 = 220.0, high: f64 = 240.0) -> (y: bool) {
    a = core.ge(reading, low)
    b = core.le(reading, high)
    y = core.and(a, b)
}
";

/// The terminal of the function of this caption, its square, and the box of its default.
fn of(drawn: &Drawing, caption: &str) -> (Pos2, Rect, Option<Rect>) {
    let port = drawn.ports.iter().find(|port| port.frame && port.placed.is_none() && port.caption == caption).expect("a terminal");
    (wiring::centre(port), fields::units(port.square.expect("a square")), port.constant.map(fields::units))
}

/// A click on any part of the square, outside of the frame too, selects the terminal, and no square of a structure.
#[test]
fn a_click_on_the_square_selects_the_terminal() {
    let drawn = drawing(LIMITS, &ViewState::default());
    for (caption, name) in [("reading", "input reading"), ("low", "input low"), ("y", "output y")] {
        let (_, square, _) = of(&drawn, caption);
        for across in [square.left() + 1.0, square.center().x, square.right() - 1.0] {
            let (ctx, mut canvas) = canvas_of(&drawn);
            let (_, intents) = click_with(&ctx, &mut canvas, Pos2::new(across, square.center().y), 1.0, egui::Modifiers::NONE, &Shown::default());
            assert!(intents.contains(&selecting(&[], &[], &[name])), "{caption} at {across}: {intents:?}");
            assert!(canvas.square_focus.is_none(), "{caption}");
        }
    }
}

/// A drag from the square draws a wire, with Alt it moves the terminal, and so does a drag of the box of its default, down by 48
/// to the place on the grid of 8 nearest there.
#[test]
fn a_drag_on_the_square_draws_a_wire_and_the_box_of_the_default_moves_the_terminal() {
    let drawn = drawing(LIMITS, &ViewState::default());
    let shown = Shown::default();
    // The last one, with nothing under it that would keep it 24 away.
    let (centre, square, default) = of(&drawn, "high");
    let (ctx, mut canvas) = canvas_of(&drawn);
    let from = Pos2::new(square.left() + 1.0, square.center().y);
    let intents = drag_with(&ctx, &mut canvas, (from, port_of(&drawn, "a.b", true)), 1.0, &shown);
    assert_eq!(intents, vec![wiring_of("high", "a.b", true)]);
    let y = ((centre.y + 48.0 - drawn.bodies[0].origin.1 as f32 / 100.0) / 8.0).round() as i64 * 8;
    for (from, held) in [(square.center(), egui::Modifiers::ALT), (default.unwrap().center(), egui::Modifiers::NONE)] {
        let (ctx, mut canvas) = canvas_of(&drawn);
        let intents = drag_holding(&ctx, &mut canvas, (from, from + Vec2::new(0.0, 48.0)), 1.0, held, &shown);
        assert_eq!(intents, vec![Intent::MoveTerminal { terminal: "input high".to_owned(), y }], "{held:?}");
    }
}

/// A double-click on the box of the default edits it there; the menu of the box is that of its terminal, with "Make required".
#[test]
fn the_box_of_the_default_is_edited_and_made_required_where_it_stands() {
    let drawn = drawing(LIMITS, &ViewState::default());
    let default = of(&drawn, "low").2.expect("a default");
    assert!(default.right() < drawn.bodies[0].frame.0 as f32 / 100.0, "outside of the frame");
    let (ctx, mut canvas) = canvas_of(&drawn);
    double_click(&ctx, &mut canvas, default.center(), 1.0);
    assert!(canvas.field.is_some(), "a field on the default");
    for at in [default.center(), of(&drawn, "low").1.center()] {
        let (target, menu) = menus::right_clicked(&drawn, at);
        assert!(matches!(target, Target::Terminal(_)), "{target:?}");
        let required = menu.iter().flatten().find(|line| line.entry == crate::menu::Entry::MakeRequired).expect("Make required");
        assert!(required.why.is_none(), "{required:?}");
    }
}

/// All that stands outside is the default: a click on its box, its line or its terminal selects the input, a second one starts no wire,
/// a double-click edits it, a right-click opens the menu of the input. So does the `?` of an input without a default, whose field opens
/// empty and whose "Make required" is greyed.
#[test]
fn what_stands_outside_is_the_default_for_every_gesture() {
    let drawn = drawing(LIMITS, &ViewState::default());
    let edge = drawn.bodies[0].frame.0 as f32 / 100.0;
    for (caption, name, text) in [("low", "input low", "220.0"), ("reading", "input reading", "")] {
        let (_, square, default) = of(&drawn, caption);
        let default = default.expect("a box outside");
        // Its box, its line, its terminal, 8 from the edge.
        for across in [default.center().x, default.right() + 4.0, edge - 8.0] {
            let at = Pos2::new(across, square.center().y);
            let (ctx, mut canvas) = canvas_of(&drawn);
            let (_, intents) = click_with(&ctx, &mut canvas, at, 1.0, egui::Modifiers::NONE, &Shown::default());
            let selected = selecting(&[], &[], &[name]);
            assert!(intents.contains(&selected), "{caption} at {across}: {intents:?}");
            click_with(&ctx, &mut canvas, at, 5.0, egui::Modifiers::NONE, &showing(&selected));
            assert!(canvas.wiring.is_none(), "{caption} at {across}");
            let (ctx, mut canvas) = canvas_of(&drawn);
            double_click(&ctx, &mut canvas, at, 1.0);
            assert_eq!(canvas.field.as_ref().map(|field| field.text.as_str()), Some(text), "{caption} at {across}");
            // Shift adds the input to the selection.
            let (ctx, mut canvas) = canvas_of(&drawn);
            let with_y = showing(&selecting(&[], &[], &["output y"]));
            let (_, intents) = click_with(&ctx, &mut canvas, at, 1.0, egui::Modifiers::SHIFT, &with_y);
            let Some(Intent::Select(both)) = intents.last() else { panic!("{caption} at {across}: {intents:?}") };
            assert_eq!(both.terminals.len(), 2, "{caption} at {across}: {both:?}");
            // A drag, with Alt too, moves the terminal.
            for held in [egui::Modifiers::NONE, egui::Modifiers::ALT] {
                let (ctx, mut canvas) = canvas_of(&drawn);
                let intents = drag_holding(&ctx, &mut canvas, (at, at + Vec2::new(0.0, 160.0)), 1.0, held, &Shown::default());
                let moved = matches!(intents.as_slice(), [Intent::MoveTerminal { terminal, .. }] if terminal == name);
                assert!(moved, "{caption} at {across}, {held:?}: {intents:?}");
            }
            // A wire drawn back from an input of a node ends there, as on the square.
            let (ctx, mut canvas) = canvas_of(&drawn);
            let intents = drag_with(&ctx, &mut canvas, (port_of(&drawn, "b.b", true), at), 1.0, &Shown::default());
            assert!(matches!(intents.as_slice(), [Intent::Wire { from, .. }] if from == caption), "{caption} at {across}: {intents:?}");
            let (target, menu) = menus::right_clicked(&drawn, at);
            assert!(matches!(target, Target::Terminal(_)), "{target:?}");
            let required = menu.iter().flatten().find(|line| line.entry == crate::menu::Entry::MakeRequired).expect("Make required");
            assert_eq!(required.why.is_some(), text.is_empty(), "{caption}: {required:?}");
        }
    }
}

/// The pin of a terminal that the file places stands outside, 4 past its square, or past what stands there.
#[test]
fn the_pin_stands_past_what_is_outside() {
    let drawn =
        drawing(&format!("{LIMITS}\nlayout {{\n    input reading at 40\n    input low at 200\n    output y at 80\n}}\n"), &ViewState::default());
    let pin = |caption: &str| {
        let at = drawn.ports.iter().position(|port| port.frame && port.placed.is_none() && port.caption == caption).unwrap();
        crate::pins::terminal_area(&drawn, at).expect("a pin")
    };
    assert_eq!(pin("reading").right(), of(&drawn, "reading").2.unwrap().left() - 4.0);
    assert_eq!(pin("low").right(), of(&drawn, "low").2.unwrap().left() - 4.0);
    assert_eq!(pin("y").left(), of(&drawn, "y").1.right() + 4.0);
}

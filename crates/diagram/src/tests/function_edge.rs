//! What crosses the edge of the function (notation 2, #1259): a full square on the edge for each input and each output, its terminal
//! inside, and outside what stands there alone, the default of an input. The lengths are worked out by hand from the notation: a square
//! of 12, half of it on each side; a terminal of 6 whose centre is 8 from the edge, so that a number reaches 11; 8 from there to
//! the box of the default.

use super::{drawing_of, drawing_that_says};
use crate::{Drawing, Port, Shape, extent};

/// A required input, a number, a text, an array and an element parameter, an `err` with `none`, and two outputs. No input stands
/// between two others in the graph: they are 24 apart, as near as two terminals can be.
const EDGE: &str = "labcraft 1

use core

fn main(reading: f64[V], low: f64[V] = 220.0 V, high: f64[V] = 240.0 V, label: string = \"UUT 1\", all: [f64] = [1.0, 2.0], stop: element bool, err: error = none) -> (low_enough: bool, high_enough: bool, name: string, every: [f64], err: error) {
    low_enough = core.ge(reading, low)
    high_enough = core.le(reading, high)
    name = label
    every = all
    err = err
}
";

/// The terminal of the function of this caption: an input gives its value inside, an output reads it.
fn terminal<'d>(drawing: &'d Drawing, caption: &str, output: bool) -> &'d Port {
    let found = |port: &&Port| port.frame && port.placed.is_none() && port.caption == caption && port.input == output;
    drawing.ports.iter().find(found).unwrap_or_else(|| panic!("no terminal {caption}"))
}

/// What the edge of the function draws at the height of `port` and outside of the frame: how far it goes on that side, from the edge.
fn reach_outside(drawing: &Drawing, port: &Port) -> i64 {
    let (left, _, width, _) = drawing.bodies[0].frame;
    let shapes = drawing.groups.iter().filter(|group| group.terminals.is_some() && group.placed.is_none()).flat_map(|group| &group.shapes);
    let here = shapes.map(extent).filter(|&(_, top, _, bottom)| top <= port.y && port.y <= bottom);
    here.map(|(from, _, to, _)| if port.input { to - left - width } else { left - from }).max().unwrap_or(0)
}

#[test]
fn an_input_and_an_output_have_a_full_square_on_the_edge_and_their_terminal_inside() {
    let drawing = drawing_of(EDGE);
    let (left, _, width, _) = drawing.bodies[0].frame;
    for (caption, output) in
        [("reading", false), ("low", false), ("label", false), ("all", false), ("err", false), ("low_enough", true), ("name", true), ("err", true)]
    {
        let port = terminal(&drawing, caption, output);
        let (edge, inside) = if output { (left + width, -800) } else { (left, 800) };
        assert_eq!(port.x, edge + inside, "{caption}");
        let square = port.square.unwrap_or_else(|| panic!("{caption} has no square"));
        assert_eq!(square, (edge - 600, port.y - 600, 1200, 1200), "{caption}");
        // Full: filled, with no outline.
        let full = drawing.groups.iter().flat_map(|group| &group.shapes).any(|shape| {
            matches!(shape, Shape::Rect { x, y, width: 1200, height: 1200, paint, .. }
                if (*x, *y) == (square.0, square.1) && paint.fill.is_some() && paint.stroke.is_none())
        });
        assert!(full, "{caption}");
    }
}

/// Where nothing stands outside, no terminal does: the square alone goes past the edge, by 6. A default stands left of a terminal,
/// 8 + 3 + 8 from the edge, then its box, and so does the `?` of an input that has none.
#[test]
fn a_default_or_its_question_mark_has_a_terminal_outside() {
    let drawing = drawing_of(EDGE);
    for (caption, output) in [("low_enough", true), ("name", true), ("err", true)] {
        let port = terminal(&drawing, caption, output);
        assert_eq!((reach_outside(&drawing, port), port.constant), (600, None), "{caption}");
    }
    let left = drawing.bodies[0].frame.0;
    for caption in ["reading", "low", "high", "label", "all", "err"] {
        assert_eq!(terminal(&drawing, caption, false).required, caption == "reading", "{caption}");
        let (x, y, width, height) = terminal(&drawing, caption, false).constant.unwrap_or_else(|| panic!("{caption} has a default"));
        assert_eq!(x + width, left - 800 - 300 - 800, "{caption}");
        assert_eq!(y + height / 2, terminal(&drawing, caption, false).y, "{caption}");
    }
}

/// An element parameter keeps its mark on the edge (notation 3.1): it crosses nothing.
#[test]
fn an_element_parameter_keeps_its_mark_on_the_edge() {
    let drawing = drawing_of(EDGE);
    let stop = terminal(&drawing, "stop", false);
    assert_eq!((stop.x, stop.square, stop.constant), (drawing.bodies[0].frame.0, None, None));
}

/// The texts and the outlines outside of the frame: the `?` of an input without a default in grey, its outline whole, and that of a
/// default left to write (`= ?`), an error, in the colour of errors, dashed.
#[test]
fn no_default_is_grey_and_a_hole_is_an_error() {
    for (default, codes, ink, dashed) in [("", &[][..], "ink.muted", false), (" = ?", &["LC2101", "LC3017"][..], "mark.invalid", true)] {
        let text = format!("labcraft 1\n\nuse core\n\nfn main(x: f64{default}) -> (y: f64) {{\n    y = core.neg(x)\n}}\n");
        let drawing = drawing_that_says(&[("main.lcf", &text)], codes);
        let edge = drawing.groups.iter().find(|group| group.terminals.is_some()).unwrap();
        let area = terminal(&drawing, "x", false).constant.unwrap();
        let marks: Vec<_> = texts(&edge.shapes).into_iter().filter(|(text, ..)| text == "?").map(|(_, token, _)| token).collect();
        assert_eq!(marks, [ink], "{default}");
        let outline = edge.shapes.iter().find_map(|shape| match shape {
            Shape::Rect { x, y, width, height, paint, .. } if (*x, *y, *width, *height) == area => Some(paint.clone()),
            _ => None,
        });
        assert_eq!(outline.map(|paint| paint.dashed), Some(dashed), "{default}");
    }
}

/// A variadic input takes no default and a call may give it no value (spec 5.4): nothing stands outside.
#[test]
fn a_variadic_input_has_nothing_outside() {
    let text = "labcraft 1\n\nuse core\n\nfn main(x: f64, others: f64...) -> (y: f64, all: [f64]) {\n    y = core.neg(x)\n    all = others\n}\n";
    let drawing = drawing_of(text);
    let others = terminal(&drawing, "others", false);
    assert_eq!((reach_outside(&drawing, others), others.constant, others.required), (600, None, false));
}

/// A `?` as the default of an input stands outside as a value does.
#[test]
fn a_hole_stands_outside() {
    let text = "labcraft 1\n\nuse core\n\nfn main(x: f64 = ?) -> (y: f64) {\n    y = core.neg(x)\n}\n";
    let drawing = drawing_that_says(&[("main.lcf", text)], &["LC2101", "LC3017"]);
    let (x, _, width, _) = terminal(&drawing, "x", false).constant.unwrap();
    assert_eq!(x + width, drawing.bodies[0].frame.0 - 1900);
}

/// Nothing outside covers another thing there, and all of it is in the image, 16 from its left side at least, the frame on the grid of
/// 8, whatever the length of a default; no output, no input and neither are drawn too.
#[test]
fn what_stands_outside_is_apart_and_in_the_image() {
    let long = EDGE.replace("\"UUT 1\"", "\"MEASURE:VOLTAGE:DC 10, 0.00001\"");
    let no_input = "labcraft 1\n\nuse core\n\nfn main() -> (y: f64) {\n    y = core.add(1.0, 2.0)\n}\n";
    let no_output = "labcraft 1\n\nuse time\n\nfn main(wait: duration = 500 ms, xs: [f64] = [1.0, 2.0]) -> () {\n    e1 = time.wait(wait)\n}\n";
    // The `err` of that wait goes nowhere, `LC4101`.
    for (text, codes) in [(EDGE, &[][..]), (&long, &[]), (no_input, &[]), (no_output, &["LC4101"])] {
        let drawing = drawing_that_says(&[("main.lcf", text)], codes);
        let frame = drawing.bodies[0].frame;
        assert_eq!(frame.0 % 800, 0, "{text}");
        let mut boxes: Vec<_> = drawing.ports.iter().filter(|port| port.placed.is_none()).filter_map(|port| port.constant).collect();
        boxes.sort_unstable_by_key(|area| area.1);
        assert!(boxes.windows(2).all(|pair| pair[0].1 + pair[0].3 < pair[1].1), "{boxes:?}");
        for shape in drawing.groups.iter().flat_map(|group| &group.shapes) {
            let (left, _, right, _) = extent(shape);
            assert!(left >= 1600 - 100 && right <= drawing.width - 1600 + 100, "{shape:?} in {}", drawing.width);
        }
    }
}

/// `input low at 200` (spec 11) puts the terminal at that height from the origin of the frame, its square and its default with it.
#[test]
fn a_terminal_that_the_file_places_takes_its_square_and_its_default_there() {
    let drawing = drawing_of(&format!("{EDGE}\nlayout {{\n    input low at 200\n}}\n"));
    let low = terminal(&drawing, "low", false);
    let there = drawing.bodies[0].origin.1 + 20_000;
    assert!(low.fixed);
    assert_eq!(low.y, there);
    let middle = |(_, y, _, height): (i64, i64, i64, i64)| y + height / 2;
    assert_eq!((low.square.map(middle), low.constant.map(middle)), (Some(there), Some(there)));
}

/// A node that the file places keeps its place from the corner of the frame, whatever stands outside.
#[test]
fn a_default_moves_no_node_in_the_frame() {
    let at = |default: &str| {
        let text = format!(
            "labcraft 1\n\nuse core\n\nfn main(x: f64{default}) -> (y: f64) {{\n    y = core.neg(x)\n}}\n\nlayout {{\n    node y at (120, 80)\n}}\n"
        );
        drawing_of(&text).in_frame(0)
    };
    assert_eq!(at(""), Some((12_000, 8_000)));
    assert_eq!(at(" = 123456.789"), Some((12_000, 8_000)));
}

/// The values of a run of [`RUN`] with these values of `low` and `spare`, over its drawing.
fn run(drawing: &Drawing, low: &str, spare: &str) -> crate::Overlay {
    run_with(drawing, &[("x", "f64[V]", "\"230.0 V\""), ("low", "f64[V]", low), ("spare", "f64", spare)])
}

/// The values of a run that gives `y`, with these inputs, each a name, a type and a value.
fn run_with(drawing: &Drawing, inputs: &[(&str, &str, &str)]) -> crate::Overlay {
    let input = |(name, ty, value): &(&str, &str, &str)| format!("{{\"name\":\"{name}\",\"type\":\"{ty}\",\"value\":{value}}}");
    let inputs = inputs.iter().map(input).collect::<Vec<_>>().join(",");
    let trace = format!(
        "{{\"schema\":\"labcraft-trace/1\",\"run\":\"r1\",\"function\":\"main\",\"mode\":\"deterministic\",\"files\":[]}}\n\
         {{\"seq\":1,\"t_ms\":0.0,\"event\":\"call\",\"frame\":0,\"function\":\"main\",\"in\":[{inputs}],\"types\":{{\"y\":\"bool\"}}}}\n\
         {{\"seq\":2,\"t_ms\":0.0,\"event\":\"ran\",\"frame\":0,\"node\":\"y\",\"out\":{{\"y\":true}}}}\n\
         {{\"seq\":3,\"t_ms\":0.0,\"event\":\"end\",\"status\":\"ok\"}}\n"
    );
    let mut reader = labcraft_trace::Reader::new(crate::expected(drawing), labcraft_trace::ReadLimits::default());
    reader.feed(trace.as_bytes());
    crate::values(drawing, &reader.finish(), &crate::Judged::default(), &crate::Choice::default())
}

const RUN: &str =
    "labcraft 1\n\nuse core\n\nfn main(x: f64[V], low: f64[V] = 220.0 V, spare: f64 = 1.5) -> (y: bool) {\n    y = core.ge(x, low)\n}\n";

/// A text, its colour, and where it is.
type Written = (String, &'static str, (i64, i64, i64, i64));

/// The texts of these shapes.
fn texts(shapes: &[Shape]) -> Vec<Written> {
    let text = |shape: &Shape| match shape {
        Shape::Text { runs, .. } => {
            Some((runs.iter().map(|run| run.text.as_str()).collect(), runs.first().map_or("", |run| run.token), extent(shape)))
        }
        _ => None,
    };
    shapes.iter().filter_map(text).collect()
}

/// Notation 6.1: with the values of a run, the default stays outside, in grey when the run was given another value, and the value of the
/// input is above its wire, inside; `0.22 kV` is the default, written another way. An input that nothing reads has its value after its name.
#[test]
fn the_default_stays_with_the_values_of_a_run_and_is_grey_when_another_was_given() {
    let drawing = drawing_of(RUN);
    let left = drawing.bodies[0].frame.0;
    for (low, spare, grey) in [
        ("\"220.0 V\"", "1.5", &[][..]),
        ("\"0.22 kV\"", "1.5", &[][..]),
        ("\"210.0 V\"", "1.5", &["220.0 V"][..]),
        ("\"210.0 V\"", "2.5", &["220.0 V", "1.5"][..]),
    ] {
        let overlay = run(&drawing, low, spare);
        let under: Vec<_> = overlay.under.iter().flat_map(|layer| texts(&layer.shapes)).collect();
        assert_eq!(under.iter().map(|(text, ..)| text.as_str()).collect::<Vec<_>>(), grey, "{low}, {spare}");
        assert!(under.iter().all(|&(_, token, (from, _, to, _))| token == "ink.muted" && from < left && to < left), "{under:?}");
        let above = |caption: &str| terminal(&drawing, caption, false).y;
        for bubble in &overlay.bubbles {
            for (text, _, (from, _, _, bottom)) in texts(&bubble.layer.shapes) {
                assert!(from > left, "{text}");
                if text == "210.0 V" {
                    assert!(bottom <= above("low"), "above its wire: {bottom}");
                }
            }
        }
        let shown = |value: &str| overlay.bubbles.iter().flat_map(|bubble| texts(&bubble.layer.shapes)).any(|(text, ..)| text == value);
        assert!(shown(spare), "{spare} after the name of `spare`");
    }
}

/// Notation 6.1: a value that the trace gives a part of, here the 16 first of 65 elements (commands.md 5), does not say whether the
/// default was used, so nothing is grey; two elements, given whole, do.
#[test]
fn the_part_of_a_value_that_a_trace_gives_leaves_its_default_as_it_is() {
    let all = |values: &[&str]| format!("[{}]", values.join(", "));
    let head = format!("{{\"$len\":65,\"$head\":{}}}", all(&["0.0"; 16]));
    for (default, given, grey) in
        [(all(&["0"; 65]), head, false), (all(&["0"; 2]), all(&["0.0"; 2]), false), (all(&["0"; 2]), all(&["1.0"; 2]), true)]
    {
        let text = format!("labcraft 1\n\nuse core\n\nfn main(x: f64, all: [f64] = {default}) -> (y: bool) {{\n    y = core.ge(x, 1.0)\n}}\n");
        let overlay = run_with(&drawing_of(&text), &[("x", "f64", "2.0"), ("all", "[f64]", &given)]);
        let under: Vec<_> = overlay.under.iter().flat_map(|layer| texts(&layer.shapes)).collect();
        assert_eq!(!under.is_empty(), grey, "{given}: {under:?}");
    }
}

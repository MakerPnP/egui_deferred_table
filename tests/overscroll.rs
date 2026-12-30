mod common;

use common::{ROW_COUNT, TableState, WINDOW_HEIGHT, cell_position, is_shown, table_harness};
use egui::{Event, Modifiers, MouseWheelSource, MouseWheelUnit, TouchPhase, Vec2, pos2, vec2};
use egui_kittest::Harness;

fn trackpad_event(harness: &mut Harness<'_, TableState>, phase: TouchPhase, delta: Vec2) {
    harness.event(Event::MouseWheel {
        unit: MouseWheelUnit::Point,
        delta,
        phase,
        modifiers: Modifiers::NONE,
        source: MouseWheelSource::Trackpad,
    });
    harness.step();
}

/// Scrolls with a trackpad, which egui lets scroll past the table's edges, and checks that the cell given is shown past
/// where it's shown at rest, by moving in the scroll's direction, and is back there afterwards.
fn assert_overscrolls(harness: &mut Harness<'_, TableState>, row: usize, delta: Vec2) {
    // given
    let at_rest = cell_position(harness, row, 0);
    harness.event(Event::PointerMoved(pos2(75.0, 150.0)));
    harness.step();

    // when
    trackpad_event(harness, TouchPhase::Start, Vec2::ZERO);
    for _ in 0..5 {
        trackpad_event(harness, TouchPhase::Move, delta);
    }

    // then
    let moved = cell_position(harness, row, 0) - at_rest;
    assert!(
        moved.dot(delta) > 0.0,
        "the table wasn't scrolled past its edge, the cell moved by {:?}",
        moved
    );

    // and when
    trackpad_event(harness, TouchPhase::End, Vec2::ZERO);
    harness.run_steps(120);

    // then
    let moved = cell_position(harness, row, 0) - at_rest;
    assert!(moved.length() < 1.0, "the cell is still off by {:?}", moved);
}

/// The scroll offset is negative while the table is scrolled past its top, which used to panic, as no row was found at
/// the offset.
#[test]
fn a_table_can_be_scrolled_past_its_top() {
    let mut harness = table_harness(TableState::default());

    assert_overscrolls(&mut harness, 0, vec2(0.0, 20.0));
}

/// As for the top, but for columns.
#[test]
fn a_table_can_be_scrolled_past_its_left() {
    let mut harness = table_harness(TableState::default());
    // narrower than the columns, so the table can be scrolled horizontally.
    harness.set_size(vec2(150.0, WINDOW_HEIGHT));
    harness.run();

    assert_overscrolls(&mut harness, 0, vec2(20.0, 0.0));
}

#[test]
fn a_table_can_be_scrolled_past_its_bottom() {
    let mut harness = table_harness(TableState::default());
    harness.state_mut().scroll_to_row = Some((ROW_COUNT - 1, None));
    harness.run();
    assert!(is_shown(&harness, ROW_COUNT - 1));

    assert_overscrolls(&mut harness, ROW_COUNT - 1, vec2(0.0, -20.0));
}

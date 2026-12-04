//! Tests for the `prompt_hint` editor option (pi-rs UX, matching the patched reference
//! editor): a "❯ " hint marks only the very first editor line. Continuation, wrapped and
//! scrolled lines show no hint. Layout and click mapping account for the hint.

mod common;

use std::sync::Arc;

use common::{Harness, chalk};
use pi_tui::components::editor::{Editor, EditorOptions};
use pi_tui::tui::{Component, MouseButton, MouseEvent, MouseEventType};

fn build(h: &Harness, prompt_hint: bool) -> Arc<Editor> {
    Editor::new(&h.tui, chalk::editor_theme(), EditorOptions { prompt_hint: Some(prompt_hint), ..EditorOptions::default() })
}

/// The editor's content lines, without borders, cursor markers or padding.
fn content(editor: &Editor, width: usize) -> Vec<String> {
    let lines = editor.render(width);
    lines[1..lines.len() - 1].iter().map(|l| plain(l)).collect()
}

/// Drop ANSI/OSC sequences (colors, fake-cursor markers) and trailing padding.
fn plain(line: &str) -> String {
    let mut out = String::new();
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            let Some(&next) = chars.peek() else { break };
            if next == '[' {
                chars.next();
                while let Some(&x) = chars.peek()
                    && !(('@'..='~').contains(&x))
                {
                    chars.next();
                }
            } else if next == '_' {
                chars.next();
                while let Some(x) = chars.next()
                    && x != '\x07'
                {}
            }
            continue;
        }
        out.push(c);
    }
    out.trim_end().to_string()
}

fn click(x: i64, y: i64, width: i64) -> MouseEvent {
    MouseEvent {
        kind: MouseEventType::Click,
        button: MouseButton::Left,
        x,
        y,
        screen_x: x,
        screen_y: y,
        width,
        height: 10,
        shift: false,
        alt: false,
        ctrl: false,
        wheel_delta: None,
        click_count: Some(1),
    }
}

#[test]
fn hint_marks_only_the_first_editor_line() {
    let h = Harness::new(40, 10);
    let editor = build(&h, true);
    editor.set_text("hello\nworld");
    let lines = content(&editor, 40);
    assert_eq!(lines[0], "❯ hello", "first line carries the hint");
    assert!(lines[1].starts_with("world"), "continuation line stays left-aligned: {:?}", lines[1]);
    assert_eq!(lines.iter().filter(|l| l.contains('❯')).count(), 1, "only one hint");
}

#[test]
fn wrapped_continuation_lines_have_no_hint() {
    let h = Harness::new(20, 10);
    let editor = build(&h, true);
    editor.set_text("aaaaaaaaaaaaaaaaaaaaaaaa"); // wraps at layout_width = 20 - 1 - 2
    let lines = content(&editor, 20);
    assert!(lines[0].starts_with("❯ "), "first visual line carries the hint: {:?}", lines[0]);
    assert_eq!(lines.iter().filter(|l| l.contains('❯')).count(), 1, "wrapped remainder carries no hint: {lines:?}");
}

#[test]
fn no_hint_when_scrolled_past_the_first_line() {
    let h = Harness::new(40, 12);
    let editor = build(&h, true);
    editor.set_text("l1\nl2\nl3\nl4\nl5\nl6\nl7\nl8");
    let lines = content(&editor, 40);
    assert!(!lines.iter().any(|l| l.contains('❯')), "scrolled view shows no hint: {lines:?}");
    assert!(lines.iter().any(|l| l.contains("l8")), "view follows the cursor");
}

#[test]
fn click_mapping_accounts_for_the_hint_on_the_first_line_only() {
    let h = Harness::new(40, 10);
    let editor = build(&h, true);
    editor.set_text("hello\nworld");
    editor.render(40); // establishes the click regions
    // First line: "❯ hello" starts at column 0; the hint occupies columns 0..1.
    editor.handle_mouse(&click(4, 1, 40));
    assert_eq!(editor.get_cursor(), (0, 2), "first-line click subtracts the hint width");
    editor.handle_input("X");
    assert_eq!(editor.get_text(), "heXllo\nworld");

    // Second line has no hint, so the click maps without the offset.
    editor.handle_mouse(&click(1, 2, 40));
    assert_eq!(editor.get_cursor(), (1, 1), "continuation click has no hint offset");
    editor.handle_input("Y");
    assert_eq!(editor.get_text(), "heXllo\nwYorld");
}

#[test]
fn default_options_keep_the_reference_layout() {
    let h = Harness::new(40, 10);
    let plain = Editor::new(&h.tui, chalk::editor_theme(), EditorOptions::default());
    plain.set_text("hello");
    assert_eq!(content(&plain, 40)[0], "hello");
    let explicit_off = build(&h, false);
    explicit_off.set_text("hello");
    assert_eq!(content(&explicit_off, 40)[0], "hello");
}

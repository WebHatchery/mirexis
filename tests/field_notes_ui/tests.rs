use super::*;

#[test]
fn launcher_stays_inside_the_operations_panel() {
    let panel = Rect::new(862.0, 74.0, 408.0, 608.0);
    let launcher = launcher_bounds();

    assert!(launcher.x >= panel.x);
    assert!(launcher.right() <= panel.right());
    assert!(launcher.y >= panel.y);
    assert!(launcher.bottom() <= panel.bottom());
    assert!(launcher.y >= 116.0);
    assert!(launcher.bottom() <= 166.0);
}

#[test]
fn note_window_keeps_the_selected_note_visible() {
    assert_eq!(note_window_start(0, 20), 0);
    assert_eq!(note_window_start(4, 20), 0);
    assert_eq!(note_window_start(5, 20), 1);
    assert_eq!(note_window_start(19, 20), 15);
    assert_eq!(note_window_start(3, 4), 0);
    assert!(note_row_bounds(NOTE_ROWS - 1).bottom() < 522.0);
}

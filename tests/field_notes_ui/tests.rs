use super::*;

#[test]
fn note_window_keeps_the_selected_note_visible() {
    assert_eq!(note_window_start(0, 20), 0);
    assert_eq!(note_window_start(4, 20), 0);
    assert_eq!(note_window_start(5, 20), 1);
    assert_eq!(note_window_start(19, 20), 15);
    assert_eq!(note_window_start(3, 4), 0);
    assert!(note_row_bounds(NOTE_ROWS - 1).bottom() < 522.0);
}

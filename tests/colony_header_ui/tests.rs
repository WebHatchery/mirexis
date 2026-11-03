use super::*;

#[test]
fn utility_chip_sits_in_the_top_right_corner() {
    let utility = utility_bounds();
    assert!(utility.x >= 1150.0);
    assert!(utility.right() <= LOGICAL_WIDTH);
    assert!(utility.y >= 0.0 && utility.bottom() <= 50.0);
}

#[test]
fn operations_close_chip_sits_inside_the_drawer_header() {
    let drawer_header = Rect::new(862.0, 74.0, 408.0, 42.0);
    let close = operations_bounds();
    assert!(close.x >= drawer_header.x && close.right() <= drawer_header.right());
    assert!(close.y >= drawer_header.y && close.bottom() <= drawer_header.bottom());
    assert!(!close.overlaps(&utility_bounds()));
}

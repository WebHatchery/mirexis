use super::*;

#[test]
fn utility_control_is_visible_inside_the_colony_header() {
    let header = Rect::new(10.0, 10.0, LOGICAL_WIDTH - 20.0, 52.0);
    let utility = utility_bounds();
    assert!(utility.x >= header.x);
    assert!(utility.right() <= header.right());
    assert!(utility.y >= header.y);
    assert!(utility.bottom() <= header.bottom());
    assert!(
        utility.x >= 1150.0,
        "utility control overlaps campaign identity"
    );
}

#[test]
fn operations_control_is_separate_from_utilities() {
    let operations = operations_bounds();
    let utility = utility_bounds();
    assert!(operations.right() + 100.0 <= utility.x);
    assert!(operations.y >= 10.0 && operations.bottom() <= 62.0);
}

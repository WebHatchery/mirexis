//! Commons station label for the shared-meal preparation action.

pub fn commons_button_label(
    already_hosted: bool,
    ready_squad_count: usize,
    food: i32,
    food_cost: i32,
) -> String {
    if already_hosted {
        "MEAL // HOSTED".to_owned()
    } else if ready_squad_count < 2 {
        "MEAL // NEED 2 READY".to_owned()
    } else if food < food_cost {
        format!("MEAL // NEED {} FOOD", food_cost)
    } else {
        format!("HOST MEAL // {} FOOD", food_cost)
    }
}

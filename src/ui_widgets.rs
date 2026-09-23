//! Reusable Mirexis tactical labels and buttons.

use crate::state::{BattleEvent, UnitState};
use crate::tactical::StatusKind;
use macroquad::prelude::*;
use macroquad_toolkit::prelude::{
    dark, draw_chamfered_surface, draw_text_centered_in_box_ex, ChamferedSurfaceStyle, TextStyle,
};
use macroquad_toolkit::ui::RectExt;

pub fn event_summary(event: &BattleEvent) -> String {
    match event {
        BattleEvent::UnitMoved { unit_id, cost, .. } => {
            format!("{} moved · {} AP", display_identifier(unit_id), cost)
        }
        BattleEvent::AttackRolled {
            roll, hit_chance, ..
        } => {
            let outcome = if roll <= hit_chance { "HIT" } else { "MISS" };
            format!(
                "Attack {} · roll {} · {}% target",
                outcome, roll, hit_chance
            )
        }
        BattleEvent::DamageApplied {
            amount, remaining, ..
        } => format!("{} damage · {} vitality remains", amount, remaining),
        BattleEvent::UnitIncapacitated { unit_id } => {
            format!("{} incapacitated", display_identifier(unit_id))
        }
        BattleEvent::ObjectiveSecured { .. } => "Mission objective secured".to_owned(),
        BattleEvent::ObjectiveDamaged { amount, remaining } => {
            format!(
                "Field asset took {} damage · {} integrity",
                amount, remaining
            )
        }
        BattleEvent::ObjectiveDestroyed => "Field asset destroyed".to_owned(),
        BattleEvent::ExtractionCompleted { unit_id } => {
            format!("{} reached extraction", display_identifier(unit_id))
        }
        BattleEvent::MutationActivated { gift, .. } => gift.clone(),
        BattleEvent::ClassActionActivated { action, .. } => action.clone(),
        BattleEvent::SkillActivated { skill_id, .. } => {
            format!("{} technique activated", display_identifier(skill_id))
        }
        BattleEvent::EquipmentUsed {
            equipment_id,
            target_id,
            ..
        } => format!(
            "{} used on {}",
            display_identifier(equipment_id),
            display_identifier(target_id)
        ),
        BattleEvent::CoverDamaged {
            amount, remaining, ..
        } => format!("Cover took {} damage · {} integrity", amount, remaining),
        BattleEvent::CoverDestroyed { .. } => "Cover destroyed · route opened".to_owned(),
        BattleEvent::OverwatchSet { unit_id } => {
            format!("{} entered overwatch", display_identifier(unit_id))
        }
        BattleEvent::ReactionTriggered {
            attacker_id,
            target_id,
        } => format!(
            "{} reacted to {}",
            display_identifier(attacker_id),
            display_identifier(target_id)
        ),
        BattleEvent::HazardTriggered { unit_id, kind } => {
            format!("{} crossed {}", display_identifier(unit_id), kind.label())
        }
        BattleEvent::HazardConverted { unit_id, kind, .. } => {
            format!(
                "{} converted {} into a neutral field",
                display_identifier(unit_id),
                kind.label()
            )
        }
        BattleEvent::EnemyAbilityActivated { unit_id, ability } => {
            format!("{} used {}", display_identifier(unit_id), ability)
        }
        BattleEvent::StatusApplied { status, .. } => format!("{:?} status applied", status),
        BattleEvent::ReinforcementsArrived { count, .. } => {
            format!("{} hostile reinforcements arrived", count)
        }
        BattleEvent::UnitHealed {
            amount, remaining, ..
        } => format!("{} vitality restored · {} remains", amount, remaining),
        BattleEvent::PhaseStarted { phase, round } => {
            format!("{:?} phase · round {}", phase, round)
        }
        BattleEvent::BattleEnded { outcome } => format!("Operation {:?}", outcome),
    }
}

pub fn display_identifier(identifier: &str) -> String {
    identifier
        .split('_')
        .filter(|word| !word.is_empty())
        .map(|word| {
            let mut chars = word.chars();
            let Some(first) = chars.next() else {
                return String::new();
            };
            format!("{}{}", first.to_uppercase(), chars.as_str().to_lowercase())
        })
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn action_status(unit: &UnitState) -> String {
    if unit.overwatching {
        return "OVERWATCH ARMED · REACTION READY".to_owned();
    }
    let mutation = if unit.mutation_gift_used {
        "MUTATION SPENT"
    } else {
        "MUTATION READY"
    };
    let class = if unit.class_action_used {
        "CLASS SPENT"
    } else {
        "CLASS READY"
    };
    let equipment = if unit.next_equipment_overcharged {
        " · EQUIPMENT OVERCHARGE READY"
    } else {
        ""
    };
    if unit.statuses.is_empty() {
        format!("{} · {}{}", mutation, class, equipment)
    } else {
        format!("{} · {}{}", active_status_details(unit), class, equipment)
    }
}

pub fn active_status_summary(unit: &UnitState) -> String {
    if unit.statuses.is_empty() {
        "EFFECTS // NONE".to_owned()
    } else {
        format!("EFFECTS // {}", active_status_details(unit))
    }
}

pub fn active_status_details(unit: &UnitState) -> String {
    unit.statuses
        .iter()
        .map(|status| {
            format!(
                "{} {} PH",
                status_kind_label(status.kind),
                status.remaining_phases
            )
        })
        .collect::<Vec<_>>()
        .join(" / ")
}

pub fn status_kind_label(kind: StatusKind) -> &'static str {
    match kind {
        StatusKind::Focused => "FOCUSED",
        StatusKind::Guarded => "GUARDED",
        StatusKind::Quickened => "QUICKENED",
        StatusKind::Disrupted => "DISRUPTED",
        StatusKind::Hindered => "HINDERED",
        StatusKind::Regenerating => "REGENERATING",
        StatusKind::Marked => "MARKED",
        StatusKind::Adapted => "ADAPTED",
    }
}

pub fn button(rect: Rect, label: &str, enabled: bool, mouse: Vec2) -> bool {
    button_with_state(rect, label, enabled, false, mouse)
}

pub fn readable_button(rect: Rect, label: &str, enabled: bool, mouse: Vec2) -> bool {
    draw_button(
        rect,
        label,
        enabled,
        false,
        mouse,
        TextStyle::new(
            19.0,
            if enabled {
                dark::TEXT_BRIGHT
            } else {
                dark::TEXT_DIM
            },
        ),
    )
}

pub fn action_button_label(
    label: &str,
    targeting: bool,
    requires_target: bool,
    enabled: bool,
) -> &str {
    if targeting {
        "CANCEL"
    } else if requires_target && !enabled {
        "NO TARGET"
    } else {
        label
    }
}

pub fn button_with_state(
    rect: Rect,
    label: &str,
    enabled: bool,
    focused: bool,
    mouse: Vec2,
) -> bool {
    draw_button(
        rect,
        label,
        enabled,
        focused,
        mouse,
        TextStyle::new(
            17.0,
            if enabled {
                dark::TEXT_BRIGHT
            } else {
                dark::TEXT_DIM
            },
        )
        .with_macroquad_font(),
    )
}

fn draw_button(
    rect: Rect,
    label: &str,
    enabled: bool,
    focused: bool,
    mouse: Vec2,
    text_style: TextStyle<'_>,
) -> bool {
    let hovered = enabled && rect.contains_point(mouse);
    let fill = if !enabled {
        Color::new(0.065, 0.085, 0.09, 1.0)
    } else if focused {
        Color::new(0.10, 0.31, 0.29, 1.0)
    } else if hovered {
        Color::new(0.12, 0.40, 0.36, 1.0)
    } else {
        Color::new(0.075, 0.22, 0.22, 1.0)
    };
    draw_chamfered_surface(
        rect,
        &ChamferedSurfaceStyle::new(
            fill,
            if focused {
                Color::new(0.82, 1.0, 0.50, 1.0)
            } else if enabled {
                Color::new(0.30, 0.82, 0.70, 1.0)
            } else {
                Color::new(0.16, 0.22, 0.23, 1.0)
            },
        )
        .with_corner(6.0)
        .with_border_width(if hovered || focused { 2.0 } else { 1.0 }),
    );
    if enabled {
        draw_line(
            rect.x + 12.0,
            rect.y + 4.0,
            rect.x + rect.w - 12.0,
            rect.y + 4.0,
            1.0,
            Color::new(0.65, 1.0, 0.90, if hovered { 0.75 } else { 0.28 }),
        );
    }
    if focused {
        for x in [rect.x + 8.0, rect.right() - 8.0] {
            draw_poly(
                x,
                rect.y + rect.h * 0.5,
                4,
                3.5,
                45.0,
                Color::new(0.82, 1.0, 0.50, 1.0),
            );
        }
    }
    draw_text_centered_in_box_ex(label, rect.x, rect.y, rect.w, rect.h, text_style);
    if text_style.resolved_font().is_none() {
        draw_text_centered_in_box_ex(label, rect.x + 0.75, rect.y, rect.w, rect.h, text_style);
    }
    hovered && is_mouse_button_released(MouseButton::Left)
}

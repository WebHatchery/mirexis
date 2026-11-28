//! Deterministic hostile target selection and movement.

use crate::data::ObjectiveKind;
use crate::data::Team;
use crate::state::{Command, GameSession};
use crate::tactical::{manhattan, ObjectiveState};
use macroquad_toolkit::grid::TilePos;

pub fn resolve_enemy_phase(session: &mut GameSession) {
    let mut enemies = session
        .tactical
        .units
        .iter()
        .filter(|unit| unit.team == Team::Hostile && !unit.incapacitated)
        .map(|unit| unit.id.clone())
        .collect::<Vec<_>>();
    enemies.sort();
    for enemy_id in enemies {
        let mut ability_enabled = true;
        for _ in 0..4 {
            if session.battle_is_over() {
                return;
            }
            if ability_enabled {
                ability_enabled = crate::enemy_abilities::try_activate(session, &enemy_id);
            }
            if session.can_attack_defense_objective(&enemy_id) {
                if !execute_enemy_command(
                    session,
                    Command::AttackObjective {
                        attacker_id: enemy_id.clone(),
                    },
                ) {
                    break;
                }
                continue;
            }
            if let Some(target_id) = best_attack_target(session, &enemy_id) {
                if !execute_enemy_command(
                    session,
                    Command::Attack {
                        attacker_id: enemy_id.clone(),
                        target_id,
                    },
                ) {
                    break;
                }
                continue;
            }
            if let Some(destination) = best_enemy_move(session, &enemy_id) {
                if !execute_enemy_command(
                    session,
                    Command::Move {
                        unit_id: enemy_id.clone(),
                        to: destination,
                    },
                ) {
                    break;
                }
                continue;
            }
            break;
        }
    }
}

/// A rejected action ends the unit's action loop instead of repeating it.
pub(crate) fn execute_enemy_command(session: &mut GameSession, command: Command) -> bool {
    match session.execute(command.clone()) {
        Ok(_) => true,
        Err(error) => {
            eprintln!("Enemy command rejected: {command:?}: {error:?}");
            false
        }
    }
}

pub fn best_attack_target(session: &GameSession, attacker_id: &str) -> Option<String> {
    let mut targets = session
        .tactical
        .units
        .iter()
        .filter(|unit| {
            unit.team == Team::Colony
                && !unit.incapacitated
                && session
                    .validate(&Command::Attack {
                        attacker_id: attacker_id.to_owned(),
                        target_id: unit.id.clone(),
                    })
                    .is_ok()
        })
        .collect::<Vec<_>>();
    targets.sort_by_key(|unit| (unit.health, unit.id.clone()));
    targets.first().map(|unit| unit.id.clone())
}

pub fn best_enemy_move(session: &GameSession, enemy_id: &str) -> Option<TilePos> {
    let enemy = session.unit(enemy_id)?;
    let target_position = if session.tactical.objective_kind == ObjectiveKind::DefendAsset
        && session.tactical.objective_state == ObjectiveState::Active
    {
        session.tactical.objective_tile
    } else {
        session
            .tactical
            .units
            .iter()
            .filter(|unit| unit.team == Team::Colony && !unit.incapacitated)
            .min_by_key(|unit| (manhattan(enemy.position, unit.position), unit.id.clone()))?
            .position
    };
    let desired_distance = match enemy.role.as_str() {
        "Hunter" => 1,
        "Artillery" | "Line Infantry" | "Combat Drone" => 3,
        "Energy Construct" | "Battlefield Controller" => 2,
        _ => 1,
    };
    let mut candidates = enemy
        .position
        .neighbors_4way()
        .into_iter()
        .filter(|to| {
            session
                .validate(&Command::Move {
                    unit_id: enemy_id.to_owned(),
                    to: *to,
                })
                .is_ok()
        })
        .collect::<Vec<_>>();
    candidates.sort_by_key(|to| {
        (
            (manhattan(*to, target_position) - desired_distance).abs(),
            manhattan(*to, target_position),
            to.y,
            to.x,
        )
    });
    candidates.first().copied()
}

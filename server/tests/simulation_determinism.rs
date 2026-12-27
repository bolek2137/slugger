//! Multi-player ordering and deterministic replay tests.

use slugger_server::game_contract::{
    InputCommand, InputState, PlayerId, PlayerState, SimulationConfig,
};
use slugger_server::sim::Simulation;

fn command(player_id: u64, sequence: u64, state: InputState) -> InputCommand {
    InputCommand {
        player_id: PlayerId(player_id),
        sequence,
        state,
        jump: false,
    }
}

fn configured_simulation(ids: &[u64]) -> Simulation {
    let mut simulation = Simulation::new(SimulationConfig::default());
    for &id in ids {
        simulation.add_player(PlayerId(id)).unwrap();
    }
    simulation
}

fn apply_standard_inputs(simulation: &mut Simulation) {
    simulation
        .set_input(command(1, 1, InputState::try_new(0.6, 0.8).unwrap()))
        .unwrap();
    simulation
        .set_input(command(2, 1, InputState::try_new(1.0, 0.0).unwrap()))
        .unwrap();
    simulation
        .set_input(command(3, 1, InputState::try_new(0.0, -1.0).unwrap()))
        .unwrap();
    simulation
        .set_input(command(4, 1, InputState::try_new(-0.6, -0.8).unwrap()))
        .unwrap();
}

#[test]
fn lockstep_simulations_match_exactly_through_inputs_and_removals() {
    let mut first = configured_simulation(&[1, 2, 3, 4]);
    let mut second = configured_simulation(&[1, 2, 3, 4]);
    apply_standard_inputs(&mut first);
    apply_standard_inputs(&mut second);

    for tick in 1..=2_000 {
        if tick == 250 {
            for simulation in [&mut first, &mut second] {
                simulation
                    .set_input(command(1, 2, InputState::NEUTRAL))
                    .unwrap();
                simulation
                    .set_input(command(2, 2, InputState::try_new(-1.0, 0.0).unwrap()))
                    .unwrap();
            }
        }
        if tick == 750 {
            for simulation in [&mut first, &mut second] {
                simulation.remove_player(PlayerId(3)).unwrap();
            }
        }
        if tick == 900 {
            for simulation in [&mut first, &mut second] {
                simulation.add_player(PlayerId(5)).unwrap();
                simulation
                    .set_input(command(5, 1, InputState::try_new(1.0, 0.0).unwrap()))
                    .unwrap();
            }
        }

        first.step();
        second.step();
        assert_eq!(
            first.snapshot(),
            second.snapshot(),
            "diverged at tick {tick}"
        );
    }
}

#[test]
fn snapshots_are_sorted_by_player_id_regardless_of_join_order() {
    let mut simulation = configured_simulation(&[50, 3, 20, 1]);
    let ids: Vec<u64> = simulation
        .snapshot()
        .players
        .iter()
        .map(|player| player.id.0)
        .collect();
    assert_eq!(ids, vec![1, 3, 20, 50]);

    for _ in 0..60 {
        simulation.step();
    }
    let ids: Vec<u64> = simulation
        .snapshot()
        .players
        .iter()
        .map(|player| player.id.0)
        .collect();
    assert_eq!(ids, vec![1, 3, 20, 50]);
}

#[test]
fn spawn_assignment_depends_on_join_order_not_player_id() {
    let mut first = Simulation::new(SimulationConfig::default());
    first.add_player(PlayerId(1)).unwrap();
    first.add_player(PlayerId(2)).unwrap();

    let mut second = Simulation::new(SimulationConfig::default());
    second.add_player(PlayerId(2)).unwrap();
    second.add_player(PlayerId(1)).unwrap();

    assert_eq!(
        first.player(PlayerId(1)).unwrap().position,
        second.player(PlayerId(2)).unwrap().position
    );
    assert_eq!(
        first.player(PlayerId(2)).unwrap().position,
        second.player(PlayerId(1)).unwrap().position
    );
    assert_ne!(
        first.player(PlayerId(1)).unwrap().position,
        first.player(PlayerId(2)).unwrap().position
    );
}

fn solo_at_ordinal(id: u64, ordinal: u64, input: InputState) -> Simulation {
    let mut simulation = Simulation::new(SimulationConfig::default());
    for dummy in 0..ordinal {
        let dummy_id = PlayerId(10_000 + dummy);
        simulation.add_player(dummy_id).unwrap();
        simulation.remove_player(dummy_id).unwrap();
    }
    simulation.add_player(PlayerId(id)).unwrap();
    simulation.set_input(command(id, 1, input)).unwrap();
    simulation
}

#[test]
fn each_player_updates_identically_with_or_without_other_players() {
    let inputs = [
        InputState::try_new(1.0, 0.0).unwrap(),
        InputState::try_new(0.0, 1.0).unwrap(),
        InputState::try_new(0.6, 0.8).unwrap(),
    ];
    let mut multi = configured_simulation(&[1, 2, 3]);
    for (index, input) in inputs.iter().enumerate() {
        multi
            .set_input(command(index as u64 + 1, 1, *input))
            .unwrap();
    }

    let mut solos: Vec<Simulation> = (0..3)
        .map(|index| solo_at_ordinal(index as u64 + 1, index as u64, inputs[index]))
        .collect();

    for _ in 0..1_000 {
        multi.step();
        for solo in &mut solos {
            solo.step();
        }
    }

    for (index, solo) in solos.iter().enumerate() {
        let id = PlayerId(index as u64 + 1);
        let multi_player: &PlayerState = multi.player(id).unwrap();
        let solo_player: &PlayerState = solo.player(id).unwrap();
        assert_eq!(multi_player, solo_player, "player {} diverged", id.0);
    }
}

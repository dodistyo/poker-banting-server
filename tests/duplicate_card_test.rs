use poker_banting_server::game::card::{Card, Rank, Suit};
use poker_banting_server::game::engine::GameEngine;
use poker_banting_server::game::state::{GamePhase, GameState, Player, TrickState};

fn p(name: &str, hand: Vec<Card>) -> Player {
    Player { id: 0, name: name.into(), hand, finished: false, is_bot: false, connected: true, is_creator: true }
}

#[test]
fn duplicate_card_id_is_rejected_and_hand_untouched() {
    let mk = |r: Rank, s: Suit| Card::new(r, s);
    let mut players = vec![
        p("P0", vec![mk(Rank::Three, Suit::Diamonds), mk(Rank::Four, Suit::Diamonds), mk(Rank::Five, Suit::Diamonds), mk(Rank::Six, Suit::Diamonds)]),
        p("P1", vec![]), p("P2", vec![]), p("P3", vec![]),
    ];
    for (i, pl) in players.iter_mut().enumerate() { pl.id = i; }
    let state = GameState {
        phase: GamePhase::Playing, players, ready: vec![true; 4], current_player: 0,
        trick: TrickState::new(), finished_order: Vec::new(), scores: vec![0; 4],
        round: 1, total_scores: vec![0], three_discard: None, log: Vec::new(),
        play_limit_secs: 10, winning_point: 50, bot_difficulty: poker_banting_server::game::state::BotDifficulty::Normal, game_winner: None, turn_seq: 0,
    };
    let mut eng = GameEngine::new(state);
    let ev = eng.apply_play(0, &["3:diamonds".into(), "3:diamonds".into()]);
    let hand_after: Vec<String> = eng.state().players[0].hand.iter().map(|c| c.to_string()).collect();
    println!("events={ev:?} hand_after={hand_after:?}");
    assert_eq!(hand_after.len(), 4, "duplicate card_id must be rejected, hand untouched; got {hand_after:?}");
}

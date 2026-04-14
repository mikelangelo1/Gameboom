use crate::models::Game;

/// Provides game-level analysis utilities
pub struct GameAnalyzer;

impl GameAnalyzer {
    /// Analyze head-to-head matchup dynamics
    pub fn matchup_advantage(game: &Game) -> f64 {
        let home_win_rate = game.home_team.win_rate;
        let away_win_rate = game.away_team.win_rate;

        (home_win_rate - away_win_rate + 1.0) / 2.0
    }

    /// Calculate game importance/intensity factor
    pub fn game_intensity(game: &Game) -> f64 {
        // Higher intensity for closely matched teams
        let strength_diff = (game.home_team.win_rate - game.away_team.win_rate).abs();
        1.0 - strength_diff
    }
}

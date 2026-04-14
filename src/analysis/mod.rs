pub mod player_analyzer;
pub mod team_analyzer;
pub mod game_analyzer;
pub mod soccer_analyzer;

use crate::models::{Game, Player};

/// Analysis result for a game
#[derive(Debug, Clone)]
pub struct GameAnalysis {
    pub game_id: String,
    pub home_team_strength: f64,
    pub away_team_strength: f64,
    pub key_player_impacts: Vec<PlayerImpact>,
    pub injury_adjustments: f64,
    pub home_advantage: f64,
    pub weather_impact: f64,
    pub overall_score: f64,
}

#[derive(Debug, Clone)]
pub struct PlayerImpact {
    pub player_id: String,
    pub player_name: String,
    pub impact_score: f64,
    pub availability: bool,
}

/// Analyzes games and players to generate predictions
pub struct Analyzer {
    player_weight: f64,
    team_weight: f64,
    form_weight: f64,
}

impl Default for Analyzer {
    fn default() -> Self {
        Self {
            player_weight: 0.4,
            team_weight: 0.4,
            form_weight: 0.2,
        }
    }
}

impl Analyzer {
    pub fn new(player_weight: f64, team_weight: f64, form_weight: f64) -> Self {
        Self {
            player_weight,
            team_weight,
            form_weight,
        }
    }

    /// Analyze a game and return comprehensive analysis
    pub fn analyze_game(&self, game: &Game, players: &[Player]) -> GameAnalysis {
        let home_players: Vec<_> = players.iter()
            .filter(|p| game.home_team.player_ids.contains(&p.id))
            .collect();

        let away_players: Vec<_> = players.iter()
            .filter(|p| game.away_team.player_ids.contains(&p.id))
            .collect();

        let home_strength = self.calculate_team_strength(&game.home_team, &home_players);
        let away_strength = self.calculate_team_strength(&game.away_team, &away_players);

        let key_player_impacts = self.analyze_key_players(players);
        let injury_adjustments = self.calculate_injury_impact(players);
        let home_advantage = game.home_advantage();
        let weather_impact = self.calculate_weather_impact(game);

        let overall_score = self.calculate_overall_score(
            home_strength,
            away_strength,
            injury_adjustments,
            home_advantage,
            weather_impact,
        );

        GameAnalysis {
            game_id: game.id.clone(),
            home_team_strength: home_strength,
            away_team_strength: away_strength,
            key_player_impacts,
            injury_adjustments,
            home_advantage,
            weather_impact,
            overall_score,
        }
    }

    fn calculate_team_strength(&self, team: &crate::models::game::Team, players: &[&Player]) -> f64 {
        let base_strength = team.win_rate;
        let player_impact: f64 = players.iter()
            .map(|p| p.impact_score())
            .sum::<f64>() / players.len().max(1) as f64;

        base_strength * self.team_weight + player_impact * self.player_weight
    }

    fn analyze_key_players(&self, players: &[Player]) -> Vec<PlayerImpact> {
        players.iter()
            .map(|p| PlayerImpact {
                player_id: p.id.clone(),
                player_name: p.name.clone(),
                impact_score: p.impact_score(),
                availability: p.is_available(),
            })
            .collect()
    }

    fn calculate_injury_impact(&self, players: &[Player]) -> f64 {
        let unavailable_count = players.iter()
            .filter(|p| !p.is_available())
            .count();

        1.0 - (unavailable_count as f64 / players.len().max(1) as f64) * 0.3
    }

    fn calculate_weather_impact(&self, game: &Game) -> f64 {
        // Weather primarily affects outdoor sports
        if let Some(weather) = &game.weather {
            if weather.precipitation > 0.5 || weather.wind_speed > 20.0 {
                return 0.9; // Negative impact
            }
        }
        1.0 // No impact
    }

    fn calculate_overall_score(
        &self,
        home_strength: f64,
        away_strength: f64,
        injury_adj: f64,
        home_adv: f64,
        weather: f64,
    ) -> f64 {
        ((home_strength - away_strength) + home_adv) * injury_adj * weather
    }
}

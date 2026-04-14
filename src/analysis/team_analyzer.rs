use crate::models::game::{Team, GameResult};

/// Analyzes team performance and trends
pub struct TeamAnalyzer;

impl TeamAnalyzer {
    /// Calculate recent form momentum (trending up/down)
    pub fn recent_form_momentum(team: &Team) -> f64 {
        if team.recent_form.is_empty() {
            return 0.5;
        }

        let recent = &team.recent_form;
        let mut score = 0.0;
        let mut weight = 1.0;

        // Weight recent games more heavily
        for result in recent.iter().rev().take(5) {
            let points = match result {
                GameResult::Win => 1.0,
                GameResult::Draw => 0.5,
                GameResult::Loss => 0.0,
            };
            score += points * weight;
            weight *= 0.9; // Decay weight for older games
        }

        score / 5.0
    }

    /// Calculate consistency score
    pub fn consistency_score(team: &Team) -> f64 {
        if team.recent_form.len() < 3 {
            return 0.5;
        }

        let wins = team.recent_form.iter()
            .filter(|r| matches!(r, GameResult::Win))
            .count() as f64;

        let total = team.recent_form.len() as f64;
        wins / total
    }
}

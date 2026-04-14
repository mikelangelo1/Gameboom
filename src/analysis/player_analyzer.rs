use crate::models::Player;

/// Analyzes individual player performance and trends
pub struct PlayerAnalyzer;

impl PlayerAnalyzer {
    /// Calculate player form trend over recent games
    pub fn calculate_form_trend(player: &Player) -> f64 {
        let recent = &player.stats.recent_performance;
        if recent.len() < 2 {
            return player.stats.form_rating;
        }

        // Calculate trend using simple linear regression
        let n = recent.len() as f64;
        let x_mean = (n - 1.0) / 2.0;
        let y_mean: f64 = recent.iter().sum::<f64>() / n;

        let mut numerator = 0.0;
        let mut denominator = 0.0;

        for (i, &value) in recent.iter().enumerate() {
            let x_diff = i as f64 - x_mean;
            numerator += x_diff * (value - y_mean);
            denominator += x_diff * x_diff;
        }

        let slope = if denominator != 0.0 {
            numerator / denominator
        } else {
            0.0
        };

        // Normalize slope to 0-1 range
        (slope + 1.0).min(1.0).max(0.0)
    }

    /// Predict player performance for upcoming game
    pub fn predict_performance(player: &Player) -> f64 {
        let form = player.stats.form_rating;
        let trend = Self::calculate_form_trend(player);
        let availability = player.impact_score();

        (form * 0.5 + trend * 0.3 + availability * 0.2).min(1.0)
    }
}

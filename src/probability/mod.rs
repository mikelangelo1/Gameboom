pub mod calculator;
pub mod models;

use crate::analysis::GameAnalysis;

/// Probability calculation engine
pub struct ProbabilityEngine {
    confidence_threshold: f64,
}

impl Default for ProbabilityEngine {
    fn default() -> Self {
        Self {
            confidence_threshold: 0.7,
        }
    }
}

impl ProbabilityEngine {
    pub fn new(confidence_threshold: f64) -> Self {
        Self { confidence_threshold }
    }

    /// Calculate win probability for home team
    pub fn calculate_win_probability(&self, analysis: &GameAnalysis) -> f64 {
        let strength_ratio = analysis.home_team_strength /
            (analysis.home_team_strength + analysis.away_team_strength);

        let adjusted = strength_ratio
            * analysis.injury_adjustments
            * (1.0 + analysis.home_advantage * 0.1)
            * analysis.weather_impact;

        adjusted.min(0.99).max(0.01)
    }

    /// Calculate over/under probability
    pub fn calculate_over_under_probability(
        &self,
        analysis: &GameAnalysis,
        total_line: f64,
        expected_total: f64,
    ) -> f64 {
        let difference = expected_total - total_line;
        let variance: f64 = 10.0; // Assumed variance

        // Simple normal distribution approximation
        let z_score = difference / variance.sqrt();
        self.normal_cdf(z_score)
    }

    /// Calculate spread probability
    pub fn calculate_spread_probability(
        &self,
        analysis: &GameAnalysis,
        spread: f64,
        expected_margin: f64,
    ) -> f64 {
        let adjusted_margin = expected_margin * analysis.injury_adjustments;
        let difference = adjusted_margin - spread;
        let variance: f64 = 7.0;

        let z_score = difference / variance.sqrt();
        self.normal_cdf(z_score)
    }

    /// Approximate normal CDF using error function approximation
    fn normal_cdf(&self, x: f64) -> f64 {
        0.5 * (1.0 + self.erf(x / std::f64::consts::SQRT_2))
    }

    /// Error function approximation
    fn erf(&self, x: f64) -> f64 {
        let a1 = 0.254829592;
        let a2 = -0.284496736;
        let a3 = 1.421413741;
        let a4 = -1.453152027;
        let a5 = 1.061405429;
        let p = 0.3275911;

        let sign = if x < 0.0 { -1.0 } else { 1.0 };
        let x = x.abs();

        let t = 1.0 / (1.0 + p * x);
        let y = 1.0 - (((((a5 * t + a4) * t) + a3) * t + a2) * t + a1) * t * (-x * x).exp();

        sign * y
    }
}

use crate::models::Player;

/// Advanced probability calculations
pub struct ProbabilityCalculator;

impl ProbabilityCalculator {
    /// Calculate player prop probability using historical data
    pub fn player_prop_probability(
        player: &Player,
        prop_line: f64,
        _prop_type: &str,
    ) -> f64 {
        let avg = player.stats.avg_performance;
        let recent_avg = player.stats.recent_performance.iter()
            .sum::<f64>() / player.stats.recent_performance.len().max(1) as f64;

        // Weighted average favoring recent performance
        let expected = avg * 0.4 + recent_avg * 0.6;

        // Calculate probability of exceeding line
        let std_dev = Self::calculate_std_dev(&player.stats.recent_performance);
        let z_score = (expected - prop_line) / std_dev.max(0.1);

        Self::normal_cdf(z_score)
    }

    fn calculate_std_dev(data: &[f64]) -> f64 {
        if data.len() < 2 {
            return 1.0;
        }

        let mean = data.iter().sum::<f64>() / data.len() as f64;
        let variance = data.iter()
            .map(|&x| (x - mean).powi(2))
            .sum::<f64>() / (data.len() - 1) as f64;

        variance.sqrt()
    }

    fn normal_cdf(z: f64) -> f64 {
        0.5 * (1.0 + Self::erf(z / std::f64::consts::SQRT_2))
    }

    fn erf(x: f64) -> f64 {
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

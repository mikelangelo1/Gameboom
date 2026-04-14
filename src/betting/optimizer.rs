use crate::models::BettingOption;

/// Optimizes betting portfolio allocation
pub struct PortfolioOptimizer;

impl PortfolioOptimizer {
    /// Kelly Criterion for optimal bet sizing
    pub fn kelly_criterion(
        probability: f64,
        odds: f64,
        kelly_fraction: f64,
    ) -> f64 {
        let q = 1.0 - probability;
        let b = odds - 1.0;

        let kelly = (b * probability - q) / b;

        // Apply fractional Kelly for risk management
        (kelly * kelly_fraction).max(0.0).min(0.05)
    }

    /// Diversify bets across different games/sports
    pub fn diversify_portfolio(
        options: &mut Vec<BettingOption>,
        max_per_game: usize,
    ) -> Vec<BettingOption> {
        use std::collections::HashMap;

        let mut game_counts: HashMap<String, usize> = HashMap::new();
        let mut diversified = Vec::new();

        for option in options.iter() {
            let count = game_counts.entry(option.game_id.clone()).or_insert(0);

            if *count < max_per_game {
                diversified.push(option.clone());
                *count += 1;
            }
        }

        diversified
    }

    /// Calculate portfolio variance/risk
    pub fn calculate_portfolio_risk(options: &[BettingOption]) -> f64 {
        if options.is_empty() {
            return 0.0;
        }

        let avg_confidence: f64 = options.iter()
            .map(|opt| opt.confidence)
            .sum::<f64>() / options.len() as f64;

        // Variance from mean confidence
        let variance: f64 = options.iter()
            .map(|opt| (opt.confidence - avg_confidence).powi(2))
            .sum::<f64>() / options.len() as f64;

        variance.sqrt()
    }
}

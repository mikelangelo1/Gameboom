pub mod optimizer;
pub mod selector;
pub mod generator;
pub mod multibet;
pub mod report;
pub mod soccer_engine;
pub mod soccer_report;
pub mod soccer_summary;

use crate::models::BettingOption;
use crate::models::betting::BettingStrategy;
use anyhow::Result;

/// Betting decision engine
pub struct BettingEngine {
    strategy: BettingStrategy,
}

impl BettingEngine {
    pub fn new(strategy: BettingStrategy) -> Self {
        Self { strategy }
    }

    /// Select top N betting options from candidates
    pub fn select_top_options(
        &self,
        mut candidates: Vec<BettingOption>,
        limit: usize,
    ) -> Vec<BettingOption> {
        // Filter by quality thresholds
        candidates.retain(|opt| {
            opt.probability >= self.strategy.min_probability
                && opt.confidence >= self.strategy.min_confidence
                && opt.is_high_quality()
        });

        // Sort by expected value (best first)
        candidates.sort_by(|a, b| {
            b.expected_value.partial_cmp(&a.expected_value)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        // Return top N
        candidates.into_iter()
            .take(limit.min(self.strategy.max_concurrent_bets))
            .collect()
    }

    /// Calculate total stake for all selected bets
    pub fn calculate_total_stake(&self, options: &[BettingOption]) -> f64 {
        options.iter()
            .map(|opt| opt.stake_recommendation * self.strategy.total_bankroll)
            .sum()
    }

    /// Validate betting options meet strategy requirements
    pub fn validate_selections(&self, options: &[BettingOption]) -> Result<()> {
        let total_stake = self.calculate_total_stake(options);

        if total_stake > self.strategy.total_bankroll {
            return Err(anyhow::anyhow!(
                "Total stake {} exceeds bankroll {}",
                total_stake,
                self.strategy.total_bankroll
            ));
        }

        if options.len() > self.strategy.max_concurrent_bets {
            return Err(anyhow::anyhow!(
                "Number of bets {} exceeds maximum {}",
                options.len(),
                self.strategy.max_concurrent_bets
            ));
        }

        Ok(())
    }
}

use crate::models::{BettingOption, Sport};

/// Intelligent bet selection based on multiple criteria
pub struct BetSelector;

impl BetSelector {
    /// Filter bets by sport
    pub fn filter_by_sport(
        options: Vec<BettingOption>,
        sport: Sport,
        game_sport_map: &std::collections::HashMap<String, Sport>,
    ) -> Vec<BettingOption> {
        options.into_iter()
            .filter(|opt| {
                game_sport_map.get(&opt.game_id)
                    .map(|s| *s == sport)
                    .unwrap_or(false)
            })
            .collect()
    }

    /// Select bets with best risk/reward ratio
    pub fn select_best_risk_reward(
        mut options: Vec<BettingOption>,
        limit: usize,
    ) -> Vec<BettingOption> {
        options.sort_by(|a, b| {
            let a_ratio = a.expected_value / (1.0 - a.confidence).max(0.01);
            let b_ratio = b.expected_value / (1.0 - b.confidence).max(0.01);

            b_ratio.partial_cmp(&a_ratio)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        options.into_iter().take(limit).collect()
    }

    /// Ensure bet diversity across different bet types
    pub fn ensure_diversity(options: Vec<BettingOption>) -> Vec<BettingOption> {
        use std::collections::HashMap;

        let mut type_counts: HashMap<String, usize> = HashMap::new();
        let max_per_type = 30;

        options.into_iter()
            .filter(|opt| {
                let bet_type = format!("{:?}", opt.bet_type);
                let count = type_counts.entry(bet_type).or_insert(0);

                if *count < max_per_type {
                    *count += 1;
                    true
                } else {
                    false
                }
            })
            .collect()
    }
}

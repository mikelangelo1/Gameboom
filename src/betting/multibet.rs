use anyhow::Result;
use chrono::{DateTime, Utc, Datelike};
use crate::models::{BettingOption, Sport};
use crate::db::{Database, repository::Repository, models::*};
use std::collections::HashMap;

/// Multi-bet combination with comprehensive analysis
#[derive(Debug, Clone)]
pub struct MultiBetSlip {
    pub id: String,
    pub date: DateTime<Utc>,
    pub selections: Vec<BettingOption>,
    pub total_odds: f64,
    pub combined_probability: f64,
    pub confidence_score: f64,
    pub expected_value: f64,
    pub risk_level: RiskLevel,
    pub analysis_summary: String,
    pub stake_recommendation: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum RiskLevel {
    VeryHigh,  // 90%+ probability
    High,      // 70-90% probability
    Medium,    // 50-70% probability
    Low,       // 40-50% probability
}

/// Generates multi-bet combinations with detailed analysis
pub struct MultiBetGenerator {
    repo: Repository,
}

impl MultiBetGenerator {
    pub fn new(db: &Database) -> Self {
        Self {
            repo: Repository::new(db.pool().clone()),
        }
    }

    /// Generate daily multi-bet slips for a specific date
    pub async fn generate_daily_slips(
        &self,
        date: DateTime<Utc>,
        min_probability: f64,
        max_games: usize,
    ) -> Result<Vec<MultiBetSlip>> {
        tracing::info!("Generating multi-bet slips for {}", date.format("%Y-%m-%d"));

        // Get all high-confidence single bets for the day
        let mut high_conf_bets = self.get_high_confidence_bets(date, min_probability).await?;

        if high_conf_bets.is_empty() {
            tracing::warn!("No high-confidence bets found for the date");
            return Ok(vec![]);
        }

        tracing::info!("Found {} high-confidence individual bets", high_conf_bets.len());

        // Sort by probability (highest first)
        high_conf_bets.sort_by(|a, b| {
            b.probability.partial_cmp(&a.probability)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        // Generate combinations
        let mut slips = Vec::new();

        // Generate different sized combinations
        for combo_size in 2..=max_games.min(high_conf_bets.len()) {
            let combinations = self.generate_combinations(&high_conf_bets, combo_size, min_probability);
            slips.extend(combinations);
        }

        // Also add best single bets as individual slips
        for bet in high_conf_bets.iter().take(10) {
            slips.push(MultiBetSlip {
                id: format!("SINGLE_{}", bet.id),
                date,
                selections: vec![bet.clone()],
                total_odds: bet.odds,
                combined_probability: bet.probability,
                confidence_score: bet.confidence,
                expected_value: bet.expected_value,
                risk_level: Self::calculate_risk_level(bet.probability),
                analysis_summary: format!("Single bet - High confidence pick"),
                stake_recommendation: Some(bet.stake_recommendation),
            });
        }

        // Sort by expected value and filter
        slips.sort_by(|a, b| {
            b.expected_value.partial_cmp(&a.expected_value)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        tracing::info!("Generated {} multi-bet combinations", slips.len());

        Ok(slips)
    }

    /// Get high-confidence betting options for a specific date
    async fn get_high_confidence_bets(
        &self,
        date: DateTime<Utc>,
        min_probability: f64,
    ) -> Result<Vec<BettingOption>> {
        // Get games scheduled for this date (±12 hours window)
        let start = date.date_naive().and_hms_opt(0, 0, 0).unwrap().and_utc();
        let end = date.date_naive().and_hms_opt(23, 59, 59).unwrap().and_utc();

        let mut all_bets = Vec::new();

        // For each sport, get games and generate options
        for sport in Sport::all() {
            if let Ok(games) = self.repo.get_upcoming_games(sport.as_str(), 30).await {
                for game in games {
                    // Check if game is on target date
                    if game.scheduled_time >= start && game.scheduled_time <= end {
                        if let Ok(odds) = self.repo.get_odds_for_game(&game.id).await {
                            let options = self.analyze_game_odds(&game, odds, min_probability).await?;
                            all_bets.extend(options);
                        }
                    }
                }
            }
        }

        Ok(all_bets)
    }

    /// Analyze game odds and create betting options
    async fn analyze_game_odds(
        &self,
        game: &DbGame,
        odds: Vec<DbOdds>,
        min_probability: f64,
    ) -> Result<Vec<BettingOption>> {
        let mut options = Vec::new();

        // Get team names for the game
        let home_team = match self.repo.get_team(&game.home_team_id).await {
            Ok(Some(team)) => team.name,
            _ => "Home Team".to_string(),
        };

        let away_team = match self.repo.get_team(&game.away_team_id).await {
            Ok(Some(team)) => team.name,
            _ => "Away Team".to_string(),
        };

        // Get best odds for each market
        let best_odds = self.get_best_odds_per_market(odds);

        for odd in best_odds {
            // Calculate probability with enhanced analysis
            let probability = self.calculate_enhanced_probability(&odd, game).await?;

            if probability >= min_probability {
                let confidence = self.calculate_confidence_score(&odd, game, probability).await?;

                // Create appropriate bet type based on market
                let bet_type = self.create_bet_type_from_odd(&odd, &home_team, &away_team);

                let option = BettingOption::new(
                    format!("{}_{}", odd.id, odd.market_type),
                    odd.game_id.clone(),
                    bet_type,
                    odd.odds_value,
                    probability,
                    home_team.clone(),
                    away_team.clone(),
                    game.sport.clone(),
                );

                options.push(option);
            }
        }

        Ok(options)
    }

    /// Calculate enhanced probability using multiple factors
    async fn calculate_enhanced_probability(&self, odd: &DbOdds, _game: &DbGame) -> Result<f64> {
        let implied_prob = 1.0 / odd.odds_value;

        // Adjust based on market type and odds range
        let adjustment = match odd.market_type.as_str() {
            "h2h" => {
                if odd.odds_value < 1.5 {
                    0.10  // Strong favorite
                } else if odd.odds_value < 2.0 {
                    0.05  // Moderate favorite
                } else {
                    -0.02 // Underdog
                }
            },
            "spreads" => 0.03,
            "totals" => 0.02,
            _ => 0.0,
        };

        Ok((implied_prob + adjustment).min(0.98).max(0.50))
    }

    /// Calculate confidence score based on multiple factors
    async fn calculate_confidence_score(&self, odd: &DbOdds, _game: &DbGame, probability: f64) -> Result<f64> {
        let implied_prob = 1.0 / odd.odds_value;
        let edge = probability - implied_prob;

        // Confidence increases with edge size and favorite status
        let base_confidence = (edge * 20.0).min(1.0).max(0.0);

        // Boost confidence for strong favorites
        let odds_boost = if odd.odds_value < 1.5 {
            0.2
        } else if odd.odds_value < 2.0 {
            0.1
        } else {
            0.0
        };

        Ok((base_confidence + odds_boost).min(1.0))
    }

    /// Get best odds for each unique market
    fn get_best_odds_per_market(&self, odds: Vec<DbOdds>) -> Vec<DbOdds> {
        let mut best: HashMap<String, DbOdds> = HashMap::new();

        for odd in odds {
            let key = format!("{}_{}", odd.market_type, odd.selection.as_ref().unwrap_or(&"".to_string()));

            if let Some(existing) = best.get(&key) {
                if odd.odds_value > existing.odds_value {
                    best.insert(key, odd);
                }
            } else {
                best.insert(key, odd);
            }
        }

        best.into_values().collect()
    }

    /// Generate combinations of bets
    fn generate_combinations(
        &self,
        bets: &[BettingOption],
        size: usize,
        min_combined_prob: f64,
    ) -> Vec<MultiBetSlip> {
        let mut slips = Vec::new();

        if size > bets.len() || size == 0 {
            return slips;
        }

        // Generate combinations
        let combinations = Self::get_combinations(bets, size);

        for combo in combinations {
            let total_odds: f64 = combo.iter().map(|b| b.odds).product();
            let combined_prob: f64 = combo.iter().map(|b| b.probability).product();

            // Only include if combined probability meets threshold
            if combined_prob >= min_combined_prob {
                let avg_confidence: f64 = combo.iter().map(|b| b.confidence).sum::<f64>() / combo.len() as f64;
                let expected_value = combined_prob * (total_odds - 1.0) - (1.0 - combined_prob);

                // Calculate stake recommendation based on Kelly Criterion (conservative)
                let stake = if expected_value > 0.0 {
                    ((combined_prob * total_odds - 1.0) / (total_odds - 1.0) * 0.25).min(0.05)
                } else {
                    0.02
                };

                slips.push(MultiBetSlip {
                    id: format!("MULTI_{}_{}", size, slips.len()),
                    date: Utc::now(),
                    selections: combo.clone(),
                    total_odds,
                    combined_probability: combined_prob,
                    confidence_score: avg_confidence,
                    expected_value,
                    risk_level: Self::calculate_risk_level(combined_prob),
                    analysis_summary: format!("{}-fold accumulator", size),
                    stake_recommendation: Some(stake),
                });
            }
        }

        slips
    }

    /// Get all combinations of size k from items
    fn get_combinations(items: &[BettingOption], k: usize) -> Vec<Vec<BettingOption>> {
        if k == 0 {
            return vec![vec![]];
        }
        if items.is_empty() {
            return vec![];
        }

        let mut result = Vec::new();
        let first = &items[0];
        let rest = &items[1..];

        // Combinations including first item
        for mut combo in Self::get_combinations(rest, k - 1) {
            combo.insert(0, first.clone());
            result.push(combo);
        }

        // Combinations not including first item
        result.extend(Self::get_combinations(rest, k));

        // Limit total combinations to prevent explosion
        result.truncate(100);
        result
    }

    /// Calculate risk level based on probability
    fn calculate_risk_level(probability: f64) -> RiskLevel {
        if probability >= 0.90 {
            RiskLevel::VeryHigh
        } else if probability >= 0.70 {
            RiskLevel::High
        } else if probability >= 0.50 {
            RiskLevel::Medium
        } else {
            RiskLevel::Low
        }
    }

    /// Create appropriate BetType from odds data
    fn create_bet_type_from_odd(&self, odd: &DbOdds, home_team: &str, away_team: &str) -> crate::models::BetType {
        use crate::models::BetType;

        let default_selection = String::new();

        match odd.market_type.as_str() {
            "h2h" => {
                // Head-to-head moneyline
                let selection = odd.selection.as_ref().unwrap_or(&default_selection);
                let is_home = selection.contains(home_team) || selection.to_lowercase().contains("home");
                let team = if is_home {
                    home_team.to_string()
                } else {
                    away_team.to_string()
                };
                BetType::MoneyLine { team, is_home }
            },
            "spreads" => {
                // Point spread
                let selection = odd.selection.as_ref().unwrap_or(&default_selection);
                let is_home = selection.contains(home_team);
                let team = if is_home {
                    home_team.to_string()
                } else {
                    away_team.to_string()
                };
                // Extract points from selection if available, otherwise use default
                let points = self.extract_spread_points(selection);
                BetType::Spread { team, points, is_home }
            },
            "totals" => {
                // Over/Under total points
                let default_over = "Over".to_string();
                let selection = odd.selection.as_ref().unwrap_or(&default_over);
                let over = selection.to_lowercase().contains("over");
                let total = self.extract_total_line(selection);
                BetType::OverUnder { total, over }
            },
            _ => {
                // Default to moneyline
                let selection = odd.selection.as_ref().unwrap_or(&default_selection);
                let is_home = selection.contains(home_team);
                let team = if is_home {
                    home_team.to_string()
                } else {
                    away_team.to_string()
                };
                BetType::MoneyLine { team, is_home }
            }
        }
    }

    /// Extract spread points from selection string (e.g., "-5.5" from "Lakers -5.5")
    fn extract_spread_points(&self, selection: &str) -> f64 {
        // Look for pattern like "+7.5" or "-5.5"
        let parts: Vec<&str> = selection.split_whitespace().collect();
        for part in parts {
            if let Ok(points) = part.parse::<f64>() {
                return points;
            }
        }
        0.0
    }

    /// Extract total line from selection string (e.g., "210.5" from "Over 210.5")
    fn extract_total_line(&self, selection: &str) -> f64 {
        let parts: Vec<&str> = selection.split_whitespace().collect();
        for part in parts {
            if let Ok(total) = part.parse::<f64>() {
                return total;
            }
        }
        200.0 // Default
    }
}

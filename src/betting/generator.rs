use anyhow::Result;
use crate::models::{BettingOption, BetType, Sport};
use crate::db::{Database, repository::Repository, models::*};
use crate::analysis::{Analyzer, GameAnalysis};
use crate::probability::ProbabilityEngine;

/// Generates betting options from odds and analysis
pub struct BettingOptionGenerator {
    repo: Repository,
    analyzer: Analyzer,
    prob_engine: ProbabilityEngine,
}

impl BettingOptionGenerator {
    pub fn new(db: &Database) -> Self {
        Self {
            repo: Repository::new(db.pool().clone()),
            analyzer: Analyzer::default(),
            prob_engine: ProbabilityEngine::default(),
        }
    }

    /// Generate betting options for a sport
    pub async fn generate_options(&self, sport: Sport, min_probability: f64, min_confidence: f64) -> Result<Vec<BettingOption>> {
        tracing::info!("Generating betting options for {}", sport);

        // Get all games for the sport (next 30 days)
        let games = self.repo.get_upcoming_games(sport.as_str(), 30).await?;

        let mut all_options = Vec::new();

        // For each game, get odds and generate betting options
        for game in games {
            if let Ok(odds) = self.repo.get_odds_for_game(&game.id).await {
                if !odds.is_empty() {
                    let options = self.generate_options_for_game_odds(odds, min_probability, min_confidence).await?;
                    all_options.extend(options);
                }
            }
        }

        tracing::info!("Generated {} betting options", all_options.len());

        Ok(all_options)
    }

    /// Generate betting options from odds
    async fn generate_options_for_game_odds(
        &self,
        odds: Vec<DbOdds>,
        min_probability: f64,
        min_confidence: f64,
    ) -> Result<Vec<BettingOption>> {
        let mut options = Vec::new();

        // Group odds by market type
        let mut h2h_odds: Vec<&DbOdds> = Vec::new();
        let mut spread_odds: Vec<&DbOdds> = Vec::new();
        let mut totals_odds: Vec<&DbOdds> = Vec::new();

        for odd in &odds {
            match odd.market_type.as_str() {
                "h2h" => h2h_odds.push(odd),
                "spreads" => spread_odds.push(odd),
                "totals" => totals_odds.push(odd),
                _ => {}
            }
        }

        // Generate moneyline (H2H) options
        for odd in h2h_odds {
            if let Some(option) = self.create_betting_option(
                odd,
                min_probability,
                min_confidence,
            ) {
                options.push(option);
            }
        }

        // Generate spread options
        for odd in spread_odds {
            if let Some(option) = self.create_betting_option(
                odd,
                min_probability,
                min_confidence,
            ) {
                options.push(option);
            }
        }

        // Generate totals options
        for odd in totals_odds {
            if let Some(option) = self.create_betting_option(
                odd,
                min_probability,
                min_confidence,
            ) {
                options.push(option);
            }
        }

        Ok(options)
    }

    /// Create a betting option from odds data
    fn create_betting_option(
        &self,
        odd: &DbOdds,
        min_probability: f64,
        min_confidence: f64,
    ) -> Option<BettingOption> {
        // Calculate implied probability from odds
        let implied_prob = 1.0 / odd.odds_value;

        // Calculate our estimated probability (using a simple model for now)
        // In a real system, this would use the full analysis pipeline
        let estimated_prob = self.calculate_probability(odd);

        // Only consider if we have an edge
        if estimated_prob <= implied_prob || estimated_prob < min_probability {
            return None;
        }

        // Calculate confidence based on edge size
        let edge = estimated_prob - implied_prob;
        let confidence = (edge * 10.0).min(1.0);

        if confidence < min_confidence {
            return None;
        }

        // Determine bet type
        let bet_type = match odd.market_type.as_str() {
            "h2h" => BetType::MoneyLine {
                team: odd.selection.clone().unwrap_or_default(),
                is_home: true, // TODO: Determine from game data
            },
            "spreads" => BetType::Spread {
                team: odd.selection.clone().unwrap_or_default(),
                points: 0.0, // Would extract from odds data in production
                is_home: true, // TODO: Determine from game data
            },
            "totals" => BetType::OverUnder {
                total: 0.0, // Would extract from odds data in production
                over: odd.selection.as_ref().map(|s| s.contains("Over")).unwrap_or(true),
            },
            _ => return None,
        };

        Some(BettingOption::new(
            format!("{}_{}", odd.id, odd.market_type),
            odd.game_id.clone(),
            bet_type,
            odd.odds_value,
            estimated_prob,
            "Home Team".to_string(), // TODO: Get from game data
            "Away Team".to_string(), // TODO: Get from game data
            "Basketball".to_string(), // TODO: Get from game data
        ))
    }

    /// Calculate probability for a betting option
    /// This is a simplified version - in production would use full analysis
    fn calculate_probability(&self, odd: &DbOdds) -> f64 {
        // Base calculation on odds with some adjustment
        let implied = 1.0 / odd.odds_value;

        // Simple model: assume bookmakers are efficient but look for value
        // Add some randomness/variance based on market type
        let variance = match odd.market_type.as_str() {
            "h2h" => 0.05,      // Lower variance on moneyline
            "spreads" => 0.08,  // Medium variance on spreads
            "totals" => 0.10,   // Higher variance on totals
            _ => 0.05,
        };

        // For demo purposes, we'll add a small edge on favorites
        let adjustment = if odd.odds_value < 2.0 {
            variance * 0.5  // Slight edge on favorites
        } else {
            -variance * 0.3 // Slight disadvantage on underdogs
        };

        (implied + adjustment).min(0.95).max(0.05)
    }

    /// Get best odds for each market across all bookmakers
    pub async fn get_best_odds(&self, game_id: &str) -> Result<Vec<DbOdds>> {
        let all_odds = self.repo.get_odds_for_game(game_id).await?;

        use std::collections::HashMap;
        let mut best_odds: HashMap<String, DbOdds> = HashMap::new();

        for odd in all_odds {
            let key = format!("{}_{}", odd.market_type, odd.selection.as_ref().unwrap_or(&"".to_string()));

            if let Some(existing) = best_odds.get(&key) {
                if odd.odds_value > existing.odds_value {
                    best_odds.insert(key, odd);
                }
            } else {
                best_odds.insert(key, odd);
            }
        }

        Ok(best_odds.into_values().collect())
    }
}

use anyhow::Result;
use crate::models::soccer::*;
use crate::analysis::soccer_analyzer::SoccerAnalyzer;
use crate::db::{Database, repository::Repository};
use chrono::{DateTime, Utc};

/// Soccer betting engine with real analysis
pub struct SoccerBettingEngine {
    repo: Repository,
    analyzer: SoccerAnalyzer,
}

impl SoccerBettingEngine {
    pub fn new(db: &Database) -> Self {
        Self {
            repo: Repository::new(db.pool().clone()),
            analyzer: SoccerAnalyzer::new(db),
        }
    }

    /// Generate betting options for a specific date
    pub async fn generate_daily_options(
        &self,
        date: DateTime<Utc>,
        min_probability: f64,
    ) -> Result<Vec<SoccerBettingOption>> {
        let start = date.date_naive().and_hms_opt(0, 0, 0).unwrap().and_utc();
        let end = date.date_naive().and_hms_opt(23, 59, 59).unwrap().and_utc();

        self.generate_date_range_options(start, end, min_probability).await
    }

    /// Generate betting options for a date range
    pub async fn generate_date_range_options(
        &self,
        start_date: DateTime<Utc>,
        end_date: DateTime<Utc>,
        min_probability: f64,
    ) -> Result<Vec<SoccerBettingOption>> {
        tracing::info!("Generating soccer betting options from {} to {}",
            start_date.format("%Y-%m-%d"),
            end_date.format("%Y-%m-%d")
        );

        let mut all_options = Vec::new();

        // Get soccer games - fetch enough days to cover the range
        let days_range = (end_date - start_date).num_days().max(1) + 7;
        let games = self.repo.get_upcoming_games("soccer", days_range).await?;

        for game in games {
            if game.scheduled_time >= start_date && game.scheduled_time < end_date {
                tracing::info!("Analyzing soccer match: {} vs {}", game.home_team_id, game.away_team_id);

                // Perform real analysis
                let analysis = self.analyzer.analyze_match(&game).await?;

                // Get odds for this game
                let odds = self.repo.get_odds_for_game(&game.id).await?;

                // Generate betting options based on analysis
                let options = self.create_betting_options(&game, analysis, odds, min_probability).await?;
                all_options.extend(options);
            }
        }

        tracing::info!("Generated {} soccer betting options", all_options.len());

        // Sort by expected value
        all_options.sort_by(|a, b| {
            b.expected_value.partial_cmp(&a.expected_value)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        Ok(all_options)
    }

    /// Create betting options from analysis and odds
    async fn create_betting_options(
        &self,
        game: &crate::db::models::DbGame,
        analysis: SoccerMatchAnalysis,
        odds: Vec<crate::db::models::DbOdds>,
        min_probability: f64,
    ) -> Result<Vec<SoccerBettingOption>> {
        let mut options = Vec::new();

        // Group odds by market type
        let mut h2h_odds = Vec::new();
        let mut btts_odds = Vec::new();
        let mut goals_odds = Vec::new();

        for odd in odds {
            match odd.market_type.as_str() {
                "h2h" => h2h_odds.push(odd),
                "btts" => btts_odds.push(odd),
                "totals" => goals_odds.push(odd),
                _ => {}
            }
        }

        // Create Match Result options (Home/Draw/Away)
        for odd in h2h_odds {
            if let Some(selection) = &odd.selection {
                let outcome = if selection.contains(&analysis.home_team) {
                    MatchOutcome::HomeWin
                } else if selection.to_lowercase().contains("draw") {
                    MatchOutcome::Draw
                } else {
                    MatchOutcome::AwayWin
                };

                let bet_type = SoccerBetType::MatchResult { outcome: outcome.clone() };

                // Get probability from analysis
                let prob = match outcome {
                    MatchOutcome::HomeWin => analysis.home_win_probability,
                    MatchOutcome::Draw => analysis.draw_probability,
                    MatchOutcome::AwayWin => analysis.away_win_probability,
                };

                if prob >= min_probability {
                    let option = SoccerBettingOption::new(
                        format!("{}_{}", odd.id, "match_result"),
                        game.id.clone(),
                        analysis.home_team.clone(),
                        analysis.away_team.clone(),
                        bet_type,
                        odd.odds_value,
                        analysis.clone(),
                    );

                    if option.is_high_quality() {
                        options.push(option);
                    }
                }
            }
        }

        // Create Over/Under goals options
        for odd in goals_odds {
            if let Some(selection) = &odd.selection {
                let is_over = selection.to_lowercase().contains("over");

                // Extract line (e.g., "Over 2.5" -> 2.5)
                let line = self.extract_goals_line(selection);

                let bet_type = SoccerBetType::OverUnderGoals {
                    line,
                    over: is_over,
                };

                let prob = if line == 2.5 {
                    if is_over {
                        analysis.over_2_5_probability
                    } else {
                        analysis.under_2_5_probability
                    }
                } else if line == 1.5 {
                    if is_over {
                        analysis.over_1_5_probability
                    } else {
                        1.0 - analysis.over_1_5_probability
                    }
                } else {
                    // Calculate for other lines
                    self.calculate_line_probability(&analysis, line, is_over)
                };

                if prob >= min_probability {
                    let option = SoccerBettingOption::new(
                        format!("{}_{}", odd.id, "goals"),
                        game.id.clone(),
                        analysis.home_team.clone(),
                        analysis.away_team.clone(),
                        bet_type,
                        odd.odds_value,
                        analysis.clone(),
                    );

                    if option.is_high_quality() {
                        options.push(option);
                    }
                }
            }
        }

        // Create BTTS options
        for odd in btts_odds {
            if let Some(selection) = &odd.selection {
                let is_yes = selection.to_lowercase().contains("yes");

                let bet_type = SoccerBetType::BothTeamsToScore { yes: is_yes };

                let prob = if is_yes {
                    analysis.btts_probability
                } else {
                    1.0 - analysis.btts_probability
                };

                if prob >= min_probability {
                    let option = SoccerBettingOption::new(
                        format!("{}_{}", odd.id, "btts"),
                        game.id.clone(),
                        analysis.home_team.clone(),
                        analysis.away_team.clone(),
                        bet_type,
                        odd.odds_value,
                        analysis.clone(),
                    );

                    if option.is_high_quality() {
                        options.push(option);
                    }
                }
            }
        }

        // Create Double Chance options (combine probabilities)
        self.add_double_chance_options(&mut options, &analysis, &game.id);

        Ok(options)
    }

    fn add_double_chance_options(
        &self,
        options: &mut Vec<SoccerBettingOption>,
        analysis: &SoccerMatchAnalysis,
        game_id: &str,
    ) {
        // Home or Draw (1X) - typically around 1.3-1.5 odds
        let home_or_draw_prob = analysis.home_win_probability + analysis.draw_probability;
        if home_or_draw_prob > 0.6 {
            let implied_odds = 1.0 / home_or_draw_prob * 1.05; // Add bookmaker margin
            let option = SoccerBettingOption::new(
                format!("{}_dc_1x", game_id),
                game_id.to_string(),
                analysis.home_team.clone(),
                analysis.away_team.clone(),
                SoccerBetType::DoubleChance {
                    outcomes: DoubleChanceType::HomeOrDraw,
                },
                implied_odds,
                analysis.clone(),
            );
            options.push(option);
        }

        // Home or Away (12) - no draw
        let home_or_away_prob = analysis.home_win_probability + analysis.away_win_probability;
        if home_or_away_prob > 0.6 {
            let implied_odds = 1.0 / home_or_away_prob * 1.05;
            let option = SoccerBettingOption::new(
                format!("{}_dc_12", game_id),
                game_id.to_string(),
                analysis.home_team.clone(),
                analysis.away_team.clone(),
                SoccerBetType::DoubleChance {
                    outcomes: DoubleChanceType::HomeOrAway,
                },
                implied_odds,
                analysis.clone(),
            );
            options.push(option);
        }
    }

    fn extract_goals_line(&self, selection: &str) -> f64 {
        // Extract number from strings like "Over 2.5", "Under 1.5"
        let parts: Vec<&str> = selection.split_whitespace().collect();
        for part in parts {
            if let Ok(line) = part.parse::<f64>() {
                return line;
            }
        }
        2.5 // Default
    }

    fn calculate_line_probability(&self, analysis: &SoccerMatchAnalysis, line: f64, over: bool) -> f64 {
        // Use exponential function for approximation
        let expected = analysis.expected_total_goals;
        let diff = expected - line;
        let base_prob = 1.0 / (1.0 + (-diff * 0.8).exp());

        if over {
            base_prob
        } else {
            1.0 - base_prob
        }
    }
}

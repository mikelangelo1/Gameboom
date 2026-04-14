use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BettingOption {
    pub id: String,
    pub game_id: String,
    pub bet_type: BetType,
    pub odds: f64,
    pub probability: f64,
    pub confidence: f64,
    pub expected_value: f64,
    pub stake_recommendation: f64,
    /// Full game context for better reporting
    pub home_team: String,
    pub away_team: String,
    pub sport: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum BetType {
    /// Straight win bet (moneyline)
    MoneyLine { team: String, is_home: bool },
    /// Point spread bet
    Spread { team: String, points: f64, is_home: bool },
    /// Total points over/under
    OverUnder { total: f64, over: bool },
    /// Player performance prop
    PlayerProp { player_id: String, player_name: String, prop_type: PropType, line: f64, over: bool },
    /// Team total points
    TeamTotal { team: String, total: f64, over: bool, is_home: bool },
    /// First half / First quarter result
    FirstHalf { team: String, is_home: bool },
    /// Correct score prediction
    CorrectScore { home_score: u32, away_score: u32 },
    /// Winning margin
    WinningMargin { team: String, margin_range: String, is_home: bool },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PropType {
    Points,
    Assists,
    Rebounds,
    Goals,
    Saves,
    Hits,
    StrikeOuts,
    PassingYards,
    RushingYards,
    Receptions,
}

impl BettingOption {
    /// Create a new betting option with calculated metrics
    pub fn new(
        id: String,
        game_id: String,
        bet_type: BetType,
        odds: f64,
        probability: f64,
        home_team: String,
        away_team: String,
        sport: String,
    ) -> Self {
        let confidence = Self::calculate_confidence(probability, odds);
        let expected_value = Self::calculate_expected_value(probability, odds);
        let stake_recommendation = Self::calculate_stake(confidence, expected_value);

        Self {
            id,
            game_id,
            bet_type,
            odds,
            probability,
            confidence,
            expected_value,
            stake_recommendation,
            home_team,
            away_team,
            sport,
        }
    }

    /// Calculate confidence level based on probability and odds alignment
    fn calculate_confidence(probability: f64, odds: f64) -> f64 {
        let implied_probability = 1.0 / odds;
        let edge = probability - implied_probability;

        // Confidence increases with positive edge
        if edge > 0.0 {
            (edge * 10.0).min(1.0)
        } else {
            0.0
        }
    }

    /// Calculate expected value: (probability * payout) - (1 - probability) * stake
    fn calculate_expected_value(probability: f64, odds: f64) -> f64 {
        (probability * (odds - 1.0)) - (1.0 - probability)
    }

    /// Calculate recommended stake based on Kelly Criterion
    fn calculate_stake(confidence: f64, expected_value: f64) -> f64 {
        if expected_value > 0.0 {
            (confidence * expected_value).min(0.05) // Cap at 5% of bankroll
        } else {
            0.0
        }
    }

    /// Determine if this option qualifies for the top 100 selections
    pub fn is_high_quality(&self) -> bool {
        self.expected_value > 0.0
            && self.confidence > 0.7
            && self.probability > 0.55
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BettingStrategy {
    pub total_bankroll: f64,
    pub max_stake_per_bet: f64,
    pub min_probability: f64,
    pub min_confidence: f64,
    pub max_concurrent_bets: usize,
}

impl Default for BettingStrategy {
    fn default() -> Self {
        Self {
            total_bankroll: 1000.0,
            max_stake_per_bet: 50.0,
            min_probability: 0.55,
            min_confidence: 0.7,
            max_concurrent_bets: 100,
        }
    }
}

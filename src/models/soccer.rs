use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

/// Soccer-specific betting options
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SoccerBetType {
    /// Match result: Home Win, Draw, Away Win
    MatchResult { outcome: MatchOutcome },

    /// Both teams to score
    BothTeamsToScore { yes: bool },

    /// Over/Under goals
    OverUnderGoals { line: f64, over: bool },

    /// Correct score
    CorrectScore { home_goals: u32, away_goals: u32 },

    /// Double Chance (1X, 12, X2)
    DoubleChance { outcomes: DoubleChanceType },

    /// Half Time / Full Time
    HalfTimeFull { ht_outcome: MatchOutcome, ft_outcome: MatchOutcome },

    /// Asian Handicap
    AsianHandicap { team: String, handicap: f64, is_home: bool },

    /// First/Last goalscorer
    GoalScorer { player_name: String, first: bool },

    /// Clean sheet
    CleanSheet { team: String, is_home: bool },

    /// Win to nil (team wins with clean sheet)
    WinToNil { team: String, is_home: bool },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum MatchOutcome {
    HomeWin,
    Draw,
    AwayWin,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DoubleChanceType {
    HomeOrDraw,   // 1X
    HomeOrAway,   // 12
    DrawOrAway,   // X2
}

/// Soccer team performance metrics
#[derive(Debug, Clone)]
pub struct SoccerTeamStats {
    pub team_id: String,
    pub team_name: String,

    // Overall stats
    pub games_played: u32,
    pub wins: u32,
    pub draws: u32,
    pub losses: u32,
    pub goals_scored: u32,
    pub goals_conceded: u32,
    pub points: u32,
    pub league_position: Option<u32>,

    // Home/Away splits
    pub home_stats: VenueStats,
    pub away_stats: VenueStats,

    // Recent form (last 5 games)
    pub recent_form: Vec<FormResult>,

    // Scoring patterns
    pub avg_goals_scored_per_game: f64,
    pub avg_goals_conceded_per_game: f64,
    pub clean_sheets: u32,
    pub failed_to_score: u32,

    // Advanced metrics
    pub both_teams_scored_percentage: f64,
    pub over_2_5_goals_percentage: f64,
    pub win_percentage: f64,
}

#[derive(Debug, Clone)]
pub struct VenueStats {
    pub games_played: u32,
    pub wins: u32,
    pub draws: u32,
    pub losses: u32,
    pub goals_scored: u32,
    pub goals_conceded: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub enum FormResult {
    Win,
    Draw,
    Loss,
}

impl FormResult {
    pub fn to_string(&self) -> &str {
        match self {
            FormResult::Win => "W",
            FormResult::Draw => "D",
            FormResult::Loss => "L",
        }
    }
}

/// Head-to-head record between two teams
#[derive(Debug, Clone)]
pub struct HeadToHeadRecord {
    pub home_team_id: String,
    pub away_team_id: String,
    pub total_matches: u32,
    pub home_wins: u32,
    pub draws: u32,
    pub away_wins: u32,
    pub avg_goals_per_match: f64,
    pub last_5_results: Vec<HistoricalMatch>,
}

#[derive(Debug, Clone)]
pub struct HistoricalMatch {
    pub date: DateTime<Utc>,
    pub home_team: String,
    pub away_team: String,
    pub home_score: u32,
    pub away_score: u32,
    pub home_team_was_home: bool,
}

/// Soccer match analysis
#[derive(Debug, Clone)]
pub struct SoccerMatchAnalysis {
    pub match_id: String,
    pub home_team: String,
    pub away_team: String,

    // Team stats
    pub home_team_stats: SoccerTeamStats,
    pub away_team_stats: SoccerTeamStats,

    // Head to head
    pub h2h_record: Option<HeadToHeadRecord>,

    // Injuries and suspensions
    pub home_team_missing_players: Vec<String>,
    pub away_team_missing_players: Vec<String>,

    // Calculated probabilities
    pub home_win_probability: f64,
    pub draw_probability: f64,
    pub away_win_probability: f64,

    // Goal expectations
    pub expected_home_goals: f64,
    pub expected_away_goals: f64,
    pub expected_total_goals: f64,

    // Derived probabilities
    pub btts_probability: f64,
    pub over_2_5_probability: f64,
    pub over_1_5_probability: f64,
    pub under_2_5_probability: f64,

    // Form comparison
    pub home_form_points: u32,  // Points from last 5 games
    pub away_form_points: u32,

    // Motivation factors
    pub is_derby: bool,
    pub home_team_fighting_relegation: bool,
    pub away_team_fighting_relegation: bool,
}

impl SoccerMatchAnalysis {
    /// Create a new soccer match analysis
    pub fn new(
        match_id: String,
        home_team: String,
        away_team: String,
        home_team_stats: SoccerTeamStats,
        away_team_stats: SoccerTeamStats,
    ) -> Self {
        Self {
            match_id,
            home_team,
            away_team,
            home_team_stats,
            away_team_stats,
            h2h_record: None,
            home_team_missing_players: Vec::new(),
            away_team_missing_players: Vec::new(),
            home_win_probability: 0.0,
            draw_probability: 0.0,
            away_win_probability: 0.0,
            expected_home_goals: 0.0,
            expected_away_goals: 0.0,
            expected_total_goals: 0.0,
            btts_probability: 0.0,
            over_2_5_probability: 0.0,
            over_1_5_probability: 0.0,
            under_2_5_probability: 0.0,
            home_form_points: 0,
            away_form_points: 0,
            is_derby: false,
            home_team_fighting_relegation: false,
            away_team_fighting_relegation: false,
        }
    }
}

/// Soccer betting option with real analysis
#[derive(Debug, Clone)]
pub struct SoccerBettingOption {
    pub id: String,
    pub match_id: String,
    pub home_team: String,
    pub away_team: String,
    pub bet_type: SoccerBetType,
    pub odds: f64,
    pub calculated_probability: f64,
    pub confidence: f64,
    pub expected_value: f64,
    pub stake_recommendation: f64,
    pub analysis: SoccerMatchAnalysis,
}

impl SoccerBettingOption {
    pub fn new(
        id: String,
        match_id: String,
        home_team: String,
        away_team: String,
        bet_type: SoccerBetType,
        odds: f64,
        analysis: SoccerMatchAnalysis,
    ) -> Self {
        let calculated_probability = Self::calculate_bet_probability(&bet_type, &analysis);
        let confidence = Self::calculate_confidence(calculated_probability, odds);
        let expected_value = Self::calculate_expected_value(calculated_probability, odds);
        let stake_recommendation = Self::calculate_stake(confidence, expected_value);

        Self {
            id,
            match_id,
            home_team,
            away_team,
            bet_type,
            odds,
            calculated_probability,
            confidence,
            expected_value,
            stake_recommendation,
            analysis,
        }
    }

    fn calculate_bet_probability(bet_type: &SoccerBetType, analysis: &SoccerMatchAnalysis) -> f64 {
        match bet_type {
            SoccerBetType::MatchResult { outcome } => {
                match outcome {
                    MatchOutcome::HomeWin => analysis.home_win_probability,
                    MatchOutcome::Draw => analysis.draw_probability,
                    MatchOutcome::AwayWin => analysis.away_win_probability,
                }
            },
            SoccerBetType::BothTeamsToScore { yes } => {
                if *yes {
                    analysis.btts_probability
                } else {
                    1.0 - analysis.btts_probability
                }
            },
            SoccerBetType::OverUnderGoals { line, over } => {
                // Use expected total goals to calculate probability
                if *line == 2.5 {
                    if *over {
                        analysis.over_2_5_probability
                    } else {
                        analysis.under_2_5_probability
                    }
                } else if *line == 1.5 {
                    if *over {
                        analysis.over_1_5_probability
                    } else {
                        1.0 - analysis.over_1_5_probability
                    }
                } else {
                    // Generic calculation based on expected goals
                    Self::calculate_goals_probability(analysis.expected_total_goals, *line, *over)
                }
            },
            SoccerBetType::DoubleChance { outcomes } => {
                match outcomes {
                    DoubleChanceType::HomeOrDraw => {
                        analysis.home_win_probability + analysis.draw_probability
                    },
                    DoubleChanceType::HomeOrAway => {
                        analysis.home_win_probability + analysis.away_win_probability
                    },
                    DoubleChanceType::DrawOrAway => {
                        analysis.draw_probability + analysis.away_win_probability
                    },
                }
            },
            _ => 0.5, // Default for not-yet-implemented bet types
        }
    }

    fn calculate_goals_probability(expected_goals: f64, line: f64, over: bool) -> f64 {
        // Simple Poisson-inspired approximation
        let diff = expected_goals - line;
        let base_prob = 1.0 / (1.0 + (-diff).exp());

        if over {
            base_prob
        } else {
            1.0 - base_prob
        }
    }

    fn calculate_confidence(probability: f64, odds: f64) -> f64 {
        let implied_prob = 1.0 / odds;
        let edge = probability - implied_prob;

        if edge > 0.0 {
            (edge * 10.0).min(1.0)
        } else {
            0.0
        }
    }

    fn calculate_expected_value(probability: f64, odds: f64) -> f64 {
        (probability * (odds - 1.0)) - (1.0 - probability)
    }

    fn calculate_stake(confidence: f64, expected_value: f64) -> f64 {
        if expected_value > 0.0 {
            (confidence * expected_value * 0.5).min(0.05)
        } else {
            0.0
        }
    }

    pub fn is_high_quality(&self) -> bool {
        self.expected_value > 0.0
            && self.confidence > 0.6
            && self.calculated_probability > 0.45
    }
}

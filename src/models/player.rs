use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Player {
    pub id: String,
    pub name: String,
    pub team_id: String,
    pub position: String,
    pub status: PlayerStatus,
    pub stats: PlayerStats,
    pub injury_history: Vec<Injury>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlayerStatus {
    Active,
    Injured,
    Questionable,
    Out,
    DayToDay,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerStats {
    /// Recent game performance metrics (sport-specific)
    pub recent_performance: Vec<f64>,
    /// Average performance over last N games
    pub avg_performance: f64,
    /// Current form indicator (0.0 - 1.0)
    pub form_rating: f64,
    /// Games played this season
    pub games_played: u32,
    /// Last updated timestamp
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Injury {
    pub injury_type: String,
    pub severity: InjurySeverity,
    pub date_occurred: DateTime<Utc>,
    pub expected_return: Option<DateTime<Utc>>,
    pub status: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum InjurySeverity {
    Minor,
    Moderate,
    Severe,
}

impl Player {
    /// Calculate impact score based on injury and form
    pub fn impact_score(&self) -> f64 {
        let status_modifier = match self.status {
            PlayerStatus::Active => 1.0,
            PlayerStatus::DayToDay => 0.8,
            PlayerStatus::Questionable => 0.5,
            PlayerStatus::Injured | PlayerStatus::Out => 0.0,
        };

        self.stats.form_rating * status_modifier
    }

    pub fn is_available(&self) -> bool {
        matches!(self.status, PlayerStatus::Active | PlayerStatus::DayToDay)
    }
}

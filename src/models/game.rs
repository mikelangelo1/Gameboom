use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use super::Sport;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Game {
    pub id: String,
    pub sport: Sport,
    pub home_team: Team,
    pub away_team: Team,
    pub scheduled_time: DateTime<Utc>,
    pub venue: String,
    pub weather: Option<WeatherConditions>,
    pub status: GameStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Team {
    pub id: String,
    pub name: String,
    pub win_rate: f64,
    pub recent_form: Vec<GameResult>,
    pub player_ids: Vec<String>,
    /// Home/away specific stats
    pub home_record: Record,
    pub away_record: Record,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Record {
    pub wins: u32,
    pub losses: u32,
    pub win_percentage: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum GameResult {
    Win,
    Loss,
    Draw,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WeatherConditions {
    pub temperature: f64,
    pub precipitation: f64,
    pub wind_speed: f64,
    pub conditions: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum GameStatus {
    Scheduled,
    InProgress,
    Completed,
    Postponed,
    Cancelled,
}

impl Game {
    /// Determine if game is valid for analysis
    pub fn is_analyzable(&self) -> bool {
        self.status == GameStatus::Scheduled
    }

    /// Get home field advantage factor
    pub fn home_advantage(&self) -> f64 {
        self.home_team.home_record.win_percentage - self.away_team.away_record.win_percentage
    }
}

use chrono::{DateTime, Utc};

#[derive(Debug, Clone)]
pub struct DbTeam {
    pub id: String,
    pub name: String,
    pub sport: String,
    pub league: Option<String>,
    pub wins: i32,
    pub losses: i32,
    pub win_rate: f64,
    pub home_wins: i32,
    pub home_losses: i32,
    pub away_wins: i32,
    pub away_losses: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct DbPlayer {
    pub id: String,
    pub name: String,
    pub team_id: Option<String>,
    pub position: Option<String>,
    pub status: String,
    pub sport: String,
    pub avg_performance: f64,
    pub form_rating: f64,
    pub games_played: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct DbGame {
    pub id: String,
    pub sport: String,
    pub home_team_id: String,
    pub away_team_id: String,
    pub scheduled_time: DateTime<Utc>,
    pub venue: Option<String>,
    pub status: String,
    pub home_score: Option<i32>,
    pub away_score: Option<i32>,
    pub temperature: Option<f64>,
    pub precipitation: Option<f64>,
    pub wind_speed: Option<f64>,
    pub weather_conditions: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct DbOdds {
    pub id: i64,
    pub game_id: String,
    pub bookmaker: String,
    pub market_type: String,
    pub selection: Option<String>,
    pub odds_value: f64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct DbInjury {
    pub id: i64,
    pub player_id: String,
    pub injury_type: String,
    pub severity: String,
    pub date_occurred: DateTime<Utc>,
    pub expected_return: Option<DateTime<Utc>>,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

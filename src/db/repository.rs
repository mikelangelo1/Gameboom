use sqlx::{SqlitePool, Row};
use anyhow::Result;
use chrono::{DateTime, Utc};
use super::models::*;

pub struct Repository {
    pool: SqlitePool,
}

impl Repository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    // ===== Team Operations =====

    pub async fn insert_team(&self, team: &DbTeam) -> Result<()> {
        sqlx::query(
            r#"
            INSERT INTO teams (id, name, sport, league, wins, losses, win_rate,
                             home_wins, home_losses, away_wins, away_losses, updated_at)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(id) DO UPDATE SET
                name = excluded.name,
                wins = excluded.wins,
                losses = excluded.losses,
                win_rate = excluded.win_rate,
                home_wins = excluded.home_wins,
                home_losses = excluded.home_losses,
                away_wins = excluded.away_wins,
                away_losses = excluded.away_losses,
                updated_at = excluded.updated_at
            "#
        )
        .bind(&team.id)
        .bind(&team.name)
        .bind(&team.sport)
        .bind(&team.league)
        .bind(team.wins)
        .bind(team.losses)
        .bind(team.win_rate)
        .bind(team.home_wins)
        .bind(team.home_losses)
        .bind(team.away_wins)
        .bind(team.away_losses)
        .bind(team.updated_at)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn get_team(&self, id: &str) -> Result<Option<DbTeam>> {
        let row = sqlx::query("SELECT * FROM teams WHERE id = ?")
            .bind(id)
            .fetch_optional(&self.pool)
            .await?;

        Ok(row.map(|r| DbTeam {
            id: r.get("id"),
            name: r.get("name"),
            sport: r.get("sport"),
            league: r.get("league"),
            wins: r.get("wins"),
            losses: r.get("losses"),
            win_rate: r.get("win_rate"),
            home_wins: r.get("home_wins"),
            home_losses: r.get("home_losses"),
            away_wins: r.get("away_wins"),
            away_losses: r.get("away_losses"),
            created_at: r.get("created_at"),
            updated_at: r.get("updated_at"),
        }))
    }

    pub async fn get_teams_by_sport(&self, sport: &str) -> Result<Vec<DbTeam>> {
        let rows = sqlx::query("SELECT * FROM teams WHERE sport = ?")
            .bind(sport)
            .fetch_all(&self.pool)
            .await?;

        Ok(rows.into_iter().map(|r| DbTeam {
            id: r.get("id"),
            name: r.get("name"),
            sport: r.get("sport"),
            league: r.get("league"),
            wins: r.get("wins"),
            losses: r.get("losses"),
            win_rate: r.get("win_rate"),
            home_wins: r.get("home_wins"),
            home_losses: r.get("home_losses"),
            away_wins: r.get("away_wins"),
            away_losses: r.get("away_losses"),
            created_at: r.get("created_at"),
            updated_at: r.get("updated_at"),
        }).collect())
    }

    // ===== Player Operations =====

    pub async fn insert_player(&self, player: &DbPlayer) -> Result<()> {
        sqlx::query(
            r#"
            INSERT INTO players (id, name, team_id, position, status, sport,
                               avg_performance, form_rating, games_played, updated_at)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(id) DO UPDATE SET
                name = excluded.name,
                team_id = excluded.team_id,
                position = excluded.position,
                status = excluded.status,
                avg_performance = excluded.avg_performance,
                form_rating = excluded.form_rating,
                games_played = excluded.games_played,
                updated_at = excluded.updated_at
            "#
        )
        .bind(&player.id)
        .bind(&player.name)
        .bind(&player.team_id)
        .bind(&player.position)
        .bind(&player.status)
        .bind(&player.sport)
        .bind(player.avg_performance)
        .bind(player.form_rating)
        .bind(player.games_played)
        .bind(player.updated_at)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn get_player(&self, id: &str) -> Result<Option<DbPlayer>> {
        let row = sqlx::query("SELECT * FROM players WHERE id = ?")
            .bind(id)
            .fetch_optional(&self.pool)
            .await?;

        Ok(row.map(|r| DbPlayer {
            id: r.get("id"),
            name: r.get("name"),
            team_id: r.get("team_id"),
            position: r.get("position"),
            status: r.get("status"),
            sport: r.get("sport"),
            avg_performance: r.get("avg_performance"),
            form_rating: r.get("form_rating"),
            games_played: r.get("games_played"),
            created_at: r.get("created_at"),
            updated_at: r.get("updated_at"),
        }))
    }

    pub async fn get_players_by_team(&self, team_id: &str) -> Result<Vec<DbPlayer>> {
        let rows = sqlx::query("SELECT * FROM players WHERE team_id = ?")
            .bind(team_id)
            .fetch_all(&self.pool)
            .await?;

        Ok(rows.into_iter().map(|r| DbPlayer {
            id: r.get("id"),
            name: r.get("name"),
            team_id: r.get("team_id"),
            position: r.get("position"),
            status: r.get("status"),
            sport: r.get("sport"),
            avg_performance: r.get("avg_performance"),
            form_rating: r.get("form_rating"),
            games_played: r.get("games_played"),
            created_at: r.get("created_at"),
            updated_at: r.get("updated_at"),
        }).collect())
    }

    pub async fn search_players(&self, name: &str) -> Result<Vec<DbPlayer>> {
        let pattern = format!("%{}%", name);
        let rows = sqlx::query("SELECT * FROM players WHERE name LIKE ? LIMIT 20")
            .bind(&pattern)
            .fetch_all(&self.pool)
            .await?;

        Ok(rows.into_iter().map(|r| DbPlayer {
            id: r.get("id"),
            name: r.get("name"),
            team_id: r.get("team_id"),
            position: r.get("position"),
            status: r.get("status"),
            sport: r.get("sport"),
            avg_performance: r.get("avg_performance"),
            form_rating: r.get("form_rating"),
            games_played: r.get("games_played"),
            created_at: r.get("created_at"),
            updated_at: r.get("updated_at"),
        }).collect())
    }

    // ===== Game Operations =====

    pub async fn insert_game(&self, game: &DbGame) -> Result<()> {
        sqlx::query(
            r#"
            INSERT INTO games (id, sport, home_team_id, away_team_id, scheduled_time,
                             venue, status, home_score, away_score, temperature,
                             precipitation, wind_speed, weather_conditions, updated_at)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(id) DO UPDATE SET
                status = excluded.status,
                home_score = excluded.home_score,
                away_score = excluded.away_score,
                temperature = excluded.temperature,
                precipitation = excluded.precipitation,
                wind_speed = excluded.wind_speed,
                weather_conditions = excluded.weather_conditions,
                updated_at = excluded.updated_at
            "#
        )
        .bind(&game.id)
        .bind(&game.sport)
        .bind(&game.home_team_id)
        .bind(&game.away_team_id)
        .bind(game.scheduled_time)
        .bind(&game.venue)
        .bind(&game.status)
        .bind(game.home_score)
        .bind(game.away_score)
        .bind(game.temperature)
        .bind(game.precipitation)
        .bind(game.wind_speed)
        .bind(&game.weather_conditions)
        .bind(game.updated_at)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn get_game(&self, id: &str) -> Result<Option<DbGame>> {
        let row = sqlx::query("SELECT * FROM games WHERE id = ?")
            .bind(id)
            .fetch_optional(&self.pool)
            .await?;

        Ok(row.map(|r| DbGame {
            id: r.get("id"),
            sport: r.get("sport"),
            home_team_id: r.get("home_team_id"),
            away_team_id: r.get("away_team_id"),
            scheduled_time: r.get("scheduled_time"),
            venue: r.get("venue"),
            status: r.get("status"),
            home_score: r.get("home_score"),
            away_score: r.get("away_score"),
            temperature: r.get("temperature"),
            precipitation: r.get("precipitation"),
            wind_speed: r.get("wind_speed"),
            weather_conditions: r.get("weather_conditions"),
            created_at: r.get("created_at"),
            updated_at: r.get("updated_at"),
        }))
    }

    pub async fn get_upcoming_games(&self, sport: &str, days: i64) -> Result<Vec<DbGame>> {
        let now = Utc::now();
        let future = now + chrono::Duration::days(days);

        let rows = sqlx::query(
            r#"
            SELECT * FROM games
            WHERE sport = ?
            AND scheduled_time BETWEEN ? AND ?
            AND status = 'Scheduled'
            ORDER BY scheduled_time ASC
            "#
        )
        .bind(sport)
        .bind(now)
        .bind(future)
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(|r| DbGame {
            id: r.get("id"),
            sport: r.get("sport"),
            home_team_id: r.get("home_team_id"),
            away_team_id: r.get("away_team_id"),
            scheduled_time: r.get("scheduled_time"),
            venue: r.get("venue"),
            status: r.get("status"),
            home_score: r.get("home_score"),
            away_score: r.get("away_score"),
            temperature: r.get("temperature"),
            precipitation: r.get("precipitation"),
            wind_speed: r.get("wind_speed"),
            weather_conditions: r.get("weather_conditions"),
            created_at: r.get("created_at"),
            updated_at: r.get("updated_at"),
        }).collect())
    }

    // ===== Odds Operations =====

    pub async fn insert_odds(&self, game_id: &str, bookmaker: &str, market_type: &str,
                             selection: Option<&str>, odds_value: f64) -> Result<()> {
        sqlx::query(
            r#"
            INSERT INTO odds (game_id, bookmaker, market_type, selection, odds_value)
            VALUES (?, ?, ?, ?, ?)
            "#
        )
        .bind(game_id)
        .bind(bookmaker)
        .bind(market_type)
        .bind(selection)
        .bind(odds_value)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn get_odds_for_game(&self, game_id: &str) -> Result<Vec<DbOdds>> {
        let rows = sqlx::query("SELECT * FROM odds WHERE game_id = ? ORDER BY created_at DESC")
            .bind(game_id)
            .fetch_all(&self.pool)
            .await?;

        Ok(rows.into_iter().map(|r| DbOdds {
            id: r.get("id"),
            game_id: r.get("game_id"),
            bookmaker: r.get("bookmaker"),
            market_type: r.get("market_type"),
            selection: r.get("selection"),
            odds_value: r.get("odds_value"),
            created_at: r.get("created_at"),
            updated_at: r.get("updated_at"),
        }).collect())
    }

    // ===== Injury Operations =====

    pub async fn insert_injury(&self, player_id: &str, injury_type: &str,
                               severity: &str, date_occurred: DateTime<Utc>,
                               expected_return: Option<DateTime<Utc>>) -> Result<()> {
        sqlx::query(
            r#"
            INSERT INTO injuries (player_id, injury_type, severity, date_occurred, expected_return)
            VALUES (?, ?, ?, ?, ?)
            "#
        )
        .bind(player_id)
        .bind(injury_type)
        .bind(severity)
        .bind(date_occurred)
        .bind(expected_return)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn get_player_injuries(&self, player_id: &str) -> Result<Vec<DbInjury>> {
        let rows = sqlx::query("SELECT * FROM injuries WHERE player_id = ? ORDER BY date_occurred DESC")
            .bind(player_id)
            .fetch_all(&self.pool)
            .await?;

        Ok(rows.into_iter().map(|r| DbInjury {
            id: r.get("id"),
            player_id: r.get("player_id"),
            injury_type: r.get("injury_type"),
            severity: r.get("severity"),
            date_occurred: r.get("date_occurred"),
            expected_return: r.get("expected_return"),
            status: r.get("status"),
            created_at: r.get("created_at"),
            updated_at: r.get("updated_at"),
        }).collect())
    }

    // ===== Logging =====

    pub async fn log_api_fetch(&self, api_source: &str, endpoint: &str,
                                sport: Option<&str>, success: bool,
                                error_message: Option<&str>) -> Result<()> {
        sqlx::query(
            r#"
            INSERT INTO api_fetch_log (api_source, endpoint, sport, success, error_message)
            VALUES (?, ?, ?, ?, ?)
            "#
        )
        .bind(api_source)
        .bind(endpoint)
        .bind(sport)
        .bind(success)
        .bind(error_message)
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}

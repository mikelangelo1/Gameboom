use clap::{Parser, Subcommand};
use crate::models::Sport;

#[derive(Parser, Debug)]
#[command(name = "gameboom")]
#[command(author, version, about = "CLI-based sports betting analysis engine", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,

    /// Enable verbose logging
    #[arg(short, long, global = true)]
    pub verbose: bool,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Analyze upcoming games for a specific sport
    Analyze {
        /// Sport to analyze (basketball, football, soccer, baseball, hockey)
        #[arg(short, long)]
        sport: Option<String>,

        /// Analyze all sports
        #[arg(short, long)]
        all: bool,

        /// Number of days to look ahead
        #[arg(short, long, default_value = "7")]
        days: u32,
    },

    /// Get player information and status
    Player {
        /// Player name or ID to search
        #[arg(short, long)]
        name: String,

        /// Show injury history
        #[arg(short, long)]
        injuries: bool,

        /// Show performance stats
        #[arg(short, long)]
        stats: bool,
    },

    /// Generate top betting options
    Generate {
        /// Minimum probability threshold (0.0-1.0)
        #[arg(short = 'p', long, default_value = "0.55")]
        min_probability: f64,

        /// Minimum confidence threshold (0.0-1.0)
        #[arg(short = 'c', long, default_value = "0.7")]
        min_confidence: f64,

        /// Maximum number of options to return
        #[arg(short = 'l', long, default_value = "100")]
        limit: usize,

        /// Filter by sport
        #[arg(short = 's', long)]
        sport: Option<String>,
    },

    /// Place bets on selected options
    Place {
        /// Betting option IDs to place (comma-separated)
        #[arg(short, long)]
        options: String,

        /// Dry run (simulate without placing)
        #[arg(short, long)]
        dry_run: bool,
    },

    /// Fetch and store betting odds
    FetchOdds {
        /// Sport to fetch odds for
        #[arg(short, long)]
        sport: Option<String>,

        /// Fetch odds for all sports
        #[arg(short, long)]
        all: bool,
    },

    /// Generate daily multi-bet slip with comprehensive analysis
    DailySlip {
        /// Date for the slip (YYYY-MM-DD), defaults to today
        #[arg(short, long)]
        date: Option<String>,

        /// Minimum probability threshold (default: 0.40 for 40%)
        #[arg(short = 'p', long, default_value = "0.40")]
        min_probability: f64,

        /// Maximum number of games in combinations (default: 30)
        #[arg(short = 'm', long, default_value = "30")]
        max_games: usize,

        /// Output file path
        #[arg(short = 'o', long, default_value = "betting_slip.txt")]
        output: String,
    },

    /// View current betting strategy configuration
    Strategy {
        /// Show current strategy
        #[arg(short, long)]
        show: bool,

        /// Update bankroll amount
        #[arg(short, long)]
        bankroll: Option<f64>,
    },

    /// Analyze soccer matches with REAL analysis (Poisson, form, H2H, goals stats)
    SoccerAnalyze {
        /// Start date for analysis (YYYY-MM-DD), defaults to today
        #[arg(short, long)]
        date: Option<String>,

        /// Number of days to analyze (default: 1 day)
        #[arg(long, default_value = "1")]
        days: u32,

        /// Minimum probability threshold (0.0-1.0)
        #[arg(short = 'p', long, default_value = "0.40")]
        min_probability: f64,

        /// Output file path
        #[arg(short = 'o', long, default_value = "soccer_analysis.txt")]
        output: String,
    },
}

impl Cli {
    pub fn parse_sport(sport_str: &str) -> anyhow::Result<Sport> {
        match sport_str.to_lowercase().as_str() {
            "basketball" => Ok(Sport::Basketball),
            "football" => Ok(Sport::Football),
            "soccer" => Ok(Sport::Soccer),
            "baseball" => Ok(Sport::Baseball),
            "hockey" => Ok(Sport::Hockey),
            _ => Err(anyhow::anyhow!("Unknown sport: {}", sport_str)),
        }
    }
}

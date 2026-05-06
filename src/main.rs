use clap::Parser;
use gameboom::cli::{Cli, Commands};
use gameboom::{Database, data::DataAggregator};
use tracing_subscriber;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Load environment variables
    dotenv::dotenv().ok();

    // Initialize logging
    tracing_subscriber::fmt::init();

    // Initialize database
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "sqlite:gameboom.db".to_string());

    let db = Database::new(&database_url).await?;
    db.init().await?;

    tracing::info!("Database initialized");

    // Parse command-line arguments
    let cli = Cli::parse();

    if cli.verbose {
        tracing::info!("Verbose mode enabled");
    }

    // Create data aggregator
    let aggregator = DataAggregator::new(&db);

    // Handle commands
    match cli.command {
        Commands::Analyze { sport, all, days } => {
            handle_analyze(sport, all, days, &aggregator).await?;
        }
        Commands::Player { name, injuries, stats } => {
            handle_player(name, injuries, stats, &aggregator).await?;
        }
        Commands::Generate { min_probability, min_confidence, limit, sport } => {
            handle_generate(min_probability, min_confidence, limit, sport, &db).await?;
        }
        Commands::Place { options, dry_run } => {
            handle_place(options, dry_run).await?;
        }
        Commands::FetchOdds { sport, all } => {
            handle_fetch_odds(sport, all, &aggregator).await?;
        }
        Commands::DailySlip { date, min_probability, max_games, output } => {
            handle_daily_slip(date, min_probability, max_games, output, &db).await?;
        }
        Commands::Strategy { show, bankroll } => {
            handle_strategy(show, bankroll).await?;
        }
        Commands::SoccerAnalyze { date, days, min_probability, output } => {
            handle_soccer_analyze(date, days, min_probability, output, &db).await?;
        }
    }

    // Clean shutdown
    db.close().await;

    Ok(())
}

async fn handle_analyze(sport: Option<String>, all: bool, days: u32, aggregator: &DataAggregator) -> anyhow::Result<()> {
    println!("Analyzing games...\n");

    let sports_to_analyze = if all {
        gameboom::Sport::all()
    } else if let Some(sport_str) = sport {
        vec![Cli::parse_sport(&sport_str)?]
    } else {
        return Err(anyhow::anyhow!("Must specify --sport or --all"));
    };

    for sport in sports_to_analyze {
        println!("=== {} ===", sport);

        match aggregator.fetch_upcoming_games(sport, days).await {
            Ok(games) => {
                println!("Found {} upcoming games:", games.len());
                for (i, game) in games.iter().enumerate().take(10) {
                    println!("  {}. {} vs {} - {}",
                        i + 1,
                        game.home_team.name,
                        game.away_team.name,
                        game.scheduled_time.format("%Y-%m-%d %H:%M")
                    );
                }
                if games.len() > 10 {
                    println!("  ... and {} more", games.len() - 10);
                }
            },
            Err(e) => {
                println!("  Error fetching games: {}", e);
            }
        }
        println!();
    }

    Ok(())
}

async fn handle_player(name: String, injuries: bool, stats: bool, aggregator: &DataAggregator) -> anyhow::Result<()> {
    println!("Searching for player: {}\n", name);

    match aggregator.search_player(&name).await {
        Ok(players) => {
            if players.is_empty() {
                println!("No players found matching '{}'", name);
            } else {
                println!("Found {} player(s):", players.len());
                for (i, player) in players.iter().enumerate().take(10) {
                    println!("\n{}. {}", i + 1, player.name);
                    println!("   Team: {}", player.team_id);
                    println!("   Position: {}", player.position);
                    println!("   Status: {:?}", player.status);

                    if stats {
                        println!("   Stats:");
                        println!("     - Form Rating: {:.2}", player.stats.form_rating);
                        println!("     - Games Played: {}", player.stats.games_played);
                    }

                    if injuries && !player.injury_history.is_empty() {
                        println!("   Recent Injuries: {}", player.injury_history.len());
                    }
                }
            }
        },
        Err(e) => {
            println!("Error searching for player: {}", e);
        }
    }

    Ok(())
}

async fn handle_generate(
    min_probability: f64,
    min_confidence: f64,
    limit: usize,
    sport: Option<String>,
    db: &Database,
) -> anyhow::Result<()> {
    use gameboom::betting::generator::BettingOptionGenerator;

    println!("Generating betting options...\n");
    println!("Parameters:");
    println!("  Min probability: {:.1}%", min_probability * 100.0);
    println!("  Min confidence: {:.1}%", min_confidence * 100.0);
    println!("  Max options: {}\n", limit);

    let generator = BettingOptionGenerator::new(db);

    let sports_to_analyze = if let Some(sport_str) = sport {
        vec![Cli::parse_sport(&sport_str)?]
    } else {
        gameboom::Sport::all()
    };

    let mut all_options = Vec::new();

    for sport in sports_to_analyze {
        println!("=== {} ===", sport);

        match generator.generate_options(sport, min_probability, min_confidence).await {
            Ok(mut options) => {
                println!("Found {} potential bets", options.len());

                // Sort by expected value (best first)
                options.sort_by(|a, b| {
                    b.expected_value.partial_cmp(&a.expected_value)
                        .unwrap_or(std::cmp::Ordering::Equal)
                });

                all_options.extend(options);
            },
            Err(e) => {
                println!("Error generating options: {}", e);
            }
        }
        println!();
    }

    // Sort all options and take top N
    all_options.sort_by(|a, b| {
        b.expected_value.partial_cmp(&a.expected_value)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    let top_options: Vec<_> = all_options.into_iter().take(limit).collect();

    if top_options.is_empty() {
        println!("No betting options found matching your criteria.");
        println!("\nTips:");
        println!("  - Lower min_probability or min_confidence thresholds");
        println!("  - Fetch odds first: cargo run -- fetch-odds --all");
        return Ok(());
    }

    println!("╔═══════════════════════════════════════════════════════════╗");
    println!("║          TOP {} BETTING OPTIONS                          ║", top_options.len().min(limit));
    println!("╚═══════════════════════════════════════════════════════════╝\n");

    for (i, option) in top_options.iter().enumerate() {
        println!("{}. {:?}", i + 1, option.bet_type);
        println!("   Odds: {:.2}", option.odds);
        println!("   Probability: {:.1}%", option.probability * 100.0);
        println!("   Confidence: {:.1}%", option.confidence * 100.0);
        println!("   Expected Value: {:.2}%", option.expected_value * 100.0);
        println!("   Recommended Stake: {:.1}% of bankroll", option.stake_recommendation * 100.0);
        println!();
    }

    println!("Total options: {} | Displayed: {}", top_options.len(), top_options.len().min(10));

    Ok(())
}

async fn handle_place(options: String, dry_run: bool) -> anyhow::Result<()> {
    let option_ids: Vec<&str> = options.split(',').collect();

    if dry_run {
        println!("DRY RUN: Would place {} bets", option_ids.len());
    } else {
        println!("Placing {} bets", option_ids.len());
    }

    for id in option_ids {
        println!("  - Option ID: {}", id.trim());
    }

    println!("\nNote: Bet placement not yet implemented.");
    Ok(())
}

async fn handle_strategy(show: bool, bankroll: Option<f64>) -> anyhow::Result<()> {
    use gameboom::models::betting::BettingStrategy;

    let strategy = BettingStrategy::default();

    if show {
        println!("Current Betting Strategy:");
        println!("  Total bankroll: ${:.2}", strategy.total_bankroll);
        println!("  Max stake per bet: ${:.2}", strategy.max_stake_per_bet);
        println!("  Min probability: {:.2}", strategy.min_probability);
        println!("  Min confidence: {:.2}", strategy.min_confidence);
        println!("  Max concurrent bets: {}", strategy.max_concurrent_bets);
    }

    if let Some(new_bankroll) = bankroll {
        println!("Updating bankroll to: ${:.2}", new_bankroll);
        println!("Note: Configuration persistence not yet implemented.");
    }

    Ok(())
}

async fn handle_fetch_odds(sport: Option<String>, all: bool, aggregator: &DataAggregator) -> anyhow::Result<()> {
    println!("Fetching betting odds...\n");

    let sports_to_fetch = if all {
        gameboom::Sport::all()
    } else if let Some(sport_str) = sport {
        vec![Cli::parse_sport(&sport_str)?]
    } else {
        return Err(anyhow::anyhow!("Must specify --sport or --all"));
    };

    for sport in sports_to_fetch {
        println!("=== {} ===", sport);

        match aggregator.fetch_odds_for_sport(sport).await {
            Ok(count) => {
                println!("✓ Stored {} odds entries for {}", count, sport);
            },
            Err(e) => {
                println!("✗ Error fetching odds for {}: {}", sport, e);
                if e.to_string().contains("API key") || e.to_string().contains("401") {
                    println!("\nNote: You need a valid API key from https://the-odds-api.com");
                    println!("Set it in your .env file: ODDS_API_KEY=your_key_here");
                    break;
                }
            }
        }
        println!();
    }

    Ok(())
}

async fn handle_daily_slip(
    date: Option<String>,
    min_probability: f64,
    max_games: usize,
    output: String,
    db: &Database,
) -> anyhow::Result<()> {
    use gameboom::betting::multibet::MultiBetGenerator;
    use gameboom::betting::report::ReportGenerator;
    use chrono::{DateTime, Utc, NaiveDate};

    println!("Generating daily multi-bet slip...\n");

    // Parse date or use today
    let target_date: DateTime<Utc> = if let Some(date_str) = date {
        let naive_date = NaiveDate::parse_from_str(&date_str, "%Y-%m-%d")
            .map_err(|e| anyhow::anyhow!("Invalid date format '{}': {}. Use YYYY-MM-DD", date_str, e))?;
        naive_date.and_hms_opt(12, 0, 0)
            .unwrap()
            .and_utc()
    } else {
        Utc::now()
    };

    println!("Target date: {}", target_date.format("%Y-%m-%d"));
    println!("Min probability: {:.1}%", min_probability * 100.0);
    println!("Max games in combinations: {}", max_games);
    println!("Output file: {}\n", output);

    // Generate multi-bet slips
    let generator = MultiBetGenerator::new(db);

    println!("Analyzing games and generating combinations...");
    let slips = generator.generate_daily_slips(target_date, min_probability, max_games).await?;

    if slips.is_empty() {
        println!("\n❌ No betting opportunities found for {} with {:.1}% minimum probability.",
            target_date.format("%Y-%m-%d"),
            min_probability * 100.0
        );
        println!("\nSuggestions:");
        println!("  1. Fetch latest odds: cargo run -- fetch-odds --all");
        println!("  2. Lower the probability threshold (e.g., -p 0.75)");
        println!("  3. Try a different date");
        return Ok(());
    }

    println!("✓ Found {} betting opportunities\n", slips.len());

    // Generate report
    println!("Creating production report...");
    let report_path = ReportGenerator::generate_daily_report(&slips, target_date, &output)?;

    println!("\n╔════════════════════════════════════════════════════════════════════════════╗");
    println!("║                         REPORT GENERATED SUCCESSFULLY                      ║");
    println!("╚════════════════════════════════════════════════════════════════════════════╝\n");

    // Display summary
    let very_safe = slips.iter().filter(|s| s.combined_probability >= 0.85).count();
    let safe = slips.iter().filter(|s| s.combined_probability >= 0.80 && s.combined_probability < 0.85).count();
    let multibets = slips.iter().filter(|s| s.selections.len() > 1).count();

    println!("📊 SUMMARY:");
    println!("  Total opportunities: {}", slips.len());
    println!("  Very Safe (85%+): {}", very_safe);
    println!("  Safe (80-85%): {}", safe);
    println!("  Multi-bet combinations: {}", multibets);
    println!("\n📄 Full report saved to: {}", report_path);
    println!("\n💡 Open the file to see detailed analysis and recommendations.");

    Ok(())
}

async fn handle_soccer_analyze(
    date: Option<String>,
    days: u32,
    min_probability: f64,
    output: String,
    db: &Database,
) -> anyhow::Result<()> {
    use gameboom::betting::soccer_engine::SoccerBettingEngine;
    use gameboom::betting::soccer_report::SoccerReportGenerator;
    use gameboom::data::DataAggregator;
    use chrono::{DateTime, Utc, NaiveDate, Duration};

    println!("⚽ REAL SOCCER ANALYSIS ENGINE\n");
    println!("Using Poisson distribution, team statistics, and form analysis");
    println!("NOT fake probability calculations!\n");

    // Parse start date or use today
    let start_date: DateTime<Utc> = if let Some(date_str) = date {
        let naive_date = NaiveDate::parse_from_str(&date_str, "%Y-%m-%d")
            .map_err(|e| anyhow::anyhow!("Invalid date format '{}': {}. Use YYYY-MM-DD", date_str, e))?;
        naive_date.and_hms_opt(0, 0, 0)
            .unwrap()
            .and_utc()
    } else {
        Utc::now()
    };

    let end_date = start_date + Duration::days(days as i64);

    println!("Date range: {} to {}",
        start_date.format("%Y-%m-%d"),
        end_date.format("%Y-%m-%d")
    );
    println!("Min probability: {:.1}%", min_probability * 100.0);
    println!("Output file: {}\n", output);

    // Auto-refresh: Fetch latest odds before analysis
    println!("🔄 Fetching latest soccer odds from multiple bookmakers...");
    let aggregator = DataAggregator::new(db);
    match aggregator.fetch_odds_for_sport(gameboom::Sport::Soccer).await {
        Ok(count) => {
            println!("✓ Updated database with {} odds entries\n", count);
        },
        Err(e) => {
            println!("⚠️  Warning: Could not fetch latest odds: {}", e);
            println!("   Proceeding with existing data in database...\n");
        }
    }

    // Create soccer betting engine
    let engine = SoccerBettingEngine::new(db);

    println!("Analyzing soccer matches with REAL statistics...");
    let options = engine.generate_date_range_options(start_date, end_date, min_probability).await?;

    if options.is_empty() {
        println!("\n❌ No soccer betting opportunities found for {} to {}.",
            start_date.format("%Y-%m-%d"),
            end_date.format("%Y-%m-%d")
        );
        println!("\nSuggestions:");
        println!("  1. Fetch latest odds: cargo run -- fetch-odds --sport soccer");
        println!("  2. Lower the probability threshold (e.g., -p 0.30)");
        println!("  3. Try a different date range");
        return Ok(());
    }

    println!("✓ Found {} soccer betting opportunities\n", options.len());

    // Generate comprehensive report
    println!("Creating professional soccer analysis report...");
    let report_path = SoccerReportGenerator::generate_report(&options, start_date, &output)?;

    println!("\n╔════════════════════════════════════════════════════════════════════════════╗");
    println!("║                    SOCCER ANALYSIS COMPLETE                                ║");
    println!("╚════════════════════════════════════════════════════════════════════════════╝\n");

    // Display summary
    let high_value = options.iter().filter(|o| o.expected_value > 0.15).count();
    let medium_value = options.iter().filter(|o| o.expected_value > 0.05 && o.expected_value <= 0.15).count();

    println!("📊 ANALYSIS SUMMARY:");
    println!("  Total opportunities: {}", options.len());
    println!("  High Value (15%+ EV): {}", high_value);
    println!("  Medium Value (5-15% EV): {}", medium_value);
    println!("\n📄 Full report with REAL analysis saved to: {}", report_path);
    println!("\n💡 Open the file to see:");
    println!("  ✓ Poisson-based match probabilities");
    println!("  ✓ Expected goals calculations");
    println!("  ✓ Team form analysis (last 5 games)");
    println!("  ✓ Home/Away performance splits");
    println!("  ✓ BTTS and Over/Under probabilities");

    Ok(())
}

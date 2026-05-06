# GameBoom ⚽🏀🏈

A CLI-based sports betting analysis engine written in Rust that performs critical analysis of upcoming games across multiple sports leagues using real statistical models and probability calculations.

## Overview

GameBoom evaluates player conditions (injuries, performance, form) and other game-affecting factors to identify high-probability betting options. The engine uses **Poisson distribution**, **team statistics**, **form analysis**, and **head-to-head records** to calculate real probabilities - not fake estimations.

## Features

- **Multi-Sport Analysis**: Supports Basketball, Football (American), Soccer, Baseball, and Hockey
- **Real Soccer Analysis**:
  - Poisson distribution-based match probabilities
  - Expected goals calculations
  - Team form analysis (last 5 games)
  - Home/Away performance splits
  - BTTS and Over/Under probabilities
  - Multiple betting markets (Match Result, Over/Under, BTTS, Double Chance)
- **Player Tracking**: Monitors injuries, performance metrics, and current form
- **Probability Engine**: Advanced statistical models for game outcome predictions
- **Betting Optimization**: Kelly Criterion-based stake sizing and Expected Value calculations
- **Multi-Bet Generation**: Generate optimized accumulator slips with combined probabilities
- **Date Range Analysis**: Analyze games for single days or extended periods (e.g., next 2 weeks)
- **CLI Interface**: Easy-to-use command-line interface for all operations

## Installation

### Prerequisites

- Rust 1.70+ ([Install Rust](https://rustup.rs/))
- SQLite3
- The Odds API key (get from https://the-odds-api.com)

### Setup

1. Clone the repository:
```bash
git clone git@github.com:mikelangelo1/Gameboom.git
cd gameboom
```

2. Create a `.env` file:
```bash
cp .env.example .env
```

3. Add your API key to `.env`:
```
ODDS_API_KEY=your_api_key_here
DATABASE_URL=sqlite:gameboom.db
```

4. Build the project:
```bash
cargo build --release
```

The binary will be available at `target/release/gameboom`

## Usage

### Soccer Analysis (Recommended)

**Analyze soccer matches with REAL statistics:**

```bash
# Analyze today's matches
cargo run -- soccer-analyze --min-probability 0.40

# Analyze next 2 weeks of matches
cargo run -- soccer-analyze --days 14 --min-probability 0.40 --output soccer_2weeks.txt

# Analyze specific date range
cargo run -- soccer-analyze --date 2026-04-18 --days 7 --min-probability 0.35

# Lower probability threshold for more options
cargo run -- soccer-analyze --days 14 --min-probability 0.30
```

**What you get:**
- Match result probabilities (Home/Draw/Away)
- Expected goals for each team
- Recent form analysis (W-D-L with points)
- Team statistics (avg goals scored/conceded, home/away splits)
- Special markets (BTTS, Over/Under 1.5, Over/Under 2.5)
- Recommended bets with odds, probability, Expected Value %, and stake %
- Multiple betting options per match

### Fetch Odds Data

**Important:** Always fetch latest odds before analysis:

```bash
# Fetch soccer odds
cargo run -- fetch-odds --sport soccer

# Fetch all sports
cargo run -- fetch-odds --all
```

### Generate Multi-Bet Slips

Generate daily accumulator slips:

```bash
# Generate for today
cargo run -- daily-slip --min-probability 0.80 --max-games 30

# Generate for specific date
cargo run -- daily-slip --date 2026-04-18 --min-probability 0.75
```

### Analyze Games (General)

Analyze upcoming games for a specific sport:

```bash
cargo run -- analyze --sport basketball --days 7
```

Analyze all sports:

```bash
cargo run -- analyze --all --days 5
```

### Player Information

Get player stats and injury information:

```bash
cargo run -- player --name "LeBron James" --injuries --stats
```

### Generate Betting Options

Generate top betting options with custom thresholds:

```bash
cargo run -- generate --min-probability 0.6 --min-confidence 0.75 --limit 100
```

Filter by sport:

```bash
cargo run -- generate --sport soccer --limit 50
```

### View Strategy

Check current betting strategy configuration:

```bash
cargo run -- strategy --show
```

Update bankroll:

```bash
cargo run -- strategy --bankroll 2000
```

## Command Reference

### Soccer Analysis
```
cargo run -- soccer-analyze [OPTIONS]

Options:
  -d, --date <DATE>                  Start date for analysis (YYYY-MM-DD), defaults to today
  --days <DAYS>                      Number of days to analyze [default: 1]
  -p, --min-probability <THRESHOLD>  Minimum probability threshold (0.0-1.0) [default: 0.40]
  -o, --output <FILE>                Output file path [default: soccer_analysis.txt]
  -v, --verbose                      Enable verbose logging
```

### Fetch Odds
```
cargo run -- fetch-odds [OPTIONS]

Options:
  -s, --sport <SPORT>  Sport to fetch odds for (soccer, basketball, etc.)
  -a, --all            Fetch odds for all sports
```

### Daily Multi-Bet Slip
```
cargo run -- daily-slip [OPTIONS]

Options:
  -d, --date <DATE>              Date for the slip (YYYY-MM-DD), defaults to today
  -p, --min-probability <PROB>   Minimum probability threshold [default: 0.40]
  -m, --max-games <NUM>          Maximum number of games in combinations [default: 30]
  -o, --output <FILE>            Output file path [default: betting_slip.txt]
```

## Output Format

### Soccer Analysis Report

The soccer analysis generates a comprehensive report including:

```
📊 EXECUTIVE SUMMARY
- Total Betting Opportunities
- Value Breakdown (High/Medium/Standard EV)
- Average Expected Value
- Best Opportunity EV

For each match:
📈 MATCH ANALYSIS
- Match Result Probabilities
- Expected Goals (Home/Away/Total)
- Recent Form (last 5 games with points)
- Team Statistics (goals scored/conceded, home/away splits)
- Special Markets (BTTS, Over/Under probabilities)

💰 RECOMMENDED BETS
- Bet Type | Odds | Probability % | Expected Value % | Stake %
```

## Project Structure

```
src/
├── models/          # Data models (Sport, Game, Player, BettingOption)
│   ├── soccer.rs    # Soccer-specific models (SoccerBettingOption, SoccerMatchAnalysis)
│   ├── betting.rs   # General betting models
│   └── ...
├── data/            # Data fetching and aggregation
│   ├── aggregator.rs   # Multi-source data aggregation
│   ├── odds_api.rs     # The Odds API integration
│   └── ...
├── analysis/        # Game and player analysis engines
│   ├── soccer_analyzer.rs  # Real soccer analysis (Poisson, form, H2H)
│   └── ...
├── probability/     # Probability calculation and statistical models
├── betting/         # Bet selection and optimization
│   ├── soccer_engine.rs   # Soccer betting engine
│   ├── soccer_report.rs   # Soccer report generator
│   ├── multibet.rs        # Multi-bet slip generation
│   └── ...
├── db/              # Database layer (SQLite)
│   ├── models.rs    # Database models
│   └── repository.rs   # Data access layer
├── cli/             # Command-line interface
├── lib.rs           # Library exports
└── main.rs          # Application entry point
```

## Database

GameBoom uses SQLite to store:
- Games and schedules
- Teams and statistics
- Players and their stats
- Betting odds from multiple bookmakers
- Analysis results

The database is automatically initialized on first run.

## Development

### Run Tests

```bash
cargo test
```

### Run with Logging

```bash
cargo run -- soccer-analyze --days 7 --verbose
```

### Code Quality

```bash
cargo clippy              # Linting
cargo fmt                 # Formatting
cargo check              # Fast syntax/type checking
```

### Development Commands

```bash
cargo build              # Build debug version
cargo build --release    # Build optimized release
cargo run -- [args]      # Run with arguments
```

## Soccer Leagues Supported

GameBoom now fetches odds from **8 major soccer leagues** automatically:

- ⚽ **English Premier League** (EPL)
- ⚽ **La Liga** (Spain)
- ⚽ **Serie A** (Italy)
- ⚽ **Bundesliga** (Germany)
- ⚽ **Ligue 1** (France)
- ⚽ **UEFA Champions League**
- ⚽ **UEFA Europa League**
- ⚽ **MLS** (USA)

When you run `soccer-analyze`, it automatically fetches odds from all these leagues, giving you comprehensive coverage of global soccer betting opportunities.

## How It Works

### Soccer Analysis Process

1. **Fetch Odds**: Retrieve latest odds from multiple bookmakers via The Odds API
2. **Team Statistics**: Calculate team stats including goals scored/conceded, form, home/away performance
3. **Expected Goals**: Use Poisson distribution to calculate expected goals for each team
4. **Match Probabilities**: Calculate win/draw/lose probabilities using statistical models
5. **Special Markets**: Calculate BTTS, Over/Under probabilities based on expected goals
6. **Expected Value**: Compare calculated probabilities with bookmaker odds to find value bets
7. **Stake Sizing**: Use Kelly Criterion to recommend optimal stake percentages

## Examples

### Example 1: Quick Daily Analysis
```bash
# Fetch latest odds and analyze today's matches
cargo run -- fetch-odds --sport soccer
cargo run -- soccer-analyze --min-probability 0.40
```

### Example 2: Two-Week Planning
```bash
# Analyze next 14 days for planning
cargo run -- fetch-odds --sport soccer
cargo run -- soccer-analyze --days 14 --min-probability 0.35 --output betting_plan.txt
```

### Example 3: High-Confidence Bets Only
```bash
# Only show very high probability bets (50%+)
cargo run -- soccer-analyze --days 7 --min-probability 0.50
```

## Probability Thresholds Guide

- **0.30-0.40**: More options, higher risk, good for finding value
- **0.40-0.50**: Balanced approach, recommended for most users
- **0.50-0.60**: Conservative, fewer options but higher confidence
- **0.60+**: Very conservative, only strongest predictions

## Tips

1. **Always fetch fresh odds** before running analysis
2. **Lower the threshold** if you're not finding enough options
3. **Use date ranges** to plan your betting week/month ahead
4. **Check Expected Value (EV)**: Focus on bets with positive EV
5. **Review team form**: Recent performance matters more than season averages
6. **Bet responsibly**: Use stake recommendations as guidance, not gospel

## Roadmap

- [x] Soccer analysis with Poisson distribution
- [x] Multi-day date range support
- [x] Expected Value calculations
- [x] Kelly Criterion stake sizing
- [ ] More soccer leagues (La Liga, Serie A, Bundesliga, etc.)
- [ ] Auto-refresh odds before analysis
- [ ] Basketball analysis with player prop models
- [ ] Live in-play analysis
- [ ] Backtesting framework
- [ ] Web dashboard
- [ ] API for programmatic access

## Architecture

See [CLAUDE.md](./CLAUDE.md) for detailed architecture documentation and development guidelines.

## Contributing

Contributions are welcome! Please open an issue or submit a pull request.

## License

Copyright 2024 GameBoom Team

## Disclaimer

⚠️ **Important Notice:**

- This software is for **educational and research purposes only**
- Sports betting involves financial risk - only bet what you can afford to lose
- Probabilities and predictions are **not guarantees** of outcomes
- Always verify odds with bookmakers before placing bets
- Users are responsible for ensuring compliance with local gambling regulations
- Past performance does not guarantee future results
- **Bet responsibly** and seek help if gambling becomes a problem

## Support

For issues, questions, or feature requests, please open an issue on GitHub.

---

**Built with Rust 🦀 | Powered by Real Statistics 📊 | Bet Smarter, Not Harder 🎯**

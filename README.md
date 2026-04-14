# GameBoom

A CLI-based sports betting analysis engine written in Rust that performs critical analysis of upcoming games across 5 major sports leagues.

## Overview

GameBoom evaluates player conditions (injuries, performance, form) and other game-affecting factors to identify high-probability betting options. The engine uses statistical models and probability calculations to select the best 100 betting options across various markets.

## Features

- **Multi-Sport Analysis**: Supports Basketball, Football (American), Soccer, Baseball, and Hockey
- **Player Tracking**: Monitors injuries, performance metrics, and current form
- **Probability Engine**: Advanced statistical models for game outcome predictions
- **Betting Optimization**: Kelly Criterion-based stake sizing and portfolio optimization
- **CLI Interface**: Easy-to-use command-line interface for all operations

## Installation

### Prerequisites

- Rust 1.70+ ([Install Rust](https://rustup.rs/))

### Build from Source

```bash
cargo build --release
```

The binary will be available at `target/release/gameboom`

## Usage

### Analyze Games

Analyze upcoming games for a specific sport:

```bash
gameboom analyze --sport basketball --days 7
```

Analyze all sports:

```bash
gameboom analyze --all --days 5
```

### Player Information

Get player stats and injury information:

```bash
gameboom player --name "LeBron James" --injuries --stats
```

### Generate Betting Options

Generate top betting options with custom thresholds:

```bash
gameboom generate --min-probability 0.6 --min-confidence 0.75 --limit 100
```

Filter by sport:

```bash
gameboom generate --sport soccer --limit 50
```

### Place Bets

Place bets (dry run for testing):

```bash
gameboom place --options "opt1,opt2,opt3" --dry-run
```

### View Strategy

Check current betting strategy configuration:

```bash
gameboom strategy --show
```

Update bankroll:

```bash
gameboom strategy --bankroll 2000
```

## Project Structure

```
src/
├── models/          # Data models (Sport, Game, Player, BettingOption)
├── data/            # Data fetching and caching
├── analysis/        # Game and player analysis engines
├── probability/     # Probability calculation and statistical models
├── betting/         # Bet selection and portfolio optimization
├── cli/             # Command-line interface
├── lib.rs           # Library exports
└── main.rs          # Application entry point
```

## Development

### Run Tests

```bash
cargo test
```

### Run with Logging

```bash
cargo run -- analyze --all --verbose
```

### Code Quality

```bash
cargo clippy
cargo fmt
```

## Next Steps

The project is currently in the initial implementation phase. Key areas requiring development:

1. **Data Integration**: Connect to sports data APIs in `src/data/fetcher.rs`
2. **Statistical Models**: Enhance probability calculations with real historical data
3. **Backtesting**: Implement backtesting framework to validate strategies
4. **Persistence**: Add database layer for storing analysis results and bet history
5. **API Integration**: Connect to betting platforms for automated bet placement

## Architecture

See [CLAUDE.md](./CLAUDE.md) for detailed architecture documentation and development guidelines.

## License

Copyright 2024 GameBoom Team

## Disclaimer

This software is for educational and research purposes. Users are responsible for ensuring compliance with local gambling regulations. Sports betting involves risk - bet responsibly.

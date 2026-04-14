# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

GameBoom is a CLI-based sports betting analysis engine written in Rust. It performs critical analysis of upcoming games across 5 major sports leagues, evaluating player conditions (injuries, performance, form) and other game-affecting factors to identify the best betting options with high probability predictions.

## Core Objectives

- Analyze upcoming games across 5 major sports
- Evaluate player data: injuries, performance metrics, current form, and other impact factors
- Calculate probability models for game outcomes
- Select top 100 betting options with highest confidence
- Place bets across various betting options/markets

## Development Commands

### Build and Run
```bash
cargo build                    # Build the project
cargo build --release          # Build optimized release version
cargo run                      # Run the CLI application
cargo run -- [args]            # Run with command-line arguments
```

### Testing
```bash
cargo test                     # Run all tests
cargo test [test_name]         # Run specific test
cargo test --lib              # Run library tests only
cargo test --test [integration_test]  # Run specific integration test
```

### Code Quality
```bash
cargo clippy                   # Run linter
cargo clippy -- -D warnings    # Treat warnings as errors
cargo fmt                      # Format code
cargo check                    # Fast syntax/type checking
```

## Architecture Considerations

### Key Components (to be implemented)

1. **Data Ingestion Module**: Fetch real-time and historical sports data from APIs
2. **Player Analysis Engine**: Track injuries, performance stats, form trends
3. **Probability Calculator**: Statistical models for game outcome prediction
4. **Betting Strategy Module**: Select optimal betting options based on probability thresholds
5. **Bet Placement Interface**: Integration with betting platforms

### Data Flow
- Sports data APIs → Data ingestion → Player/team analysis → Probability modeling → Betting decision engine → Bet placement

### Critical Requirements

- **Accuracy**: Focus on data quality and model validation
- **Real-time Updates**: Player status and odds can change rapidly
- **Risk Management**: Probability thresholds for bet selection
- **Multi-sport Support**: Architecture must handle different sports with varying data structures

## Important Notes

- This is a sports analytics and betting tool - ensure compliance with local gambling regulations
- Player data accuracy is critical for prediction quality
- Probability models should be thoroughly backtested before live betting
- Consider implementing paper trading/simulation mode for strategy validation

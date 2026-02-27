use anyhow::{Context, Result};
use clap::{Parser, Subcommand, ValueEnum};
use secrecy::SecretString;

mod carriers;
mod commands;
mod display;

pub use carriers::Carrier;

/// Output format for command results.
#[derive(ValueEnum, Clone, Copy, PartialEq, Default)]
pub enum OutputFormat {
    #[default]
    Human,
    Json,
}

#[derive(Parser)]
#[command(name = "parcel", about = "CLI for Parcel delivery tracking")]
struct Cli {
    /// Output format.
    #[arg(long, value_enum, default_value_t = OutputFormat::Human)]
    output_format: OutputFormat,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// List recent or active deliveries in a table.
    List {
        /// Filter mode: "recent" or "active".
        #[arg(long, default_value = "recent")]
        filter: String,
    },
    /// Add a new delivery.
    Add {
        /// Tracking number (skips interactive prompt if provided).
        #[arg(long)]
        tracking_number: Option<String>,
        /// Carrier code (skips interactive prompt if provided).
        #[arg(long)]
        carrier_code: Option<String>,
        /// Description (skips interactive prompt if provided).
        #[arg(long)]
        description: Option<String>,
    },
    /// List all supported carriers.
    ListCarriers,
}

#[tokio::main]
async fn main() -> Result<()> {
    let _ = dotenvy::dotenv();

    let cli = Cli::parse();

    if let Command::ListCarriers = &cli.command {
        return commands::list_carriers::run(&cli.output_format);
    }

    let api_key = std::env::var("PARCEL_API_KEY")
        .context("PARCEL_API_KEY not set. Place it in ../.env or export it.")?;
    let client = parcel_app_api_client::create_client(SecretString::from(api_key))
        .map_err(|error| anyhow::anyhow!("Failed to create API client: {error}"))?;

    match cli.command {
        Command::List { filter } => commands::list::run(&client, &filter, &cli.output_format).await,
        Command::Add {
            tracking_number,
            carrier_code,
            description,
        } => {
            commands::add::run(
                &client,
                tracking_number,
                carrier_code,
                description,
                cli.output_format,
            )
            .await
        }
        Command::ListCarriers => unreachable!(),
    }
}

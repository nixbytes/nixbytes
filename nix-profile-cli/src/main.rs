
use clap::{Parser, Subcommand};
use std::path::PathBuf;

mod config;
mod github;
mod render;

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,

    #[arg(short, long, default_value = "config.toml")]
    config: PathBuf,
}

#[derive(Subcommand)]
enum Commands {
    UpdateReadme,
    GenerateSvg {
        #[arg(short, long, default_value = "dark")]
        mode: String,
    },
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    let config = config::Config::load(&cli.config)?;
    
    // In a real scenario, we would fetch the token from an env var
    let token = std::env::var("GITHUB_TOKEN").unwrap_or_else(|_| "".to_string());
    let client = github::GitHubClient::new(token);
    let stats = client.get_user_stats(&config.user.login)?;

    match &cli.command {
        Commands::UpdateReadme => {
            render::markdown::update_readme(&config, &stats)?;
            println!("README updated successfully.");
        }
        Commands::GenerateSvg { mode } => {
            render::svg::generate_svg(&config, &stats, mode)?;
            println!("SVG generated for {} mode.", mode);
        }
    }

    Ok(())
}

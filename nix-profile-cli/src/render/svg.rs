
use crate::config::Config;
use crate::github::UserStats;
use std::fs;

pub fn generate_svg(config: &Config, stats: &UserStats, mode: &str) -> Result<(), Box<dyn std::error::Error>> {
    let color = if mode == "dark" { "#0d1117" } else { "#ffffff" };
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="840" height="500" viewBox="0 0 840 500" font-family="monospace">
        <rect width="100%" height="100%" fill="{}"/>
        <text x="50" y="50" fill="white">Profile for {}: {} stars</text>
        </svg>"#,
        color, config.user.login, stats.stars
    );
    
    fs::write(format!("{}_mode.svg", mode), svg)?;
    Ok(())
}

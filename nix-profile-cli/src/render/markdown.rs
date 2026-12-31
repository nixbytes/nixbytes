
use crate::config::Config;
use crate::github::UserStats;
use std::fs;
use regex::Regex;

pub fn update_readme(config: &Config, stats: &UserStats) -> Result<(), Box<dyn std::error::Error>> {
    let summary = format!(
        "### 📡 𝖲𝗒𝗌𝗍𝖾𝗆 𝖬𝖾𝗍𝗋𝗂𝖼𝗌\n\n| 𝖤𝗅𝖾𝗆𝖾𝗇𝗍 | 𝖵𝖺𝗅𝗎𝖾 |\n| :--- | :--- |\n| **𝖱𝖾𝗉𝗈𝗌𝗂𝗍𝗈𝗋𝗒** | {} |\n| **𝖫𝖺𝗇𝗀𝗎𝖺𝗀𝖾𝗌** | Other |\n| **𝖢𝗈𝗆𝗆𝗂𝗍𝗌** | {} |\n| **𝖫𝖺𝗍𝖾𝗌𝗍 𝖯𝗎𝗅𝗌𝖾** | `Auto-updated` |\n| **𝖲𝗄𝗂𝗅𝗅 𝖫𝖾𝗏𝖾𝗅** | Intermediate 🤖 |\n| **𝖣𝖺𝗍𝖺 𝖲𝗂𝗓𝖾** | {} 𝖿𝗂𝗅𝖾𝗌 / {} 𝗅𝗂𝗇𝖾𝗌 |\n| **𝖠𝖼𝗍𝗂𝗏𝗂𝗍𝗒** | `[█ ░░░░░░░░░░░░░░░░░░░]` |\n",
        config.user.login, stats.commits, 0, stats.loc
    );

    let content = fs::read_to_string("README.md").unwrap_or_default();
    let re = Regex::new(r"(?s)<!-- REPO_SUMMARY_START -->.*?<!-- REPO_SUMMARY_END -->").unwrap();
    let final_content = re.replace(&content, &format!("<!-- REPO_SUMMARY_START -->\n{}<!-- REPO_SUMMARY_END -->", summary));
    
    fs::write("README.md", final_content.to_string())?;
    Ok(())
}

use colored::*;

pub async fn handle(detailed: bool) -> anyhow::Result<()> {
    println!("\n{}", "Installed Plugins:".blue().bold());
    println!();

    let plugins = vec![
        ("explorer", "0.2.1", "File Manager"),
        ("terminal", "0.3.0", "Terminal Emulator"),
        ("markdown", "0.1.5", "Markdown Viewer"),
        ("dashboard", "0.2.0", "System Dashboard"),
    ];

    for (id, version, desc) in plugins {
        println!(
            "  {} {} - {}",
            id.green().bold(),
            format!("({})", version).cyan(),
            desc
        );

        if detailed {
            println!("    Location: ~/.cache/aurora/plugins/{}", id);
            println!("    Status: Running");
            println!();
        }
    }

    Ok(())
}

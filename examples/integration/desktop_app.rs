//! Test demo example showing basic CS2 demo parsing functionality

use cs2_demo_core::{CS2DemoCore, DemoEvents};
use std::path::Path;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("CS2 Demo Core - Test Demo");
    println!("=========================");

    let demo_path = "examples/data/sample.dem";

    // Check if demo file exists
    if !Path::new(demo_path).exists() {
        println!("❌ Demo file not found: {}", demo_path);
        println!("Please place a CS2 demo file at this location to test.");
        return Ok(());
    }

    // Create demo core instance
    let demo_core = CS2DemoCore::new();
    println!("✅ Demo core initialized");

    // Parse the demo file
    println!("📁 Parsing demo: {}", demo_path);
    match demo_core.parse_file(demo_path).await {
        Ok(events) => {
            println!("✅ Demo parsed successfully!");
            print_demo_summary(&events);
        }
        Err(e) => {
            println!("❌ Failed to parse demo: {:?}", e);
        }
    }

    Ok(())
}

fn print_demo_summary(events: &DemoEvents) {
    println!("\n📊 Demo Summary:");
    println!("================");
    
    // Basic metadata
    println!("Map: {}", events.metadata.map);
    println!("Server: {}", events.metadata.server);
    println!("Duration: {:.2} minutes", events.metadata.duration / 60.0);
    println!("Ticks: {}", events.metadata.ticks);
    
    // Statistics
    println!("\n🎯 Match Statistics:");
    println!("Total Rounds: {}", events.stats.total_rounds);
    println!("Total Kills: {}", events.stats.total_kills);
    println!("Total Headshots: {}", events.stats.total_headshots);
    println!("Average Kills per Round: {:.2}", events.stats.avg_kills_per_round);
    println!("Final Score - T: {} | CT: {}", events.stats.final_t_score, events.stats.final_ct_score);
    
    // Player statistics
    if !events.players.is_empty() {
        println!("\n👥 Top Players:");
        let mut players: Vec<_> = events.players.iter().collect();
        players.sort_by(|a, b| b.1.kills.cmp(&a.1.kills));
        
        for (i, (name, player)) in players.iter().take(5).enumerate() {
            println!("{}. {} - Kills: {}, Deaths: {}, K/D: {:.2}, HS%: {:.1}%", 
                i + 1, name, player.kills, player.deaths, player.kdr, player.headshot_percentage);
        }
    }
    
    // Recent kills
    if !events.kills.is_empty() {
        println!("\n💀 Recent Kills:");
        let recent_kills = events.kills.iter().rev().take(5);
        for kill in recent_kills {
            println!("{} killed {} with {} ({})", 
                kill.killer, kill.victim, kill.weapon, 
                if kill.headshot { "Headshot" } else { "Body" });
        }
    }
    
    // Clutches
    if !events.clutches.is_empty() {
        println!("\n🔥 Clutches:");
        for clutch in &events.clutches {
            let status = if clutch.successful { "✅ Won" } else { "❌ Lost" };
            println!("{} vs {} enemies - {} (Round {})", 
                clutch.player, clutch.enemies, status, clutch.round);
        }
    }
    
    println!("\n🎉 Demo analysis complete!");
}

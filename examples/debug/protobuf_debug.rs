//! Debug binary data example for cs2-demo-core
//!
//! This example shows the actual binary data being processed

use cs2_demo_core::{CS2DemoCore, DemoEvents};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("CS2 Demo Core - Debug Binary Data");
    println!("==================================");

    let demo_core = CS2DemoCore::new();
    let demo_path = "examples/data/sample.dem";
    
    if !std::path::Path::new(demo_path).exists() {
        println!("❌ Demo file not found at: {}", demo_path);
        return Ok(());
    }

    println!("📁 Demo file: {}", demo_path);
    println!("📊 File size: {:.2} MB", std::fs::metadata(demo_path)?.len() as f64 / 1024.0 / 1024.0);

    match demo_core.parse_file(demo_path).await {
        Ok(result) => {
            println!("✅ Demo parsed successfully!");
            println!("\n🔍 Binary Data Analysis:");
            println!("========================");
            
            // Show event counts
            println!("📊 Total Events: {}", result.kills.len() + result.headshots.len() + result.rounds.len());
            println!("🎯 Kills: {}", result.kills.len());
            println!("💀 Headshots: {}", result.headshots.len());
            println!("🔄 Rounds: {}", result.rounds.len());
            println!("👥 Players: {}", result.players.len());
            
            // Show first few rounds with binary data
            if !result.rounds.is_empty() {
                println!("\n🔄 First 3 Rounds (Binary Analysis):");
                for (i, round) in result.rounds.iter().take(3).enumerate() {
                    println!("  {}. Round: {}, Winner: '{}', T Score: {}, CT Score: {}", 
                        i+1, round.number, round.winner, round.t_score, round.ct_score);
                    println!("     Duration: {:.2}s, Start Tick: {}, End Tick: {}", 
                        round.duration, round.start_tick, round.end_tick);
                }
            }
            
            // Show players with binary data
            if !result.players.is_empty() {
                println!("\n👥 Players (Binary Analysis):");
                for (name, player) in result.players.iter().take(3) {
                    println!("  {}: Kills={}, Deaths={}, K/D={:.2}, HS%={:.1}%", 
                        name, player.kills, player.deaths, player.kdr, player.headshot_percentage);
                    println!("     ADR: {:.1}, Team: '{}'", player.adr, player.team);
                }
            }
            
            // Show metadata
            println!("\n📋 Metadata (Binary Analysis):");
            println!("=============================");
            println!("Map: '{}'", result.metadata.map);
            println!("Server: '{}'", result.metadata.server);
            println!("Duration: {:.2} minutes", result.metadata.duration);
            println!("Ticks: {}", result.metadata.ticks);
            println!("Version: '{}'", result.metadata.version);
            println!("Filename: '{}'", result.metadata.filename);
            
            // Analysis
            println!("\n🔍 Binary Data Analysis:");
            println!("========================");
            println!("💡 The data shows that we're parsing binary protobuf data");
            println!("💡 The events are being classified as rounds because:");
            println!("   - Binary data doesn't contain readable strings");
            println!("   - We need to parse the actual binary structure");
            println!("   - CS2 demo format uses specific binary patterns");
            println!("\n💡 Next steps:");
            println!("   - Analyze the actual binary structure of CS2 demos");
            println!("   - Implement proper binary parsing for each event type");
            println!("   - Map binary patterns to game events (kills, headshots, etc.)");
            
        },
        Err(e) => {
            println!("❌ Failed to parse demo: {}", e);
        }
    }

    Ok(())
}


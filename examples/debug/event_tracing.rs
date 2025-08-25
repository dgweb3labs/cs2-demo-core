//! Debug events example for cs2-demo-core
//!
//! This example shows detailed information about events being processed

use cs2_demo_core::{CS2DemoCore, DemoEvents};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("CS2 Demo Core - Debug Events");
    println!("============================");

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
            println!("\n🔍 Event Analysis:");
            println!("==================");
            
            // Debug events
            println!("📊 Total Events: {}", result.kills.len() + result.headshots.len() + result.rounds.len());
            println!("🎯 Kills: {}", result.kills.len());
            println!("💀 Headshots: {}", result.headshots.len());
            println!("🔄 Rounds: {}", result.rounds.len());
            
            // Show first few events of each type
            if !result.kills.is_empty() {
                println!("\n🎯 First 3 Kills:");
                for (i, kill) in result.kills.iter().take(3).enumerate() {
                    println!("  {}. Tick: {}, Killer: {}, Victim: {}, Weapon: {}", 
                        i+1, kill.tick, kill.killer, kill.victim, kill.weapon);
                }
            }
            
            if !result.headshots.is_empty() {
                println!("\n💀 First 3 Headshots:");
                for (i, hs) in result.headshots.iter().take(3).enumerate() {
                    println!("  {}. Tick: {}, Shooter: {}, Target: {}, Weapon: {}", 
                        i+1, hs.tick, hs.shooter, hs.target, hs.weapon);
                }
            }
            
            if !result.rounds.is_empty() {
                println!("\n🔄 First 3 Rounds:");
                for (i, round) in result.rounds.iter().take(3).enumerate() {
                    println!("  {}. Round: {}, Winner: {}, T Score: {}, CT Score: {}", 
                        i+1, round.number, round.winner, round.t_score, round.ct_score);
                }
            }
            
            // Debug metadata
            println!("\n📋 Metadata Debug:");
            println!("==================");
            println!("Map: {}", result.metadata.map);
            println!("Server: {}", result.metadata.server);
            println!("Duration: {:.2} minutes", result.metadata.duration);
            println!("Ticks: {}", result.metadata.ticks);
            println!("Total Kills: {}", result.kills.len());
            println!("Total Headshots: {}", result.headshots.len());
        },
        Err(e) => {
            println!("❌ Failed to parse demo: {}", e);
        }
    }

    Ok(())
}

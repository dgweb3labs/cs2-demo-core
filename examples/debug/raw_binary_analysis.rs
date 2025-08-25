//! Debug raw binary data example for cs2-demo-core
//!
//! This example shows the actual binary data being processed from the demo file.

use cs2_demo_core::CS2DemoCore;
use tracing::info;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize tracing
    tracing_subscriber::fmt::init();

    let demo_core = CS2DemoCore::new();
    
    info!("CS2 Demo Core - Debug Raw Binary Data");
    info!("=====================================");
    
    let demo_path = "examples/data/sample.dem";
    info!("📁 Demo file: {}", demo_path);
    
    // Get file size
    let metadata = std::fs::metadata(demo_path)?;
    let file_size_mb = metadata.len() as f64 / 1024.0 / 1024.0;
    info!("📊 File size: {:.2} MB", file_size_mb);
    
    // Parse the demo
    match demo_core.parse_file(demo_path).await {
        Ok(result) => {
            info!("✅ Demo parsed successfully!");
            info!("🔍 Raw Binary Data Analysis:");
            info!("=============================");
            
            info!("📊 Total Events: {}", result.kills.len() + result.headshots.len() + result.rounds.len());
            info!("🎯 Kills: {}", result.kills.len());
            info!("💀 Headshots: {}", result.headshots.len());
            info!("🔄 Rounds: {}", result.rounds.len());
            info!("👥 Players: {}", result.players.len());
            
            // Show first few events with their raw data
            info!("");
            info!("📋 First 10 Events Raw Data:");
            info!("============================");
            
            let mut event_count = 0;
            
            // Show kills
            for (i, kill) in result.kills.iter().take(5).enumerate() {
                info!("Kill {}: killer='{}', victim='{}', weapon='{}', headshot={}, round={}, tick={}", 
                      i + 1, kill.killer, kill.victim, kill.weapon, kill.headshot, kill.round, kill.tick);
                event_count += 1;
            }
            
            // Show headshots
            for (i, hs) in result.headshots.iter().take(5).enumerate() {
                info!("Headshot {}: shooter='{}', target='{}', weapon='{}', round={}, tick={}", 
                      i + 1, hs.shooter, hs.target, hs.weapon, hs.round, hs.tick);
                event_count += 1;
            }
            
            // Show rounds
            for (i, round) in result.rounds.iter().take(5).enumerate() {
                info!("Round {}: number={}, winner='{}', t_score={}, ct_score={}, duration={}s", 
                      i + 1, round.number, round.winner, round.t_score, round.ct_score, round.duration);
                event_count += 1;
            }
            
            if event_count == 0 {
                info!("❌ No events found with meaningful data");
                info!("💡 This suggests the binary parsing needs improvement");
            }
            
            info!("");
            info!("📋 Metadata:");
            info!("============");
            info!("Map: '{}'", result.metadata.map);
            info!("Server: '{}'", result.metadata.server);
            info!("Duration: {:.2} minutes", result.metadata.duration / 60.0);
            info!("Ticks: {}", result.metadata.ticks);
            info!("Version: '{}'", result.metadata.version);
            
            info!("");
            info!("📊 Stats:");
            info!("=========");
            info!("Total Rounds: {}", result.stats.total_rounds);
            info!("Total Kills: {}", result.stats.total_kills);
            info!("Total Headshots: {}", result.stats.total_headshots);
            info!("Final T Score: {}", result.stats.final_t_score);
            info!("Final CT Score: {}", result.stats.final_ct_score);
            
            info!("");
            info!("🔍 Analysis:");
            info!("============");
            if result.kills.is_empty() && result.headshots.is_empty() {
                info!("❌ No kills or headshots extracted");
                info!("💡 This suggests the protobuf parsing is not extracting game events");
                info!("💡 Expected: 50-100+ kills for a full match");
            }
            if result.metadata.duration == 0.0 {
                info!("❌ Duration is 0.0 minutes");
                info!("💡 Expected: 30-45 minutes for a full match");
            }
            if result.metadata.ticks == 0 {
                info!("❌ Ticks is 0");
                info!("💡 Expected: thousands of ticks for a full match");
            }
        }
        Err(e) => {
            info!("❌ Failed to parse demo: {}", e);
        }
    }
    
    Ok(())
}


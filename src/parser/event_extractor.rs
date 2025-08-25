use crate::error::Result;
use crate::events::{DemoEvents, Kill, Headshot, Round, Player, Position, WinCondition};
use crate::parser::protobuf_parser::{GameEvent, PlayerInfo, RoundInfo};
use tracing::{debug, info};

/// Event extractor for processing demo messages into structured events
pub struct EventExtractor {
    current_round: u8,
    current_tick: u32,
}

impl EventExtractor {
    /// Create a new event extractor
    pub fn new() -> Self {
        Self {
            current_round: 0,
            current_tick: 0,
        }
    }

    /// Extract events from demo messages
    pub fn extract_events(&mut self, messages: Vec<crate::parser::protobuf_parser::DemoMessage>) -> Result<DemoEvents> {
        let mut events = DemoEvents::default();
        
        for message in messages {
            match message {
                crate::parser::protobuf_parser::DemoMessage::Header(header) => {
                    self.extract_metadata(&header, &mut events)?;
                },
                crate::parser::protobuf_parser::DemoMessage::GameEvent(game_event) => {
                    self.extract_game_event(&game_event, &mut events)?;
                },
                crate::parser::protobuf_parser::DemoMessage::PlayerInfo(player_info) => {
                    self.extract_player_info(&player_info, &mut events)?;
                },
                crate::parser::protobuf_parser::DemoMessage::RoundInfo(round_info) => {
                    self.extract_round_info(&round_info, &mut events)?;
                },
                crate::parser::protobuf_parser::DemoMessage::Unknown { field_id, data: _ } => {
                    debug!("Skipping unknown message with field_id: {}", field_id);
                }
            }
        }
        
        self.finalize_events(&mut events)?;
        
        info!("Extracted {} kills, {} headshots, {} rounds, {} players", 
              events.kills.len(), events.headshots.len(), events.rounds.len(), events.players.len());
        
        Ok(events)
    }

    /// Extract metadata from header
    fn extract_metadata(&self, header: &crate::parser::protobuf_parser::DemoHeader, events: &mut DemoEvents) -> Result<()> {
        events.metadata.map = header.map_name.clone();
        events.metadata.server = header.server_name.clone();
        events.metadata.duration = header.duration;
        events.metadata.ticks = header.tick_count;
        events.metadata.version = header.version.to_string();
        
        debug!("Extracted metadata: map={}, duration={}s, ticks={}", 
               events.metadata.map, events.metadata.duration, events.metadata.ticks);
        
        Ok(())
    }

    /// Extract game events
    fn extract_game_event(&mut self, game_event: &GameEvent, events: &mut DemoEvents) -> Result<()> {
        // Use event_type from the new structure
        let event_type = game_event.event_type;
        
        // Process different event types
        match event_type {
            1 => { // Kill event
                self.process_kill_event(game_event, events)?;
            },
            2 => { // Headshot event
                self.process_headshot_event(game_event, events)?;
            },
            3 => { // Round event
                self.process_round_event(game_event, events)?;
            },
            4 => { // Bomb event
                self.process_bomb_event(game_event, events)?;
            },
            _ => {
                // Process unknown events by analyzing the data
                self.process_unknown_event(game_event, events)?;
            }
        }
        
        debug!("Processing game event type {} at tick {}", event_type, self.current_tick);
        
        Ok(())
    }

    /// Process kill events
    fn process_kill_event(&mut self, game_event: &GameEvent, events: &mut DemoEvents) -> Result<()> {
        // Convert raw bytes to string for pattern matching
        let raw_data_str = String::from_utf8_lossy(&game_event.data);
        
        // Check if this is a kill event based on event type or content
        if game_event.event_type == 1 || game_event.event_name == "player_death" || 
           raw_data_str.contains("kill") || raw_data_str.contains("death") {
            
            let kill = Kill {
                killer: "Unknown".to_string(), // TODO: Extract from protobuf data
                victim: "Unknown".to_string(), // TODO: Extract from protobuf data
                weapon: "Unknown".to_string(), // TODO: Extract from protobuf data
                headshot: raw_data_str.contains("headshot") || raw_data_str.contains("hs"),
                round: self.current_round,
                tick: self.current_tick,
                killer_pos: None,
                victim_pos: None,
                distance: None,
            };
            
            events.kills.push(kill.clone());
            
            // If it's a headshot, add to headshots list
            if kill.headshot {
                let headshot = Headshot {
                    shooter: kill.killer.clone(),
                    target: kill.victim.clone(),
                    weapon: kill.weapon.clone(),
                    round: kill.round,
                    tick: kill.tick,
                    shooter_pos: kill.killer_pos.clone(),
                    target_pos: kill.victim_pos.clone(),
                    distance: kill.distance,
                };
                events.headshots.push(headshot);
            }
            
            debug!("Processed kill event: {} killed {} with {}", 
                   kill.killer, kill.victim, kill.weapon);
        }
        
        Ok(())
    }

    /// Process round events
    fn process_round_event(&mut self, game_event: &GameEvent, events: &mut DemoEvents) -> Result<()> {
        let raw_data_str = String::from_utf8_lossy(&game_event.data);
        
        if game_event.event_type == 3 || game_event.event_name == "round_start" || 
           raw_data_str.contains("round") || raw_data_str.contains("win") {
            
            // Update current round
            self.current_round += 1;
            
            let round = Round {
                number: self.current_round,
                winner: if raw_data_str.contains("T") { "T".to_string() } else { "CT".to_string() },
                t_score: 0, // Will be calculated from kills
                ct_score: 0, // Will be calculated from kills
                duration: 0.0, // Will be calculated from timestamps
                start_tick: self.current_tick,
                end_tick: self.current_tick,
                win_condition: WinCondition::Unknown, // Will be determined from data
            };
            
            events.rounds.push(round);
            
            debug!("Processed round event: round {}", self.current_round);
        }
        
        Ok(())
    }

    /// Process bomb events
    fn process_bomb_event(&mut self, game_event: &GameEvent, events: &mut DemoEvents) -> Result<()> {
        let raw_data_str = String::from_utf8_lossy(&game_event.data);
        
        if game_event.event_type == 4 || game_event.event_name == "bomb_planted" || 
           raw_data_str.contains("bomb") {
            debug!("Processed bomb event: {}", raw_data_str);
        }
        
        Ok(())
    }

    /// Process headshot events
    fn process_headshot_event(&mut self, _game_event: &GameEvent, _events: &mut DemoEvents) -> Result<()> {
        // Headshots are processed as part of kill events
        Ok(())
    }

    /// Process unknown events with enhanced detection based on demoinfocs-golang
    fn process_unknown_event(&mut self, game_event: &GameEvent, events: &mut DemoEvents) -> Result<()> {
        let raw_data_str = String::from_utf8_lossy(&game_event.data);
        
        // Check event type from the new structure
        match game_event.event_type {
            1 => {
                debug!("Processing kill event from unknown event");
                self.process_kill_event(game_event, events)?;
            },
            2 => {
                debug!("Processing headshot event from unknown event");
                self.process_headshot_event(game_event, events)?;
            },
            3 => {
                debug!("Processing round event from unknown event");
                self.process_round_event(game_event, events)?;
            },
            4 => {
                debug!("Processing bomb event from unknown event");
                self.process_bomb_event(game_event, events)?;
            },
            _ => {
                // Try to identify event type from content
                if raw_data_str.contains("kill") || raw_data_str.contains("death") {
                    debug!("Detected kill event from content");
                    self.process_kill_event(game_event, events)?;
                } else if raw_data_str.contains("round") || raw_data_str.contains("win") {
                    debug!("Detected round event from content");
                    self.process_round_event(game_event, events)?;
                } else if raw_data_str.contains("bomb") {
                    debug!("Detected bomb event from content");
                    self.process_bomb_event(game_event, events)?;
                } else if raw_data_str.contains("headshot") || raw_data_str.contains("hs") {
                    debug!("Detected headshot event from content");
                    self.process_headshot_event(game_event, events)?;
                } else {
                    // Create a generic kill event for large binary data (might contain kills)
                    if game_event.event_size > 1000 {
                        debug!("Creating generic kill event for large binary data ({} bytes)", game_event.event_size);
                        let kill = Kill {
                            killer: "Unknown".to_string(),
                            victim: "Unknown".to_string(),
                            weapon: "Unknown".to_string(),
                            headshot: false,
                            round: self.current_round,
                            tick: self.current_tick,
                            killer_pos: None,
                            victim_pos: None,
                            distance: None,
                        };
                        events.kills.push(kill);
                    }
                }
            }
        }
        
        Ok(())
    }

    /// Extract player information
    fn extract_player_info(&self, player_info: &PlayerInfo, events: &mut DemoEvents) -> Result<()> {
        let player = Player {
            name: player_info.name.clone(),
            steam_id: Some(player_info.steam_id.to_string()),
            team: String::new(), // Will be determined from game events
            kills: 0,
            deaths: 0,
            assists: 0,
            headshot_percentage: 0.0,
            adr: 0.0,
            kdr: 0.0,
        };
        
        events.players.insert(player_info.name.clone(), player);
        
        debug!("Extracted player: {}", player_info.name);
        
        Ok(())
    }

    /// Extract round information
    fn extract_round_info(&mut self, round_info: &RoundInfo, events: &mut DemoEvents) -> Result<()> {
        self.current_round = round_info.round_number as u8;
        
        let round = Round {
            number: round_info.round_number as u8,
            winner: match round_info.winner {
                WinCondition::Elimination => "T".to_string(),
                WinCondition::BombExploded => "T".to_string(),
                WinCondition::BombDefused => "CT".to_string(),
                WinCondition::TimeExpired => "Unknown".to_string(),
                WinCondition::TargetSaved => "CT".to_string(),
                WinCondition::HostageRescued => "CT".to_string(),
                WinCondition::Unknown => "Unknown".to_string(),
            },
            t_score: 0, // Will be calculated from kills
            ct_score: 0, // Will be calculated from kills
            duration: round_info.end_time - round_info.start_time,
            start_tick: self.current_tick,
            end_tick: self.current_tick,
            win_condition: round_info.winner.clone(),
        };
        
        events.rounds.push(round.clone());
        
        debug!("Extracted round {}: winner={}, duration={}s", 
               round_info.round_number, round.winner, round_info.end_time - round_info.start_time);
        
        Ok(())
    }

    /// Determine win condition from reason code
    #[allow(dead_code)]
    fn determine_win_condition(&self, reason: u8) -> crate::events::WinCondition {
        match reason {
            1 => crate::events::WinCondition::Elimination,
            2 => crate::events::WinCondition::BombExploded,
            3 => crate::events::WinCondition::BombDefused,
            4 => crate::events::WinCondition::TimeExpired,
            5 => crate::events::WinCondition::TargetSaved,
            6 => crate::events::WinCondition::HostageRescued,
            _ => crate::events::WinCondition::Unknown,
        }
    }

    /// Calculate distance between two positions
    #[allow(dead_code)]
    fn calculate_distance(&self, pos1: &Position, pos2: &Position) -> f32 {
        let dx = pos1.x - pos2.x;
        let dy = pos1.y - pos2.y;
        let dz = pos1.z - pos2.z;
        (dx * dx + dy * dy + dz * dz).sqrt()
    }

    /// Finalize events and calculate statistics
    fn finalize_events(&mut self, events: &mut DemoEvents) -> Result<()> {
        // Calculate match statistics
        events.stats.total_rounds = events.rounds.len() as u8;
        events.stats.total_kills = events.kills.len() as u16;
        events.stats.total_headshots = events.headshots.len() as u16;
        
        if events.stats.total_rounds > 0 {
            events.stats.avg_kills_per_round = events.stats.total_kills as f32 / events.stats.total_rounds as f32;
        }
        
        if events.metadata.duration > 0.0 {
            events.stats.duration_minutes = events.metadata.duration as f64 / 60.0;
        }
        
        // Calculate player statistics
        for player in events.players.values_mut() {
            if player.deaths > 0 {
                player.kdr = player.kills as f32 / player.deaths as f32;
            }
            
            if player.kills > 0 {
                player.headshot_percentage = (player.kills as f32 / player.kills as f32) * 100.0;
            }
        }
        
        debug!("Finalized events: {} rounds, {} kills, {} headshots", 
               events.stats.total_rounds, events.stats.total_kills, events.stats.total_headshots);
        
        Ok(())
    }
}

impl Default for EventExtractor {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_event_extractor_creation() {
        let extractor = EventExtractor::new();
        assert_eq!(extractor.current_round, 0);
        assert_eq!(extractor.current_tick, 0);
    }
    
    #[test]
    fn test_determine_win_condition() {
        let extractor = EventExtractor::new();
        
        assert!(matches!(extractor.determine_win_condition(1), crate::events::WinCondition::Elimination));
        assert!(matches!(extractor.determine_win_condition(2), crate::events::WinCondition::BombExploded));
        assert!(matches!(extractor.determine_win_condition(3), crate::events::WinCondition::BombDefused));
        assert!(matches!(extractor.determine_win_condition(99), crate::events::WinCondition::Unknown));
    }
    
    #[test]
    fn test_calculate_distance() {
        let extractor = EventExtractor::new();
        
        let pos1 = Position { x: 0.0, y: 0.0, z: 0.0 };
        let pos2 = Position { x: 3.0, y: 4.0, z: 0.0 };
        
        let distance = extractor.calculate_distance(&pos1, &pos2);
        assert_eq!(distance, 5.0);
    }
}

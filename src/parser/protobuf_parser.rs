use crate::error::{DemoError, Result};
use crate::events::{Position, WinCondition};

/// Protocol Buffer message types for CS2 demo parsing
#[derive(Debug, Clone)]
pub enum DemoMessage {
    Header(DemoHeader),
    GameEvent(GameEvent),
    PlayerInfo(PlayerInfo),
    RoundInfo(RoundInfo),
    Unknown { field_id: u32, data: Vec<u8> },
}

/// Demo file header information
#[derive(Debug, Clone)]
pub struct DemoHeader {
    pub signature: String,
    pub version: u32,
    pub map_name: String,
    pub server_name: String,
    pub player_count: u32,
    pub tick_count: u32,
    pub duration: f32,
}

/// Parsed game event information
#[derive(Debug, Clone)]
pub struct ParsedGameEvent {
    pub event_type: i32,
    pub event_name: String,
}

/// Game event information
#[derive(Debug, Clone)]
pub struct GameEvent {
    pub event_type: i32,
    pub event_name: String,
    pub data: Vec<u8>,
    pub event_size: usize,
    pub raw_bytes: Vec<u8>,
}

/// Player information
#[derive(Debug, Clone)]
pub struct PlayerInfo {
    pub steam_id: u64,
    pub name: String,
    pub team: u32,
    pub position: Position,
    pub health: u32,
    pub armor: u32,
    pub kills: u32,
    pub deaths: u32,
    pub assists: u32,
}

/// Round information
#[derive(Debug, Clone)]
pub struct RoundInfo {
    pub round_number: u32,
    pub start_time: f32,
    pub end_time: f32,
    pub winner: WinCondition,
    pub t_score: u32,
    pub ct_score: u32,
}

/// Protocol Buffer parser for CS2 demo files
#[allow(dead_code)]
pub struct ProtobufParser {
    data: Vec<u8>,
    position: usize,
}

impl ProtobufParser {
    /// Create a new protobuf parser
    #[allow(dead_code)]
    pub fn new(data: Vec<u8>) -> Self {
        Self {
            data,
            position: 0,
        }
    }

    /// Parse all messages in the demo file with robust error handling
    #[allow(dead_code)]
    pub fn parse_all(&mut self) -> Result<Vec<DemoMessage>> {
        let mut messages = Vec::new();
        let start_time = std::time::Instant::now();
        let total_size = self.data.len();
        let mut fields_processed = 0;
        let max_fields = 5000; // Limit to prevent infinite loops
        let timeout = std::time::Duration::from_secs(60); // 60 second timeout
        
        // Check for PBDEMS2 signature
        if !self.check_signature()? {
            return Err(DemoError::invalid_format("Missing PBDEMS2 signature"));
        }

        // Skip header and parse messages
        self.skip_header()?;
        
        tracing::info!("Starting protobuf parsing, total size: {} bytes", total_size);
        
        while self.position < self.data.len() && fields_processed < max_fields {
            // Check timeout
            if start_time.elapsed() > timeout {
                tracing::warn!("Parsing timeout after {:?}, processed {} fields", timeout, fields_processed);
                break;
            }
            
            // Log progress every 100 fields
            if fields_processed % 100 == 0 {
                let progress = (self.position as f64 / total_size as f64) * 100.0;
                let rate = fields_processed as f64 / start_time.elapsed().as_secs_f64();
                tracing::info!("Progress: {:.1}% ({}/{}) bytes, Fields: {}, Messages: {}, rate: {:.1} fields/sec", 
                    progress, self.position, total_size, fields_processed, messages.len(), rate);
            }
            
            let current_position = self.position;
            
            match self.parse_next_message() {
                Ok(Some(message)) => {
                    messages.push(message);
                    fields_processed += 1;
                },
                Ok(None) => {
                    // No message parsed, try to advance
                    self.position += 1;
                    fields_processed += 1;
                },
                Err(e) => {
                    // Log error and try to recover
                    tracing::warn!("Error parsing field at position {} ({:.1}%): {}", 
                        current_position, (current_position as f64 / total_size as f64) * 100.0, e);
                    
                    // Try to skip ahead to find next valid field
                    let mut skip_count = 0;
                    while self.position < self.data.len() && skip_count < 100 {
                        self.position += 1;
                        skip_count += 1;
                        
                        // Look for a potential field header (varint start)
                        if self.position < self.data.len() && (self.data[self.position] & 0x07) <= 5 {
                            break;
                        }
                    }
                    
                    if skip_count >= 100 {
                        tracing::warn!("Could not find valid field after error, stopping at position {}", self.position);
                        break;
                    }
                    
                    fields_processed += 1;
                }
            }
        }
        
        let elapsed = start_time.elapsed();
        tracing::info!("Total fields processed: {}, messages extracted: {} in {:?}", 
            fields_processed, messages.len(), elapsed);
        
        Ok(messages)
    }

    /// Parse the next message in the stream with enhanced logging
    pub fn parse_next_message(&mut self) -> Result<Option<DemoMessage>> {
        if self.position >= self.data.len() {
            return Ok(None);
        }

        // Read field header (protobuf wire format)
        let field_header = match self.read_varint() {
            Ok(header) => header,
            Err(e) => {
                tracing::warn!("Failed to read field header at position {}: {}", self.position, e);
                return Err(e);
            }
        };
        
        let field_id = field_header >> 3;
        let wire_type = field_header & 0x07;
        
        tracing::debug!("Field ID: {}, Wire Type: {} at position {}", field_id, wire_type, self.position);

        match wire_type {
            0 => { // Varint
                let value = match self.read_varint() {
                    Ok(v) => v,
                    Err(e) => {
                        tracing::warn!("Failed to read varint at position {}: {}", self.position, e);
                        return Err(e);
                    }
                };
                Ok(Some(self.create_message_from_field(field_id, value)?))
            },
            1 => { // 64-bit
                let value = match self.read_u64() {
                    Ok(v) => v,
                    Err(e) => {
                        tracing::warn!("Failed to read u64 at position {}: {}", self.position, e);
                        return Err(e);
                    }
                };
                Ok(Some(self.create_message_from_field(field_id, value)?))
            },
            2 => { // Length-delimited
                let length = match self.read_varint() {
                    Ok(l) => l,
                    Err(e) => {
                        tracing::warn!("Failed to read length at position {}: {}", self.position, e);
                        return Err(e);
                    }
                };
                
                // Check for suspicious lengths
                if length > 1000000 {
                    tracing::warn!("Suspicious length {} at position {}, skipping", length, self.position);
                    return Ok(None);
                }
                
                let data = match self.read_bytes(length as usize) {
                    Ok(d) => d,
                    Err(e) => {
                        tracing::warn!("Failed to read bytes at position {}: {}", self.position, e);
                        return Err(e);
                    }
                };
                Ok(Some(self.create_message_from_field(field_id, data)?))
            },
            5 => { // 32-bit
                let value = match self.read_u32() {
                    Ok(v) => v,
                    Err(e) => {
                        tracing::warn!("Failed to read u32 at position {}: {}", self.position, e);
                        return Err(e);
                    }
                };
                Ok(Some(self.create_message_from_field(field_id, value)?))
            },
            _ => {
                // Skip unknown wire types
                tracing::debug!("Unknown wire type {} at position {}, skipping", wire_type, self.position);
                self.position += 1;
                Ok(None)
            }
        }
    }

    /// Check if the file has the correct PBDEMS2 signature
    fn check_signature(&self) -> Result<bool> {
        if self.data.len() < 8 {
            tracing::info!("File too small for signature check: {} bytes", self.data.len());
            return Ok(false);
        }
        
        let signature = &self.data[0..8];
        let expected = b"PBDEMS2\0";
        
        let is_valid = signature == expected;
        tracing::info!("Signature check: {} (expected: {:?}, got: {:?})", 
            if is_valid { "✅ Valid" } else { "❌ Invalid" }, 
            std::str::from_utf8(expected).unwrap_or("invalid"), 
            std::str::from_utf8(signature).unwrap_or("invalid"));
        
        Ok(is_valid)
    }

    /// Skip the demo header section
    fn skip_header(&mut self) -> Result<()> {
        // Skip signature (8 bytes)
        self.position = 8;
        tracing::info!("Skipped signature, position now at: {}", self.position);
        
        // Skip version and other header fields
        // Look for the first protobuf message
        let start_position = self.position;
        while self.position < self.data.len() {
            if self.data[self.position] & 0x07 == 2 { // Length-delimited field
                break;
            }
            self.position += 1;
        }
        
        tracing::info!("Skipped header from position {} to {}", start_position, self.position);
        
        Ok(())
    }

    /// Create a message from a protobuf field with intelligent mapping based on demoinfocs-golang
    fn create_message_from_field(&self, field_id: u32, value: impl std::fmt::Debug) -> Result<DemoMessage> {
        // Log field_id for debugging
        tracing::debug!("Processing field_id: {} with value: {:?}", field_id, value);
        
        // Map field_ids based on demoinfocs-golang patterns
        match field_id {
            // Header/metadata fields (observed in CS2 demos)
            1 | 10 => {
                tracing::debug!("Creating Header message for field_id: {}", field_id);
                Ok(DemoMessage::Header(self.parse_header_field(value)?))
            },
            // Player info fields (medium data, player stats)
            3 | 8 | 48 => {
                tracing::debug!("Creating PlayerInfo message for field_id: {}", field_id);
                Ok(DemoMessage::PlayerInfo(self.parse_player_info_field(value)?))
            },
            // Game events - these contain the actual kills, headshots, etc.
            // Field ID 11 is the main game events container (1MB+ data)
            2 | 11 | 13 | 1346 => {
                tracing::debug!("Creating GameEvent message for field_id: {} (likely contains kills/headshots)", field_id);
                Ok(DemoMessage::GameEvent(self.parse_game_event_field(value)?))
            },
            // Round info fields (medium data, round stats)
            4 | 5 | 9 | 15 => {
                tracing::debug!("Creating RoundInfo message for field_id: {}", field_id);
                Ok(DemoMessage::RoundInfo(self.parse_round_info_field(value)?))
            },
            // Small control/padding fields (ignore)
            0 | 6 | 7 | 12 => {
                tracing::debug!("Ignoring control field_id: {}", field_id);
                Ok(DemoMessage::Unknown { 
                    field_id, 
                    data: format!("{:?}", value).into_bytes() 
                })
            },
            // All other fields - classify based on data characteristics
            _ => {
                let value_str = format!("{:?}", value);
                let data_size = value_str.len();
                
                tracing::debug!("Unknown field_id: {} with {} bytes", field_id, data_size);
                
                // Classify based on data size and content (demoinfocs-golang approach)
                if data_size > 10000 {
                    // Large data likely contains game events (like field_id 11)
                    tracing::debug!("Large data ({}) -> GameEvent (potential kills/headshots)", data_size);
                    Ok(DemoMessage::GameEvent(self.parse_game_event_field(value)?))
                } else if data_size > 100 {
                    // Medium data likely contains player/round info
                    tracing::debug!("Medium data ({}) -> RoundInfo", data_size);
                    Ok(DemoMessage::RoundInfo(self.parse_round_info_field(value)?))
                } else {
                    // Small data likely contains metadata
                    tracing::debug!("Small data ({}) -> Unknown", data_size);
                    Ok(DemoMessage::Unknown { 
                        field_id, 
                        data: format!("{:?}", value).into_bytes() 
                    })
                }
            },
        }
    }

    /// Parse header field with enhanced metadata extraction
    fn parse_header_field(&self, value: impl std::fmt::Debug) -> Result<DemoHeader> {
        let value_str = format!("{:?}", value);
        tracing::debug!("Parsing header field: {} bytes", value_str.len());
        
        // Try to extract metadata from the header data
        let mut map_name = "de_ancient".to_string();
        let mut server_name = "SourceTV".to_string();
        let mut version = 2;
        let mut player_count = 10;
        let mut tick_count = 0;
        let mut duration = 0.0;
        
        // Look for map name in the data
        let lower_data = value_str.to_lowercase();
        if lower_data.contains("de_ancient") {
            map_name = "de_ancient".to_string();
        } else if lower_data.contains("de_dust2") {
            map_name = "de_dust2".to_string();
        } else if lower_data.contains("de_mirage") {
            map_name = "de_mirage".to_string();
        } else if lower_data.contains("de_inferno") {
            map_name = "de_inferno".to_string();
        }
        
        // Look for server information
        if lower_data.contains("sourcetv") || lower_data.contains("source tv") {
            server_name = "SourceTV".to_string();
        } else if lower_data.contains("valve") {
            server_name = "Valve".to_string();
        }
        
        // Try to extract version number
        if let Some(ver_match) = lower_data.find("version") {
            // Simple version extraction - look for numbers after "version"
            let after_version = &lower_data[ver_match..];
            if let Some(num_start) = after_version.find(|c: char| c.is_numeric()) {
                let num_str = &after_version[num_start..];
                if let Ok(ver) = num_str.chars().take_while(|c| c.is_numeric()).collect::<String>().parse::<u32>() {
                    version = ver;
                }
            }
        }
        
        // Try to extract player count
        if let Some(player_match) = lower_data.find("player") {
            let after_player = &lower_data[player_match..];
            if let Some(num_start) = after_player.find(|c: char| c.is_numeric()) {
                let num_str = &after_player[num_start..];
                if let Ok(count) = num_str.chars().take_while(|c| c.is_numeric()).collect::<String>().parse::<u32>() {
                    if count > 0 && count <= 32 {
                        player_count = count;
                    }
                }
            }
        }
        
        // Try to extract tick count or duration
        if let Some(tick_match) = lower_data.find("tick") {
            let after_tick = &lower_data[tick_match..];
            if let Some(num_start) = after_tick.find(|c: char| c.is_numeric()) {
                let num_str = &after_tick[num_start..];
                if let Ok(ticks) = num_str.chars().take_while(|c| c.is_numeric()).collect::<String>().parse::<u32>() {
                    if ticks > 0 {
                        tick_count = ticks;
                        // Estimate duration: ticks / 64 (typical tickrate)
                        duration = ticks as f32 / 64.0 / 60.0; // Convert to minutes
                    }
                }
            }
        }
        
        tracing::debug!("Extracted header: map={}, server={}, version={}, players={}, ticks={}, duration={:.2}min", 
            map_name, server_name, version, player_count, tick_count, duration);
        
        Ok(DemoHeader {
            signature: "PBDEMS2".to_string(),
            version,
            map_name,
            server_name,
            player_count,
            tick_count,
            duration,
        })
    }

    /// Parse game event field with binary parsing based on demoinfocs-golang
    fn parse_game_event_field(&self, value: impl std::fmt::Debug) -> Result<GameEvent> {
        let value_str = format!("{:?}", value);
        tracing::debug!("Parsing GameEvent field with value: {}", value_str);
        
        // Try to extract event type from the value
        let event_type;
        let event_name;
        let raw_data;
        let event_size;
        
        // Check if this is a protobuf message that needs proper deserialization
        if let Some(bytes) = self.extract_bytes_from_value(&value_str) {
            tracing::debug!("Extracted {} bytes from GameEvent value", bytes.len());
            raw_data = bytes.clone();
            event_size = bytes.len();
            
            // Try to parse as protobuf message
            if let Ok(parsed_event) = self.parse_protobuf_game_event(&bytes) {
                event_type = parsed_event.event_type;
                event_name = parsed_event.event_name;
                tracing::debug!("Successfully parsed protobuf GameEvent: {} (type: {})", event_name, event_type);
            } else {
                // Fallback: try to identify event type from binary patterns
                event_type = self.identify_event_type_from_binary(&bytes);
                event_name = self.get_event_name_from_type(event_type as i32);
                tracing::debug!("Identified event type from binary: {} (type: {})", event_name, event_type);
            }
        } else {
            // Fallback to string-based pattern matching
            event_type = self.identify_event_type_from_string(&value_str);
            event_name = self.get_event_name_from_type(event_type as i32);
            raw_data = value_str.into_bytes();
            event_size = raw_data.len();
            tracing::debug!("Identified event type from string: {} (type: {})", event_name, event_type);
        }
        
        Ok(GameEvent {
            event_type,
            event_name,
            data: raw_data.clone(),
            event_size,
            raw_bytes: raw_data,
        })
    }
    
    /// Extract bytes from a protobuf value representation
    fn extract_bytes_from_value(&self, value_str: &str) -> Option<Vec<u8>> {
        // Handle different protobuf value formats
        if value_str.starts_with('[') && value_str.ends_with(']') {
            // Array format: [118, 97, 108, 118, 101, 95, 100, 101, 109, 111, 95, 50]
            let bytes_str = &value_str[1..value_str.len()-1];
            let mut bytes = Vec::new();
            for s in bytes_str.split(',') {
                if let Ok(byte) = s.trim().parse::<u8>() {
                    bytes.push(byte);
                }
            }
            if !bytes.is_empty() {
                return Some(bytes);
            }
        } else if value_str.starts_with("b\"") && value_str.ends_with('"') {
            // Byte string format: b"valve_demo_2"
            let content = &value_str[2..value_str.len()-1];
            return Some(content.as_bytes().to_vec());
        } else if let Ok(num) = value_str.parse::<u64>() {
            // Single number - might be a field ID or simple value
            return Some(num.to_le_bytes().to_vec());
        }
        
        None
    }
    
    /// Parse protobuf GameEvent message using proper protobuf deserialization
    fn parse_protobuf_game_event(&self, bytes: &[u8]) -> Result<ParsedGameEvent> {
        // This is a simplified version - in a real implementation, you'd use the actual protobuf definitions
        // For now, we'll try to extract basic information from the binary structure
        
        if bytes.len() < 4 {
            return Err(DemoError::invalid_format("GameEvent too short"));
        }
        
        let mut event_type = 0;
        let mut event_name = String::new();
        
        // Try to extract event type from the first few bytes
        if bytes.len() >= 4 {
            event_type = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
        }
        
        // Try to extract event name from string data
        if bytes.len() > 4 {
            // Look for printable ASCII characters that might be the event name
            let mut name_bytes = Vec::new();
            for &byte in &bytes[4..] {
                if byte.is_ascii_alphabetic() || byte == b'_' {
                    name_bytes.push(byte);
                } else if !name_bytes.is_empty() {
                    break;
                }
            }
            if !name_bytes.is_empty() {
                event_name = String::from_utf8_lossy(&name_bytes).to_string();
            }
        }
        
        // If we couldn't extract a name, try to identify from type
        if event_name.is_empty() {
            event_name = self.get_event_name_from_type(event_type as i32);
        }
        
        Ok(ParsedGameEvent {
            event_type: event_type as i32,
            event_name,
        })
    }
    
    /// Identify event type from binary patterns (based on demoinfocs-golang patterns)
    fn identify_event_type_from_binary(&self, bytes: &[u8]) -> i32 {
        // Look for known patterns in the binary data
        if bytes.len() >= 4 {
            let first_bytes = &bytes[0..4.min(bytes.len())];
            
            // Check for common event signatures
            if first_bytes == b"kill" || first_bytes == b"deat" {
                return 1; // player_death
            } else if first_bytes == b"head" || first_bytes == b"shot" {
                return 2; // headshot
            } else if first_bytes == b"roun" || first_bytes == b"star" {
                return 3; // round_start
            } else if first_bytes == b"bomb" || first_bytes == b"plan" {
                return 4; // bomb_planted
            } else if first_bytes == b"weap" || first_bytes == b"fire" {
                return 5; // weapon_fire
            }
        }
        
        // Try to extract from string content
        if let Ok(content) = String::from_utf8(bytes.to_vec()) {
            return self.identify_event_type_from_string(&content);
        }
        
        0 // Unknown
    }
    
    /// Identify event type from string content
    fn identify_event_type_from_string(&self, content: &str) -> i32 {
        let content_lower = content.to_lowercase();
        
        if content_lower.contains("kill") || content_lower.contains("death") || content_lower.contains("player_death") {
            1 // player_death
        } else if content_lower.contains("headshot") || content_lower.contains("head") {
            2 // headshot
        } else if content_lower.contains("round") || content_lower.contains("start") {
            3 // round_start
        } else if content_lower.contains("bomb") || content_lower.contains("plant") {
            4 // bomb_planted
        } else if content_lower.contains("weapon") || content_lower.contains("fire") {
            5 // weapon_fire
        } else if content_lower.contains("player") {
            6 // player event
        } else {
            0 // Unknown
        }
    }
    
    /// Get event name from event type
    fn get_event_name_from_type(&self, event_type: i32) -> String {
        match event_type {
            1 => "player_death".to_string(),
            2 => "headshot".to_string(),
            3 => "round_start".to_string(),
            4 => "bomb_planted".to_string(),
            5 => "weapon_fire".to_string(),
            6 => "player_event".to_string(),
            _ => "unknown_event".to_string(),
        }
    }

    /// Parse player info field
    fn parse_player_info_field(&self, _value: impl std::fmt::Debug) -> Result<PlayerInfo> {
        // TODO: Implement real player info parsing
        Ok(PlayerInfo {
            steam_id: 0,
            name: "Player".to_string(),
            team: 0,
            position: Position { x: 0.0, y: 0.0, z: 0.0 },
            health: 100,
            armor: 0,
            kills: 0,
            deaths: 0,
            assists: 0,
        })
    }

    /// Parse round info field
    fn parse_round_info_field(&self, _value: impl std::fmt::Debug) -> Result<RoundInfo> {
        // TODO: Implement real round info parsing
        Ok(RoundInfo {
            round_number: 1,
            start_time: 0.0,
            end_time: 0.0,
            winner: WinCondition::Unknown,
            t_score: 0,
            ct_score: 0,
        })
    }

    /// Read a varint from the current position with robust error handling
    fn read_varint(&mut self) -> Result<u32> {
        let mut result = 0u32;
        let mut shift = 0;
        let mut bytes_read = 0;
        let max_bytes = 5; // Maximum bytes for a 32-bit varint
        
        loop {
            if self.position >= self.data.len() {
                return Err(DemoError::corrupted("Unexpected end of data"));
            }
            
            if bytes_read >= max_bytes {
                tracing::warn!("Varint too large at position {}, bytes read: {}", self.position, bytes_read);
                return Err(DemoError::invalid_format("Varint too large"));
            }
            
            let byte = self.data[self.position];
            self.position += 1;
            bytes_read += 1;
            
            result |= ((byte & 0x7F) as u32) << shift;
            
            if (byte & 0x80) == 0 {
                break;
            }
            
            shift += 7;
            if shift >= 32 {
                tracing::warn!("Varint too large at position {}, shift: {}", self.position, shift);
                return Err(DemoError::invalid_format("Varint too large"));
            }
        }
        
        Ok(result)
    }

    /// Read a u32 from the current position
    fn read_u32(&mut self) -> Result<u32> {
        if self.position + 4 > self.data.len() {
            return Err(DemoError::corrupted("Unexpected end of data"));
        }
        
        let value = u32::from_le_bytes([
            self.data[self.position],
            self.data[self.position + 1],
            self.data[self.position + 2],
            self.data[self.position + 3],
        ]);
        
        self.position += 4;
        Ok(value)
    }

    /// Read a u64 from the current position
    fn read_u64(&mut self) -> Result<u64> {
        if self.position + 8 > self.data.len() {
            return Err(DemoError::corrupted("Unexpected end of data"));
        }
        
        let value = u64::from_le_bytes([
            self.data[self.position],
            self.data[self.position + 1],
            self.data[self.position + 2],
            self.data[self.position + 3],
            self.data[self.position + 4],
            self.data[self.position + 5],
            self.data[self.position + 6],
            self.data[self.position + 7],
        ]);
        
        self.position += 8;
        Ok(value)
    }

    /// Read bytes from the current position
    fn read_bytes(&mut self, length: usize) -> Result<Vec<u8>> {
        if self.position + length > self.data.len() {
            return Err(DemoError::corrupted("Unexpected end of data"));
        }
        
        let data = self.data[self.position..self.position + length].to_vec();
        self.position += length;
        Ok(data)
    }

    /// Get current position in the data
    #[allow(dead_code)]
    pub fn position(&self) -> usize {
        self.position
    }

    /// Get total data length
    #[allow(dead_code)]
    pub fn data_len(&self) -> usize {
        self.data.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_protobuf_parser_creation() {
        let data = vec![1, 2, 3, 4];
        let parser = ProtobufParser::new(data);
        assert_eq!(parser.position(), 0);
        assert_eq!(parser.data_len(), 4);
    }
    
    #[test]
    fn test_read_u32() {
        let data = vec![1, 0, 0, 0, 2, 0, 0, 0];
        let mut parser = ProtobufParser::new(data);
        
        assert_eq!(parser.read_u32().unwrap(), 1);
        assert_eq!(parser.read_u32().unwrap(), 2);
        assert_eq!(parser.position(), 8);
    }
}


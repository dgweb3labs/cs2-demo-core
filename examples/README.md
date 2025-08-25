# Examples

Here you can find examples on how to use cs2-demo-core.

:information_source: Example code may not be production ready - specifically error handling and such is done in a simplified way and should not be used in critical systems as-is.

## Basic Examples

|Example|Description|
|-|-|
|[parse_demo](basic/parse_demo.rs)|Basic demo parsing with simple output|
|[print_events](basic/print_events.rs)|Print kills, scores & chat messages (similar to demoinfocs-golang)|
|[extract_stats](basic/extract_stats.rs)|Extract match statistics and player performance|

## Advanced Examples

|Example|Description|
|-|-|
|[highlight_detection](advanced/highlight_detection.rs)|Detect and extract highlights from matches|
|[anti_cheat_analysis](advanced/anti_cheat_analysis.rs)|Analyze demos for suspicious activity|
|[real_time_processing](advanced/real_time_processing.rs)|Process demos in real-time scenarios|

## Integration Examples

|Example|Description|
|-|-|
|[web_api](integration/web_api.rs)|Web API integration (REST/GraphQL)|
|[desktop_app](integration/desktop_app.rs)|Desktop application integration|
|[mobile_backend](integration/mobile_backend.rs)|Mobile app backend integration|

## Debug Examples (Development)

|Example|Description|
|-|-|
|[raw_binary_analysis](debug/raw_binary_analysis.rs)|Analyze raw binary data from demo files|
|[protobuf_debug](debug/protobuf_debug.rs)|Debug protobuf parsing and message extraction|
|[event_tracing](debug/event_tracing.rs)|Trace and debug event processing|

## Quick Start

```bash
# Basic demo parsing
cargo run --example parse_demo

# Print events (like demoinfocs-golang)
cargo run --example print_events

# Extract statistics
cargo run --example extract_stats
```

## Data Files

Demo files for testing are located in the `data/` directory. Make sure to place your own demo files there for testing.

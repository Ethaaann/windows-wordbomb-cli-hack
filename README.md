\# WordBomb CLI



A Windows CLI written in Rust that detects Discord's Word Bomb activity, recognizes the required letters using OCR and finds the longest matching word in a dictionary.



\## Features



\- Automatic Discord and Word Bomb detection.

\- Real-time game state and turn detection.

\- Screen capture using XCap.

\- Local OCR using OCRS and RTen.

\- Dictionary-based longest-word search.

\- No process injection or network interception.



\## Requirements



\- Windows

\- Rust and Cargo

\- Discord

\- OCR models



\## Configuration



Before running the project, open `src/main.rs` and replace the username on \*\*line 50\*\* with your Discord username as displayed in the game.



```rust

let username = "YourDiscordUsername";

```



\## Usage



```bash

cargo run --release

```


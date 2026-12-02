use crossterm::event::{self, Event, KeyCode};
use crossterm::terminal;

use cirius::library::Library;
use cirius::playback::Playback;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // this is dev usecase to test playback
    terminal::enable_raw_mode()?;

    let lib = Library::init("/media/extra/Music");
    println!("Library loaded");

    let mut playback = Playback::with_tracks(&lib.tracks);
    println!("Playlist added");
    playback.playlist.curr_idx = 0;

    loop {
        playback.handle_autoplay();

        // Controls are specific to crossterm (used for dev work currently)
        if let Event::Key(key) = event::read().unwrap() {
            match key.code {
                KeyCode::Char(' ') => playback.play_pause(),
                KeyCode::Char('l') => playback.next(),
                KeyCode::Char('h') => playback.previous(),
                KeyCode::Char('e') => {
                    playback.volume_down(0.05);
                    println!("volume: {}", playback.player.volume());
                }
                KeyCode::Char('r') => {
                    playback.volume_up(0.05);
                    println!("volume: {}", playback.player.volume());
                }
                KeyCode::Char('o') => playback.cycle_loop(),
                KeyCode::Char('q') => std::process::exit(0),

                _ => continue,
            }
        }
    }
}

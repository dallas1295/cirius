use rodio::{Decoder, DeviceSinkBuilder, MixerDeviceSink, Player, Source};
use std::fs::File;
use std::io::BufReader;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use crate::library::Track;
use crate::playlist::{LoopMode, Playlist};

pub struct Playback {
    pub player: Arc<Player>,
    pub playlist: Playlist,
    pub sink: MixerDeviceSink,
    pub ended: Arc<AtomicBool>,
}

impl Playback {
    pub fn new() -> Self {
        let sink = DeviceSinkBuilder::open_default_sink().expect("open default audio stream");

        let player = Arc::new(Player::connect_new(&sink.mixer()));

        let playlist = Playlist::new();

        return Playback {
            player,
            playlist,
            sink,
            ended: Arc::new(AtomicBool::new(false)),
        };
    }

    pub fn with_tracks(tracks: &[Track]) -> Self {
        let mut playback = Playback::new();
        playback.playlist.add(tracks);
        playback.playlist.default_sort();
        playback
    }

    pub fn play_pause(&mut self) {
        if self.player.is_paused() {
            self.player.play();
        } else {
            self.player.pause();
        }
    }

    pub fn next(&mut self) {
        let was_paused = self.player.is_paused();
        if !self.playlist.next() {
            self.player.stop()
        }

        self.load_current();
        if !was_paused {
            self.player.play();
        }

        if let Some(t) = self.playlist.current() {
            println!(
                "DEBUG: Now Playing: {} / {} / {}",
                t.artist, t.title, t.album
            )
        }
    }

    pub fn previous(&mut self) {
        let was_paused = self.player.is_paused();
        if !self.playlist.previous() {
            self.player.stop()
        }

        self.load_current();
        if !was_paused {
            self.player.play();
        }

        if let Some(t) = self.playlist.current() {
            println!(
                "DEBUG: Now Playing: {} / {} / {}",
                t.artist, t.title, t.album
            )
        }
    }

    pub fn handle_autoplay(&mut self) {
        if self.player.empty() {
            if let Some(track) = self.playlist.tracks.first() {
                let file = File::open(&track.path).expect("error: cannot open media");
                self.player
                    .append(Decoder::try_from(file).expect("error: unsupported media"));
                self.player.pause();
                self.player.set_volume(0.5);

                println!(
                    "DEBUG: Now Playing: {} / {} / {}",
                    track.artist, track.title, track.album,
                )
            }
        }
        if !self.ended.swap(false, Ordering::Relaxed) {
            return;
        }
        if self.playlist.next() {
            self.load_current();
        } else {
            self.player.stop();
        }
    }

    pub fn duration(&mut self) -> std::time::Duration {
        if let Some(track) = self.playlist.current() {
            if let Some(dur) = &track.duration {
                return dur.to_owned();
            }
            let file = BufReader::new(File::open(&track.path).expect("error: cannot open media"));
            {
                let buf = Decoder::try_from(file).expect("error: unsupported media");
                if let Some(dur) = buf.total_duration() {
                    return dur;
                }
            }
        }

        std::time::Duration::ZERO
    }

    pub fn position(&mut self) -> std::time::Duration {
        self.player.get_pos()
    }

    pub fn seek(&mut self, time: std::time::Duration) {
        self.player.try_seek(time).expect("error: invalid time")
    }

    pub fn stop(&mut self) {
        self.player.stop();
    }

    pub fn volume_up(&mut self, interval: f32) {
        let vol = self.player.volume();
        if vol == 1.00 {
            return;
        }

        let new_vol = vol + interval;
        if new_vol > 1.00 {
            self.player.set_volume(1.00)
        } else {
            self.player.set_volume(new_vol)
        }
    }

    pub fn volume_down(&mut self, interval: f32) {
        let vol = self.player.volume();
        let new_vol = vol - interval;
        if new_vol < 0.00 {
            self.player.set_volume(0.00)
        } else {
            self.player.set_volume(new_vol)
        }
    }

    pub fn cycle_loop(&mut self) {
        match self.playlist.loop_mode {
            None => self.playlist.change_loop(Some(LoopMode::RepeatSong)),
            Some(LoopMode::RepeatSong) => self.playlist.change_loop(Some(LoopMode::RepeatPlaylist)),
            Some(LoopMode::RepeatPlaylist) => self.playlist.change_loop(None),
        };
        println!("DEBUG: Loop Mode Changed: {:#?}", &self.playlist.loop_mode);
    }

    pub fn set_repeat_song(&mut self) {
        self.playlist.change_loop(Some(LoopMode::RepeatSong));
        println!("DEBUG: Loop Mode Changed: {:#?}", &self.playlist.loop_mode);
    }

    pub fn set_repeat_playlist(&mut self) {
        self.playlist.change_loop(Some(LoopMode::RepeatPlaylist));
        println!("DEBUG: Loop Mode Changed: {:#?}", &self.playlist.loop_mode);
    }

    pub fn set_repeat_nil(&mut self) {
        self.playlist.change_loop(None);
    }

    pub fn sort_playlist(&mut self) {
        self.playlist.default_sort()
    }

    fn load_current(&mut self) {
        self.player.clear();
        let idx = self.playlist.curr_idx;
        let file = File::open(&self.playlist.tracks[idx].path).expect("error: cannot open media");
        self.player
            .append(Decoder::try_from(file).expect("error: unsupported media"));
        self.arm_end_callback();
    }

    fn arm_end_callback(&mut self) {
        let ended = self.ended.clone();
        self.player
            .append(rodio::source::EmptyCallback::new(Box::new(move || {
                ended.store(true, Ordering::Relaxed);
            })))
    }
}

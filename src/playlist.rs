use crate::library::Track;

pub struct Playlist {
    pub tracks: Vec<Track>,
    pub curr_idx: usize,
    pub loop_mode: Option<LoopMode>,
}
#[derive(Debug)]
pub enum LoopMode {
    RepeatSong,
    RepeatPlaylist,
}

impl Playlist {
    pub fn new() -> Self {
        Self {
            tracks: Vec::new(),
            curr_idx: 0,
            loop_mode: None,
        }
    }

    pub fn clear(&mut self) {
        self.tracks.clear();
        self.curr_idx = 0;
    }

    pub fn add(&mut self, tracks: &[Track]) {
        for track in tracks {
            self.tracks.push(track.to_owned());
        }
    }

    pub fn remove_track(&mut self, track: &Track) {
        if let Some(idx) = self.tracks.iter().position(|t| t == track) {
            self.tracks.remove(idx);
        }
    }

    pub fn remove_multiple(&mut self, tracks: &[Track]) {
        for track in tracks {
            if let Some(idx) = self.tracks.iter().position(|t| t == track) {
                self.tracks.remove(idx);
            }
        }
    }

    pub fn next(&mut self) -> bool {
        if self.tracks.is_empty() {
            return false;
        };
        match self.loop_mode.as_ref() {
            Some(LoopMode::RepeatSong) => true,
            Some(LoopMode::RepeatPlaylist) => {
                self.curr_idx = (self.curr_idx + 1) % self.tracks.len();
                return true;
            }
            None => {
                if self.curr_idx + 1 < self.tracks.len() {
                    self.curr_idx += 1;
                    return true;
                } else {
                    return false;
                }
            }
        }
    }

    pub fn previous(&mut self) -> bool {
        if self.tracks.is_empty() {
            return false;
        }

        match self.loop_mode.as_ref() {
            Some(LoopMode::RepeatSong) => true,
            Some(LoopMode::RepeatPlaylist) => {
                if self.curr_idx == 0 {
                    self.curr_idx = self.tracks.len() - 1;
                    return true;
                } else {
                    self.curr_idx -= 1;
                    return true;
                }
            }
            None => {
                if self.curr_idx == 0 {
                    return false;
                } else {
                    self.curr_idx -= 1;
                    return true;
                }
            }
        }
    }

    pub fn current(&mut self) -> Option<&Track> {
        self.tracks.get(self.curr_idx)
    }

    pub fn change_loop(&mut self, loop_mode: Option<LoopMode>) {
        self.loop_mode = loop_mode;
    }

    pub fn default_sort(&mut self) {
        self.tracks.sort_by(|a, b| {
            a.artist
                .to_lowercase()
                .cmp(&b.artist.to_lowercase())
                .then_with(|| {
                    // Newest year first, None last
                    b.year.cmp(&a.year).then_with(|| {
                        // Album alphabetically
                        a.album.to_lowercase().cmp(&b.album.to_lowercase())
                    })
                })
                .then_with(|| {
                    // Track number ascending, None last
                    a.track_num
                        .unwrap_or(u32::MAX)
                        .cmp(&b.track_num.unwrap_or(u32::MAX))
                })
        });
    }
}

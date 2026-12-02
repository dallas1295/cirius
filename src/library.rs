use std::path::{Path, PathBuf};
use std::time::Duration;

use lofty::file::{AudioFile, TaggedFileExt};
use lofty::read_from_path;
use lofty::tag::Accessor;
use rayon::prelude::*;
use walkdir::WalkDir;

pub struct Library {
    pub tracks: Vec<Track>,
}

#[derive(Clone, PartialEq)]
pub struct Track {
    pub path: PathBuf,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub year: Option<u16>,
    pub track_num: Option<u32>,
    pub duration: Option<Duration>,
}

impl Library {
    pub fn init(path: &str) -> Self {
        let music_path = Path::new(path.trim());
        if !music_path.exists() {
            eprintln!("Path is not valid");
            std::process::exit(1)
        }

        let paths: Vec<PathBuf> = WalkDir::new(music_path)
            .into_iter()
            .filter_map(Result::ok)
            .filter(|e| e.file_type().is_file())
            .filter(|e| {
                e.path()
                    .extension()
                    .map_or(false, |ext| ext.eq_ignore_ascii_case("flac"))
            })
            .map(|e| e.path().to_path_buf())
            .collect();

        let tracks: Vec<Track> = paths.par_iter().map(|p| parse_track(p)).collect();

        return Library { tracks: tracks };
    }
}

fn parse_track(path: &Path) -> Track {
    let mut title = String::from("Unknown Title");
    let mut artist = String::from("Unknown Artist");
    let mut album = String::from("Unknown Album");
    let mut year = None;
    let mut track_num = None;
    let mut duration = None;

    if let Ok(tagged_file) = read_from_path(path) {
        duration = Some(tagged_file.properties().duration());
        if let Some(tag) = tagged_file.primary_tag() {
            title = tag.title().map(|s| s.into_owned()).unwrap_or(title);

            artist = tag.artist().map(|s| s.into_owned()).unwrap_or(artist);

            album = tag.album().map(|s| s.into_owned()).unwrap_or(album);

            year = tag.date().and_then(|ts| Some(ts.year));
            track_num = tag.track();
        }
    }

    Track {
        path: path.to_owned(),
        title,
        artist,
        album,
        year,
        track_num,
        duration,
    }
}

tui/gui will be a build flag for users to decide so i need to figure out how to create mulitple builds/build flags in rust(if possible).

# library audio loading
1) need to have multiple sort methods based on Artist/Album/Track before full app loading so we can reload the playlist
2) look into how to have playlists
   - I'm considering usign json to have "cache" of some sort for small playlist files this could hold meta data for the song to be searched and sorted via... maybe sound bulky tou
3) finalize a gui/tui framework and decision and work out how visualization of the data can be done
4) artwork... need to figure out how that's done
5) docs :(

# GUI/TUI
need to figure out the gui framework: Rune, GPUI+GPUIKIT, Iced.
ratatui will most likely be the tui framework

ultimatley will avoid Tauri (no webdev) and dioxus (no rsx).

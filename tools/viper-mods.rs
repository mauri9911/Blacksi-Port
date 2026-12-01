//! `viper-mods <game.exe>`: links every mod in the `mods` folder next to the game into
//! `<game>.viper` (kept up to date, as viper.exe does) and prints that path. For launchers that
//! start the patched copy with their own VIctory build (`victory run <game>.viper --execute`).
fn main() {
    let Some(game) = std::env::args_os().nth(1) else {
        eprintln!("usage: viper-mods <game.exe>");
        std::process::exit(2);
    };
    match viper_patch::easy::ensure_patched(std::path::Path::new(&game)) {
        Ok(out) => println!("{}", out.display()),
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    }
}

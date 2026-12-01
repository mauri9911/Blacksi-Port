// Secret Americas | Blacksi Port - launcher: una ventana propia (WebView2) sin consola.
#![windows_subsystem = "windows"]

use serde_json::{json, Map, Value};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::window::WindowBuilder;
use wry::WebViewBuilder;

const VERSION: &str = env!("CARGO_PKG_VERSION");
const NO_WINDOW: u32 = 0x0800_0000;
/// Indice de mods publicado en el repo; solo se instalan zips de este repo.
/// Qué versión está publicada en GitHub: launcher, victory.exe (sha256) y la release.
const MANIFEST: &str = "https://raw.githubusercontent.com/mauri9911/Blacksi-Port/main/release/manifest.json";
const MOD_INDEX: &str = "https://raw.githubusercontent.com/mauri9911/Blacksi-Port/main/mods/index.json";
const MOD_URL_PREFIX: &str = "https://github.com/mauri9911/Blacksi-Port/";

enum UserEvent {
    Reply(String),
    Drag,
    Minimize,
    Close,
}

fn here() -> PathBuf {
    std::env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf)).unwrap_or_default()
}
fn config_path() -> PathBuf {
    here().join("blacksi.json")
}

fn defaults() -> Value {
    json!({
        "GameExe": "", "Runtime": "", "DataRoot": "F:\\victory-data", "AgilityDir": "", "StreamlineDir": "", "ViperExe": "",
        "Console": "series-s", "Native1440p": false, "Upscaler": "quality", "DlssPreset": "k", "FrameGen": "off",
        "Fullscreen": true, "Af": "16", "Uncapped": true, "NoMotionBlur": true, "NoHeatHaze": true, "NoDecalDefrag": true,
        "Ambient": "1.2", "AmbientAir": "1.5",
        "ThinThreads": "auto", "WideThreads": "auto", "LandThreads": "auto", "BarMb": "auto",
        "Mnk": false, "LogLevel": "warn", "AutoEnter": true, "ExtraEnv": "", "ModsEnabled": true,
        "MpEnabled": false, "MpPeer": "", "MpPort": "27960"
    })
}

fn load_config() -> Value {
    let mut c = defaults();
    if let Ok(text) = std::fs::read_to_string(config_path()) {
        // Tolera el BOM que deja PowerShell.
        if let Ok(Value::Object(saved)) = serde_json::from_str::<Value>(text.trim_start_matches('\u{feff}')) {
            for (k, v) in saved {
                c[k] = v;
            }
        }
    }
    c
}

fn s(c: &Value, k: &str) -> String {
    match &c[k] {
        Value::String(v) => v.clone(),
        Value::Null => String::new(),
        v => v.to_string(),
    }
}
fn b(c: &Value, k: &str) -> bool {
    c[k].as_bool().unwrap_or(false)
}

/// Lo que mide el launcher del equipo (una vez, por WMI, sin ventana).
fn hardware() -> Value {
    let script = "$c=Get-CimInstance Win32_Processor|Select -First 1;$v=Get-CimInstance Win32_VideoController;$g=($v|?{$_.Name -match 'NVIDIA'}|Select -First 1);if(-not $g){$g=($v|?{$_.Name -match 'Radeon RX|Arc'}|Select -First 1)};if(-not $g){$g=$v|Select -First 1};\
        $r=[math]::Round(((Get-CimInstance Win32_PhysicalMemory|Measure Capacity -Sum).Sum/1GB),0);\
        @{cpu=$c.Name.Trim();cores=[int]$c.NumberOfCores;gpu=$(if($g){$g.Name.Trim()}else{'N/D'});ram=$r}|ConvertTo-Json -Compress";
    Command::new("powershell")
        .args(["-NoProfile", "-Command", script])
        .creation_flags(NO_WINDOW)
        .output()
        .ok()
        .and_then(|o| serde_json::from_slice(&o.stdout).ok())
        .unwrap_or_else(|| json!({"cpu": "N/D", "cores": 6, "gpu": "N/D", "ram": 16}))
}

fn auto(v: String, fallback: u64) -> String {
    if v.is_empty() || v == "auto" { fallback.to_string() } else { v }
}

/// Las variables VICTORY_* del port para esta configuracion (la receta de BlacksiPort.ps1 v2.2.1).
fn port_env(c: &Value, hw: &Value) -> Map<String, Value> {
    let cores = hw["cores"].as_u64().unwrap_or(6);
    let ram = hw["ram"].as_u64().unwrap_or(16);
    let nvidia = hw["gpu"].as_str().unwrap_or("").contains("NVIDIA");
    let (workers, land) = if cores <= 4 { (4, 4) } else { (6, 8) };
    let root = s(c, "DataRoot");
    let game_dir = Path::new(&s(c, "GameExe")).parent().map(|p| p.display().to_string()).unwrap_or_default();
    let mut e = Map::new();
    let mut set = |k: &str, v: String| {
        e.insert(k.to_string(), Value::String(v));
    };
    for (k, v) in [
        ("VICTORY_D3D12_DRED", "0"), ("VICTORY_THIN", "1"), ("VICTORY_RELAY", "2"), ("VICTORY_RELAY_COPY", "1"),
        ("VICTORY_WIDE_BACK", "1"), ("VICTORY_CARD_REHASH_RUNS", "1"), ("VICTORY_JOIN_COPIES", "1"), ("VICTORY_CARD_STEPS", "2"),
        ("VICTORY_CARD_AWAKE", "0"), ("VICTORY_CARD_BUFFERS_MIN_KB", "64"), ("VICTORY_INDIRECT_WINDOW", "1"),
        ("VICTORY_INDIRECT_BATCH", "2"), ("VICTORY_UPLOAD_AHEAD", "1"), ("VICTORY_SHOW_AFTER", "1"), ("VICTORY_MAP_THREADS", "1"),
        ("VICTORY_WC_NO_BACK", "1"), ("VICTORY_WC_NO_BACK_MIN_KB", "1024"), ("VICTORY_SOFT_VIEWS", "copies"),
        ("VICTORY_TEXTURE_POOL", "1"), ("VICTORY_RIPE_BLOCKS", "0"), ("VICTORY_TEXTURE_NO_WAIT", "1"),
        ("VICTORY_TEXTURE_CATCHUP", "0"), ("VICTORY_TEXTURE_STAGE_MS", "8"), ("VICTORY_LEVELS_ON_DEMAND", "0"),
        ("VICTORY_PRELUDE_UPLOADS", "1"), ("VICTORY_SHOW_NEW_LATER", "1"), ("VICTORY_POOL_SMALL", "0"),
        ("VICTORY_TABLED_REREAD", "1"), ("VICTORY_QUEUE_HOST_TEXTURES", "0"), ("VICTORY_HEAP_SYNC_FIRST", "1"),
        ("VICTORY_SYNC_IN_PLACE", "1"), ("VICTORY_SPANS_QUICK", "1"), ("VICTORY_SYNC_FINE", "1"),
        ("VICTORY_HEAP_SYNC_AT_SUBMIT", "1"), ("VICTORY_FRESH_OPEN", "1"), ("VICTORY_EARLY_DEPTH", "1"),
        ("VICTORY_PIPELINE_BOOK", "1"), ("VICTORY_WIDE_SPIN", "200"), ("VICTORY_NT_COPY", "1"),
        ("VICTORY_COPY_PARALLEL_KB", "256"), ("VICTORY_WC_BAR", "1"), ("VICTORY_TEXSPK_PASS_MS", "4"),
        ("VICTORY_EARLY_TEXTURES_MS", "4"), ("VICTORY_RECHECK_SOON", "0"), ("VICTORY_PASSES_HOT", "1"),
        ("VICTORY_HELPER_PRIORITY", "1"), ("VICTORY_POOL_DISCARD", "1"), ("VICTORY_BURY_ASIDE", "1"),
        ("VICTORY_FILL_TITLE", "2"), ("VICTORY_PLACED_ORDER", "1"), ("VICTORY_LAND_SKIP", "1"),
        ("VICTORY_AMBIENT_SPECULAR", "1"),
    ] {
        set(k, v.to_string());
    }
    set("VICTORY_GAME_DIR", game_dir);
    set("VICTORY_CACHE_DIR", format!("{root}\\cache_fox"));
    set("VICTORY_DATA_DIR", format!("{root}\\data_fox"));
    set("VICTORY_TELEMETRY_FILE", format!("{root}\\state_fox\\telemetry.json"));
    set("VICTORY_POOL_DISCARD_BELOW_MB", if ram <= 18 { "5120" } else { "4096" }.into());
    set("VICTORY_THIN_THREADS", auto(s(c, "ThinThreads"), workers));
    set("VICTORY_WIDE_THREADS", auto(s(c, "WideThreads"), workers));
    set("VICTORY_JOIN_PARTS", auto(s(c, "WideThreads"), workers));
    set("VICTORY_LAND_THREADS", auto(s(c, "LandThreads"), land));
    set("VICTORY_WINDOWS_BAR_MB", auto(s(c, "BarMb"), if ram <= 18 { 512 } else { 4096 }));
    set("VICTORY_LOG", s(c, "LogLevel"));
    set("VICTORY_AMBIENT", s(c, "Ambient"));
    set("VICTORY_AMBIENT_AIR", s(c, "AmbientAir"));
    set("VICTORY_FULLSCREEN", if b(c, "Fullscreen") { "1" } else { "0" }.into());
    if !s(c, "AgilityDir").is_empty() {
        set("VICTORY_D3D12_AGILITY", s(c, "AgilityDir"));
    }
    if !s(c, "StreamlineDir").is_empty() {
        set("VICTORY_STREAMLINE_DIR", s(c, "StreamlineDir"));
    }
    if b(c, "AutoEnter") {
        set("VICTORY_KEYS", "35:Enter,45:Enter,55:Enter,65:Enter,80:Enter".into());
    }
    // Las tareas del hilo de submit pasan primero en la cola de los hilos anchos (VIcky): +0.38 fps medido.
    set("VICTORY_WIDE_FIRST", "1".into());
    if s(c, "Af") != "off" {
        set("VICTORY_FORCE_AF", s(c, "Af"));
    }
    if b(c, "Uncapped") {
        set("VICTORY_FRAME_INTERVAL_MS", "0".into());
    }
    if b(c, "Native1440p") {
        set("VICTORY_NATIVE_1440P", "1".into());
    }
    let out: Vec<&str> = [("NoDecalDefrag", "02384a60fda6f2d0"), ("NoHeatHaze", "731a39171b568298"), ("NoMotionBlur", "51e19585b4753814")]
        .into_iter()
        .filter(|(k, _)| b(c, k))
        .map(|(_, h)| h)
        .collect();
    if !out.is_empty() {
        set("VICTORY_LEAVE_OUT", out.join(","));
    }
    let upscaler = s(c, "Upscaler");
    if upscaler == "off" || !nvidia {
        set("VICTORY_DLSS", "0".into());
        set("VICTORY_FRAMEGEN", "0".into());
    } else {
        // DLAA nunca en series-s.
        let mode = if upscaler == "dlaa" && s(c, "Console") == "series-s" { "quality".into() } else { upscaler };
        set("VICTORY_DLSS", "1".into());
        set("VICTORY_DLSS_MODE", mode);
        set("VICTORY_DLSS_PRESET", s(c, "DlssPreset"));
        let fg = s(c, "FrameGen");
        if fg == "off" {
            set("VICTORY_FRAMEGEN", "0".into());
        } else {
            set("VICTORY_FRAMEGEN", "1".into());
            set("VICTORY_FRAMEGEN_X", fg.trim_end_matches('x').into());
        }
    }
    if b(c, "Mnk") {
        let bind = Path::new(&s(c, "Runtime")).with_file_name("bindings.ini");
        if bind.exists() {
            set("VICTORY_MNK_BINDINGS", bind.display().to_string());
        }
    }
    // Variables extra del usuario: ganan sobre todo.
    for line in s(c, "ExtraEnv").lines() {
        if let Some((k, v)) = line.split_once('=') {
            let k = k.trim();
            if !k.is_empty() && k.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '_') {
                set(k, v.trim().to_string());
            }
        }
    }
    e
}

fn launch(c: &Value, hw: &Value) -> Result<String, String> {
    let game = s(c, "GameExe");
    let runtime = s(c, "Runtime");
    if !Path::new(&game).exists() {
        return Err("ElegÃ­ el ejecutable del juego.".into());
    }
    if !Path::new(&runtime).exists() {
        return Err("ElegÃ­ el victory.exe del port.".into());
    }
    // Sin salida de audio el juego nunca vacÃ­a su cola de audio y frena en la carga (assert en
    // +0x4dcbc9d, Marvisak/VIctory#222): pasa con el audio solo por HDMI y el monitor apagado.
    if !has_audio_output() {
        return Err("No hay ninguna salida de audio activa (Â¿monitor HDMI apagado?). Sin audio el juego crashea en la carga: prendÃ© el monitor o conectÃ¡ auriculares/parlantes.".into());
    }
    let root = PathBuf::from(s(c, "DataRoot"));
    for d in ["cache_fox", "data_fox", "state_fox"] {
        let _ = std::fs::create_dir_all(root.join(d));
    }
    let _ = Command::new("taskkill").args(["/f", "/im", "victory.exe"]).creation_flags(NO_WINDOW).output();
    let log = std::fs::File::create(root.join("ultima_corrida_fox.log")).map_err(|e| e.to_string())?;
    let viper = s(c, "ViperExe");
    let with_mods = b(c, "ModsEnabled") && !viper.is_empty() && Path::new(&viper).exists();
    let mut cmd = if with_mods {
        let mut v = Command::new(&viper);
        v.args([game.as_str(), "--runtime", runtime.as_str()]);
        v
    } else {
        let mut v = Command::new(&runtime);
        v.args(["run", game.as_str(), "--console", s(c, "Console").as_str(), "--execute"]);
        v
    };
    cmd.current_dir(Path::new(&game).parent().unwrap_or(Path::new(".")));
    for (k, _) in std::env::vars() {
        if k.starts_with("VICTORY_") {
            cmd.env_remove(k);
        }
    }
    for (k, v) in port_env(c, hw) {
        cmd.env(k, v.as_str().unwrap_or_default());
    }
    cmd.stdout(Stdio::from(log.try_clone().map_err(|e| e.to_string())?)).stderr(Stdio::from(log)).creation_flags(NO_WINDOW);
    cmd.spawn().map_err(|e| format!("No arrancÃ³: {e}"))?;
    Ok(if with_mods { "Lanzado con mods (VIper)".into() } else { "Lanzado".into() })
}

/// Si Windows tiene al menos una salida de audio presente (endpoints de render `{0.0.0...}`).
/// Si la consulta falla, se asume que sÃ­, para no bloquear el lanzamiento por un error propio.
fn has_audio_output() -> bool {
    let out = Command::new("powershell")
        .args(["-NoProfile", "-Command", "@(Get-PnpDevice -Class AudioEndpoint -PresentOnly -Status OK -ErrorAction SilentlyContinue | ? { $_.InstanceId -like '*{0.0.0.00000000}*' }).Count"])
        .creation_flags(NO_WINDOW)
        .output();
    match out {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).trim().parse::<u32>().map_or(true, |n| n > 0),
        _ => true,
    }
}

/// Compara el launcher y el victory.exe locales con el manifiesto publicado en GitHub.
fn verify(c: &Value) -> Result<Value, String> {
    use sha2::{Digest, Sha256};
    let m: Value = serde_json::from_slice(&http_get(MANIFEST)?).map_err(|e| e.to_string())?;
    let remote_launcher = m["launcher"].as_str().unwrap_or_default();
    let remote_victory = m["victory_sha256"].as_str().unwrap_or_default();
    let local_victory = std::fs::read(s(c, "Runtime"))
        .map(|b| Sha256::digest(&b).iter().map(|x| format!("{x:02x}")).collect::<String>())
        .unwrap_or_default();
    Ok(json!({
        "launcher_ok": remote_launcher.is_empty() || remote_launcher == VERSION,
        "launcher_remote": remote_launcher,
        "victory_ok": remote_victory.is_empty() || remote_victory == local_victory,
        "release": m["release"],
        "url": m["url"],
    }))
}

fn mods_dir(c: &Value) -> Option<PathBuf> {
    let g = s(c, "GameExe");
    Path::new(&g).parent().filter(|_| !g.is_empty()).map(|p| p.join("mods"))
}

fn http_get(url: &str) -> Result<Vec<u8>, String> {
    let mut r = ureq::get(url).call().map_err(|e| e.to_string())?;
    r.body_mut().with_config().limit(512 << 20).read_to_vec().map_err(|e| e.to_string())
}

fn mod_list(c: &Value) -> Value {
    let (index, note) = match http_get(MOD_INDEX).and_then(|b| serde_json::from_slice::<Value>(&b).map_err(|e| e.to_string())) {
        Ok(v) => (v, Value::Null),
        Err(e) => {
            let local = here().join("mods").join("index.json");
            let v = std::fs::read(&local).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or(json!({"mods": []}));
            (v, json!(format!("Sin conexiÃ³n al Ã­ndice ({e}); lista local.")))
        }
    };
    let dir = mods_dir(c);
    let mods: Vec<Value> = index["mods"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .map(|mut m| {
            let id = m["id"].as_str().unwrap_or("").to_string();
            let installed = dir
                .as_ref()
                .and_then(|d| std::fs::read(d.join(format!("{id}.blacksi.json"))).ok())
                .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
                .map(|v| v["version"].clone())
                .unwrap_or(Value::Null);
            m["installed"] = installed;
            m
        })
        .collect();
    json!({"mods": mods, "note": note})
}

fn mod_install(c: &Value, m: &Value) -> Result<String, String> {
    use sha2::{Digest, Sha256};
    let dir = mods_dir(c).ok_or("ElegÃ­ primero el ejecutable del juego.")?;
    let url = m["url"].as_str().unwrap_or("");
    if !url.starts_with(MOD_URL_PREFIX) {
        return Err("La URL del mod no es del repo de Blacksi Port.".into());
    }
    let bytes = http_get(url)?;
    if let Some(want) = m["sha256"].as_str() {
        let got: String = Sha256::digest(&bytes).iter().map(|x| format!("{x:02x}")).collect();
        if !got.eq_ignore_ascii_case(want) {
            return Err("El SHA-256 del mod no coincide.".into());
        }
    }
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let zip = std::env::temp_dir().join("blacksi_mod.zip");
    std::fs::write(&zip, &bytes).map_err(|e| e.to_string())?;
    // tar.exe de Windows 10 abre zips.
    let ok = Command::new("tar").arg("-xf").arg(&zip).arg("-C").arg(&dir).creation_flags(NO_WINDOW).status().map(|s| s.success()).unwrap_or(false);
    let _ = std::fs::remove_file(&zip);
    if !ok {
        return Err("No se pudo descomprimir el mod.".into());
    }
    let id = m["id"].as_str().unwrap_or("mod");
    std::fs::write(dir.join(format!("{id}.blacksi.json")), m.to_string()).map_err(|e| e.to_string())?;
    Ok(format!("{} instalado", m["name"].as_str().unwrap_or(id)))
}

fn mod_remove(c: &Value, m: &Value) -> Result<String, String> {
    let dir = mods_dir(c).ok_or("Sin carpeta del juego.")?;
    for f in m["files"].as_array().cloned().unwrap_or_default() {
        if let Some(name) = f.as_str().filter(|n| !n.contains("..") && !n.contains(['/', '\\'])) {
            let _ = std::fs::remove_file(dir.join(name));
        }
    }
    let _ = std::fs::remove_file(dir.join(format!("{}.blacksi.json", m["id"].as_str().unwrap_or(""))));
    Ok("Mod quitado".into())
}

/// Lo que el relay del multijugador necesita: carpeta del mod, puerto propio y la PC del otro.
struct RelayCfg {
    dir: PathBuf,
    port: u16,
    peer: String,
}
static RELAY: std::sync::Mutex<Option<RelayCfg>> = std::sync::Mutex::new(None);

/// Relay de blacksi-mp: un mod de VIper no tiene red, asi que el launcher manda `me.txt` por UDP a
/// la otra PC y escribe lo que llega en `peer.txt`. Un solo hilo para toda la vida del launcher; la
/// configuracion se cambia en caliente en `RELAY`.
fn relay_set(c: &Value) {
    let cfg = mods_dir(c).filter(|_| b(c, "MpEnabled")).map(|d| RelayCfg {
        dir: d.join("blacksi-mp"),
        port: s(c, "MpPort").parse().unwrap_or(27960),
        peer: s(c, "MpPeer"),
    });
    *RELAY.lock().unwrap() = cfg;
    static STARTED: std::sync::Once = std::sync::Once::new();
    STARTED.call_once(|| {
        std::thread::spawn(relay_loop);
    });
}

fn relay_loop() {
    use std::net::{ToSocketAddrs, UdpSocket};
    let mut sock: Option<(u16, UdpSocket)> = None;
    let mut last_sent = String::new();
    let mut buf = [0u8; 256];
    loop {
        std::thread::sleep(std::time::Duration::from_millis(50));
        let guard = RELAY.lock().unwrap();
        let Some(cfg) = guard.as_ref() else {
            sock = None;
            continue;
        };
        if sock.as_ref().is_none_or(|(p, _)| *p != cfg.port) {
            sock = UdpSocket::bind(("0.0.0.0", cfg.port)).ok().map(|u| {
                let _ = u.set_nonblocking(true);
                (cfg.port, u)
            });
        }
        let Some((_, u)) = sock.as_ref() else { continue };
        let peer = if cfg.peer.contains(':') { cfg.peer.clone() } else { format!("{}:{}", cfg.peer, cfg.port) };
        if let Ok(me) = std::fs::read_to_string(cfg.dir.join("me.txt")) {
            if me != last_sent && !cfg.peer.is_empty() {
                if let Some(addr) = peer.to_socket_addrs().ok().and_then(|mut a| a.next()) {
                    let _ = u.send_to(format!("BMP1 {me}").as_bytes(), addr);
                }
                last_sent = me;
            }
        }
        // Lo ultimo que llego gana; escrito aparte y renombrado para que el mod no lea a medias.
        let mut newest = None;
        while let Ok((n, _)) = u.recv_from(&mut buf) {
            if let Some(body) = std::str::from_utf8(&buf[..n]).ok().and_then(|t| t.strip_prefix("BMP1 ")) {
                newest = Some(body.to_string());
            }
        }
        if let Some(body) = newest {
            let _ = std::fs::create_dir_all(&cfg.dir);
            let tmp = cfg.dir.join("peer.tmp");
            if std::fs::write(&tmp, body).is_ok() {
                let _ = std::fs::rename(&tmp, cfg.dir.join("peer.txt"));
            }
        }
    }
}

/// Las IPv4 de esta PC (para pasarle al otro).
fn local_ips() -> Vec<String> {
    let out = Command::new("powershell")
        .args(["-NoProfile", "-Command", "(Get-NetIPAddress -AddressFamily IPv4 | ?{$_.IPAddress -notlike '127.*' -and $_.IPAddress -notlike '169.254.*'}).IPAddress"])
        .creation_flags(NO_WINDOW)
        .output();
    out.map(|o| String::from_utf8_lossy(&o.stdout).lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect()).unwrap_or_default()
}

fn running() -> bool {
    Command::new("tasklist")
        .args(["/fi", "imagename eq victory.exe", "/nh"])
        .creation_flags(NO_WINDOW)
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).contains("victory.exe"))
        .unwrap_or(false)
}

/// Un pedido de la pagina: {id, cmd, args}. La respuesta vuelve por `window.__reply(id, ok, data)`.
fn handle(msg: &str, hw: &Value, proxy: &EventLoopProxy<UserEvent>) {
    let Ok(req) = serde_json::from_str::<Value>(msg) else { return };
    let id = req["id"].as_u64().unwrap_or(0);
    let cmd = req["cmd"].as_str().unwrap_or("").to_string();
    let args = req["args"].clone();
    match cmd.as_str() {
        "drag" => return drop(proxy.send_event(UserEvent::Drag)),
        "minimize" => return drop(proxy.send_event(UserEvent::Minimize)),
        "close" => return drop(proxy.send_event(UserEvent::Close)),
        _ => {}
    }
    let hw = hw.clone();
    let proxy = proxy.clone();
    // Fuera del hilo de la ventana: dialogos, red y procesos no la traban.
    std::thread::spawn(move || {
        let c = &args["config"];
        let result: Result<Value, String> = match cmd.as_str() {
            "init" => {
                let c = load_config();
                relay_set(&c);
                Ok(json!({"config": c, "hw": hw, "version": VERSION}))
            }
            "save" => {
                relay_set(c);
                std::fs::write(config_path(), serde_json::to_string_pretty(c).unwrap_or_default()).map(|_| json!("Guardado")).map_err(|e| e.to_string())
            }
            "ips" => Ok(json!(local_ips())),
            "verify" => verify(c),
            "pick" => {
                let d = rfd::FileDialog::new();
                let picked = if args["folder"].as_bool().unwrap_or(false) {
                    d.pick_folder()
                } else {
                    d.add_filter(args["label"].as_str().unwrap_or("exe"), &["exe"]).pick_file()
                };
                Ok(picked.map(|p| json!(p.display().to_string())).unwrap_or(Value::Null))
            }
            "env" => Ok(Value::Object(port_env(c, &hw))),
            "launch" => {
                let _ = std::fs::write(config_path(), serde_json::to_string_pretty(c).unwrap_or_default());
                launch(c, &hw).map(Value::String)
            }
            "mods" => Ok(mod_list(c)),
            "install" => mod_install(c, &args["mod"]).map(Value::String),
            "remove" => mod_remove(c, &args["mod"]).map(Value::String),
            "telemetry" => {
                let p = Path::new(&s(c, "DataRoot")).join("state_fox").join("telemetry.json");
                let t = std::fs::read(p).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok()).unwrap_or(Value::Null);
                Ok(json!({"running": running(), "t": t}))
            }
            other => Err(format!("comando desconocido: {other}")),
        };
        let (ok, data) = match result {
            Ok(v) => (true, v),
            Err(e) => (false, json!(e)),
        };
        let _ = proxy.send_event(UserEvent::Reply(format!("window.__reply({id},{ok},{data})")));
    });
}

fn main() {
    // `--launch`: arranca el juego con blacksi.json sin abrir la ventana (mediciones, accesos directos).
    if std::env::args().any(|a| a == "--launch") {
        let c = load_config();
        if let Err(e) = launch(&c, &hardware()) {
            let _ = std::fs::write(config_path().with_file_name("launch_error.txt"), e);
        }
        return;
    }
    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();
    let window = WindowBuilder::new()
        .with_title(format!("Secret Americas | Blacksi Port {VERSION}"))
        .with_inner_size(tao::dpi::LogicalSize::new(1120.0, 700.0))
        .with_min_inner_size(tao::dpi::LogicalSize::new(960.0, 620.0))
        .with_decorations(false)
        .with_window_icon(tao::window::Icon::from_rgba(include_bytes!("../assets/icon64.rgba").to_vec(), 64, 64).ok())
        .build(&event_loop)
        .expect("ventana");
    let hw = hardware();
    let ipc_proxy = proxy.clone();
    let webview = WebViewBuilder::new()
        .with_html(include_str!("../ui/index.html"))
        .with_devtools(cfg!(debug_assertions))
        .with_ipc_handler(move |req| handle(req.body(), &hw, &ipc_proxy))
        .build(&window)
        .expect("WebView2");

    event_loop.run(move |event, _, flow| {
        *flow = ControlFlow::Wait;
        match event {
            Event::UserEvent(UserEvent::Reply(js)) => {
                let _ = webview.evaluate_script(&js);
            }
            Event::UserEvent(UserEvent::Drag) => {
                let _ = window.drag_window();
            }
            Event::UserEvent(UserEvent::Minimize) => window.set_minimized(true),
            Event::UserEvent(UserEvent::Close) | Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => *flow = ControlFlow::Exit,
            _ => {}
        }
    });
}

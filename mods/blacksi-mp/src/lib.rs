//! Blacksi MP: multijugador "fantasma" para 2.
//!
//! Cada 100 ms el mod escribe la posicion y el rumbo del jugador en `mods\blacksi-mp\me.txt` y lee
//! la del otro de `mods\blacksi-mp\peer.txt`. El launcher de Blacksi Port hace de relay: manda
//! `me.txt` por UDP a la otra PC y escribe lo que llega en `peer.txt` (un mod de VIper no tiene red).
//!
//! El otro jugador aparece como un ped (con tu mismo modelo) que camina o corre hacia donde esta,
//! con un punto amigo en el mapa. Si se aleja mas de 15 m o no llega nada por 5 s se teletransporta
//! o desaparece.
//!
//! | Accion       | Tecla | Que hace                          |
//! |--------------|-------|-----------------------------------|
//! | `mp_toggle`  | F3    | Prende / apaga el multijugador.   |

#![no_std]

extern crate alloc;

use alloc::format;
use alloc::rc::Rc;
use core::cell::RefCell;

use viper::{BlipType, Flow, Game, Gait, Key, Mod, RelationshipGroup, Result, ScriptHandle, Vec3};

const TICK_MS: u64 = 100;
/// Sin datos del otro por este tiempo: el fantasma se va.
const STALE_MS: u64 = 5_000;
/// Mas lejos que esto: teletransporte en vez de caminar.
const SNAP_M: f32 = 15.0;
/// Mas cerca que esto: se queda quieto mirando a donde mira el otro.
const NEAR_M: f32 = 0.8;

#[derive(Default)]
struct State {
    on: bool,
    seq: u64,
    ghost: Option<ScriptHandle>,
    peer_seq: u64,
    peer_seen_at: u64,
    walking_to: Option<Vec3>,
}

viper::register!(register);

fn register(m: &mut Mod) {
    let st = Rc::new(RefCell::new(State { on: true, ..State::default() }));

    let s = st.clone();
    m.on_start(move |g| {
        let s = s.clone();
        g.every(TICK_MS, move |g| {
            let mut st = s.borrow_mut();
            if st.on {
                // Un error de un tick (modelo cargando, ped que se fue) no corta el multijugador.
                if let Err(e) = tick(g, &mut st) {
                    viper::log!("blacksi-mp: {e:?}");
                }
            }
            Ok(Flow::Continue)
        });
        g.notify("Blacksi MP listo (F3 prende/apaga).")
    });

    let s = st;
    m.action("mp_toggle", Key::F3, move |g| {
        let mut st = s.borrow_mut();
        st.on = !st.on;
        if !st.on {
            remove_ghost(g, &mut st);
        }
        g.notify(if st.on { "Multijugador: ON" } else { "Multijugador: OFF" })
    });
}

fn tick(g: &Game, st: &mut State) -> Result<()> {
    let me = g.player()?;
    let p = me.position()?;
    // En el menú y la carga el jugador está en el origen: no hay mundo donde poner al otro.
    if p.x.abs() < 50.0 && p.y.abs() < 50.0 {
        return Ok(());
    }
    st.seq += 1;
    g.write_mod_file("me.txt", format!("{} {} {} {} {}", st.seq, p.x, p.y, p.z, me.heading()?).as_bytes())?;

    let now = g.now_ms();
    if let Some((seq, at, heading)) = g.read_mod_file("peer.txt").ok().and_then(|b| parse(&b)) {
        if seq != st.peer_seq {
            st.peer_seq = seq;
            st.peer_seen_at = now;
            follow(g, st, at, heading)?;
        }
    }
    if st.ghost.is_some() && now.saturating_sub(st.peer_seen_at) > STALE_MS {
        remove_ghost(g, st);
        g.notify("El otro jugador se desconecto.")?;
    }
    Ok(())
}

/// Lleva al fantasma hacia la posicion del otro (lo crea si hace falta).
fn follow(g: &Game, st: &mut State, at: Vec3, heading: f32) -> Result<()> {
    let ghost = match st.ghost.and_then(|h| g.ped_from_handle(h)).filter(|p| p.is_alive()) {
        Some(p) => p,
        None => {
            // Devuelve ModelStreaming mientras carga el modelo: el proximo tick reintenta.
            let p = g.spawn_ped(g.player()?.model()?, at, heading)?;
            p.set_relationship_group(RelationshipGroup::PLAYER)?;
            let _ = g.add_blip_on_ped(BlipType::FRIENDLY, &p);
            st.ghost = Some(p.handle()?);
            st.walking_to = None;
            g.notify("Se conecto el otro jugador.")?;
            return Ok(());
        }
    };
    let here = ghost.position()?;
    let d = dist(here, at);
    if d > SNAP_M {
        ghost.teleport(at)?;
        ghost.set_heading(heading)?;
        st.walking_to = None;
    } else if d > NEAR_M {
        // Se repite la orden solo si el destino cambio bastante: cada orden nueva corta el paso.
        if st.walking_to.is_none_or(|w| dist(w, at) > 0.75) {
            ghost.go_to(at, if d > 4.0 { Gait::Run } else { Gait::Walk })?;
            st.walking_to = Some(at);
        }
    } else if st.walking_to.take().is_some() {
        ghost.clear_tasks()?;
        ghost.set_heading(heading)?;
    }
    Ok(())
}

fn remove_ghost(g: &Game, st: &mut State) {
    if let Some(p) = st.ghost.take().and_then(|h| g.ped_from_handle(h)) {
        let _ = p.entity().delete();
    }
    st.walking_to = None;
}

fn dist(a: Vec3, b: Vec3) -> f32 {
    let (x, y, z) = (a.x - b.x, a.y - b.y, a.z - b.z);
    libm_sqrt(x * x + y * y + z * z)
}

/// Raiz cuadrada sin std (Newton, alcanza para distancias en metros).
fn libm_sqrt(v: f32) -> f32 {
    if v <= 0.0 {
        return 0.0;
    }
    let mut r = if v > 1.0 { v / 2.0 } else { 1.0 };
    for _ in 0..12 {
        r = 0.5 * (r + v / r);
    }
    r
}

/// "seq x y z heading".
fn parse(b: &[u8]) -> Option<(u64, Vec3, f32)> {
    let s = core::str::from_utf8(b).ok()?;
    let mut it = s.split_ascii_whitespace();
    let seq = it.next()?.parse().ok()?;
    let mut f = || it.next()?.parse::<f32>().ok();
    let (x, y, z, h) = (f()?, f()?, f()?, f()?);
    Some((seq, Vec3 { x, y, z }, h))
}

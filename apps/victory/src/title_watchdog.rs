//! The title's hang watchdog, made to wait instead of ending the run.
//!
//! The retail image runs a thread (function at RVA 0x2215a60) that wakes once a second and checks
//! that the game's threads still report in. When one has not for its limit (30 checks of the
//! main heartbeat, or a registered thread's own limit), it ends the run on purpose: it calls a
//! report hook, then writes to address 0 (`mov dword [0], 0`, crashes.log's "write 0x0" at
//! +0x2215c35 and +0x2215da9). On a console a stall that long is a hang; here it is a PC that took
//! that long (memory pressure, a driver hiccup, pipelines being made), and the game would go on.
//!
//! Both places are patched to set the counter back to 30 and keep checking, so a long stall is a
//! long stall and not a crash. `VICTORY_TITLE_WATCHDOG=1` leaves the title's behaviour. Every
//! site is checked against its stock bytes (kept as BLAKE3 hashes) before anything is written.

use victory_loader::PreparedImage;

/// `call` (thread id), the report hook and the write to 0, in the per-thread branch: replaced by
/// `mov ebx, 30; jmp +5` to where the loop goes on (RVA 0x2215c41).
const PER_THREAD: u32 = 0x0221_5c16;
const STOCK_PER_THREAD: &str = "234332c389e5d77a2794ed9080b1cd2cc36968306ac5248edb668a46e8670eb9";
const PER_THREAD_LEN: usize = 43;
/// The same in the heartbeat branch: `mov eax, 30; jmp +0x28` to RVA 0x2215db7.
const HEARTBEAT: u32 = 0x0221_5d8a;
const STOCK_HEARTBEAT: &str = "fda289f4bc58204d9ea5edb09e7cf98362136ec2ae37281010ef826bb52bf797";
const HEARTBEAT_LEN: usize = 45;

/// Patches the watchdog out of `image` when it is the known build; otherwise leaves it and says why.
pub(super) fn prepare(image: &mut PreparedImage) -> Result<(), &'static str> {
    if std::env::var("VICTORY_TITLE_WATCHDOG").as_deref() == Ok("1") {
        return Err("kept (VICTORY_TITLE_WATCHDOG=1)");
    }
    let (a, b) = (site(image, PER_THREAD, PER_THREAD_LEN)?, site(image, HEARTBEAT, HEARTBEAT_LEN)?);
    if blake3::hash(&image.bytes[a.clone()]).to_hex().as_str() != STOCK_PER_THREAD
        || blake3::hash(&image.bytes[b.clone()]).to_hex().as_str() != STOCK_HEARTBEAT
    {
        return Err("kept (not the known build)");
    }
    write(&mut image.bytes[a], &[0xbb, 30, 0, 0, 0], 0x2215c41 - (PER_THREAD + 7));
    write(&mut image.bytes[b], &[0xb8, 30, 0, 0, 0], 0x2215db7 - (HEARTBEAT + 7));
    Ok(())
}

fn site(image: &PreparedImage, rva: u32, len: usize) -> Result<core::ops::Range<usize>, &'static str> {
    let at = image.info.rva_to_file_offset(rva).ok_or("kept (site not in the image)")? as usize;
    (at + len <= image.bytes.len()).then_some(at..at + len).ok_or("kept (site not in the image)")
}

/// `mov reg, 30` then `jmp rel8` to `to` (counted from the end of the jump), the rest `nop`.
fn write(bytes: &mut [u8], mov: &[u8; 5], to: u32) {
    bytes.fill(0x90);
    bytes[..5].copy_from_slice(mov);
    bytes[5] = 0xeb;
    bytes[6] = u8::try_from(to).expect("short jump");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jumps_land_where_the_loop_goes_on() {
        let mut b = [0u8; PER_THREAD_LEN];
        write(&mut b, &[0xbb, 30, 0, 0, 0], 0x2215c41 - (PER_THREAD + 7));
        assert_eq!(PER_THREAD as usize + 7 + b[6] as usize, 0x2215c41);
        let mut b = [0u8; HEARTBEAT_LEN];
        write(&mut b, &[0xb8, 30, 0, 0, 0], 0x2215db7 - (HEARTBEAT + 7));
        assert_eq!(HEARTBEAT as usize + 7 + b[6] as usize, 0x2215db7);
        assert!(b[7..].iter().all(|&x| x == 0x90));
    }
}

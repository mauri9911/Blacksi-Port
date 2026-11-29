//! The paired-lanes form ([`super::super::paired_lanes`]): what it takes and what it refuses,
//! translated only (nothing runs on a GPU).
//! (Vilocity: these tests and their encoders are TaynanGT/Vice-Tay's, commit 5e588e8d, after
//! fork pull request #993 and darkworldhm 08fdf0b; GPL-3.0-or-later, as this.)

use super::*;

const EXEC: u32 = 126;
const LIT: u32 = 255;

const fn v(n: u32) -> u32 {
    256 + n
}

const fn k(n: u32) -> u32 {
    128 + n
}

const fn sop1(op: u32, sdst: u32, src0: u32) -> u32 {
    0xBE80_0000 | sdst << 16 | op << 8 | src0
}

const fn vop1(op: u32, vdst: u32, src0: u32) -> u32 {
    0x7E00_0000 | vdst << 17 | op << 9 | src0
}

const fn vop2(op: u32, vdst: u32, src0: u32, vsrc1: u32) -> u32 {
    op << 25 | vdst << 17 | vsrc1 << 9 | src0
}

const fn vopc(op: u32, src0: u32, vsrc1: u32) -> u32 {
    0x7C00_0000 | op << 17 | vsrc1 << 9 | src0
}

/// `buffer_store_dword v<data>, v<addr>, s[8:11], 0 offen offset:<offset>`
const fn store(data: u32, addr: u32, offset: u32) -> [u32; 2] {
    [0xE070_1000 | offset, 0x8002_0000 | data << 8 | addr]
}

/// `v<regs>` stored as each thread's dwords of the UAV, the thread's index (v0) times 16 on.
fn stores(regs: [u32; 4]) -> Vec<u32> {
    let mut w = vec![vop2(0x1A, 15, k(4), 0)]; // v_lshlrev_b32 v15, 4, v0
    for (n, r) in regs.into_iter().enumerate() {
        w.extend(store(r, 15, 4 * n as u32));
    }
    w
}

/// The wave OR of v7 into s7 ([`super::super::wave::WAVE_OR_V7_TO_S7`]) with its `v_or_b32`s
/// made VOP2 `op` (3: `v_add_f32`, a whole-wave float sum).
fn fp32_reduce(op: u32) -> Vec<u32> {
    let mut words = super::super::wave::WAVE_OR_V7_TO_S7.to_vec();
    for w in &mut words {
        if *w >> 25 == 28 {
            *w = (*w & 0x01ff_ffff) | op << 25;
        }
    }
    words
}

/// A whole-wave sum by VOP2 `op` of s1 (as float bits) over a sparse EXEC across both halves,
/// the lanes whose `t & 3` is 1, 2 or 3 adding `other` instead; every lane stores the sum.
fn fp32_program(op: u32, other: [u32; 3]) -> NativeProgram {
    let mut body = vec![vop1(1, 7, 1), vop2(0x1b, 4, k(3), 0)];
    for (i, bits) in other.into_iter().enumerate() {
        body.extend([
            vopc(0xc5, k(i as u32 + 1), 4), // v_cmp_ne_u32 vcc, i+1, v4
            vop2(1, 7, LIT, 7),
            bits, // v_cndmask_b32 v7, bits, v7, vcc
        ]);
    }
    body.extend([
        sop1(4, 12, EXEC),
        vop2(0x1d, 5, k(45), 0), // sparse EXEC across either half
        vopc(0xd4, 0, 5),
    ]);
    body.extend(fp32_reduce(op));
    body.extend([sop1(4, EXEC, 12), vop1(1, 9, 7)]);
    body.extend(stores([9, 0, 0, 0]));
    native(&body)
}

#[test]
fn paired_lds_takes_order_free_atomics() {
    assert!(lower::supports_paired_lds("ds_add_u32"));
    assert!(lower::supports_paired_lds("ds_or_b32"));
    assert!(!lower::supports_paired_lds("ds_add_rtn_u32"));
    assert!(!lower::supports_paired_lds("ds_add_f32"));
}

/// Without `VICTORY_WAVE_PAIRS_FP32` and off the default list, a whole-wave float sum is
/// refused: its order of additions is right only in the guest's float mode. (In a process of
/// its own, which has the switch unset.)
#[test]
fn paired_fp32_refuses_an_unconfirmed_guest_mode() {
    const TEST: &str = "WAVE64_FP32_MODE_TEST";
    if std::env::var_os(TEST).is_some() {
        let program = fp32_program(3, [0; 3]);
        let p = crate::spill::build(&program).unwrap();
        let bytes = crate::dxbc::build(&[]);
        let c = crate::dxbc::Container::parse(&bytes).unwrap();
        let old = lower::TEST_HOST_WAVE.replace(Some(32));
        let result = super::super::paired_lanes(&c, &program, &p);
        lower::TEST_HOST_WAVE.set(old);
        assert!(matches!(
            result,
            Err(ShaderError::Unsupported {
                what: "paired FP32 reduction requires a confirmed non-IEEE RNE/FTZ guest mode",
                ..
            })
        ));
        return;
    }
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["paired_fp32_refuses_an_unconfirmed_guest_mode", "--nocapture"])
        .env(TEST, "1")
        .env_remove("VICTORY_WAVE_PAIRS_FP32")
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
}

/// The water's whole-wave sums as the console compiler expands them (the transmission
/// volumetrics programs 5dc3b25986622949 and 6f225b641c5b0708): two FP32 sums in a row, the
/// first leaving its partial sums in v1 and v2, which the second clears in every lane
/// (`v_cndmask_b32 v1, 0, v7, s[4:5]`, `v_permlanex16_b32 v2, v1, 0, 0`); then the 64-bit
/// float count of the lanes (a sum of `term`, 1.0 in the water: `None` a uniform that is not
/// a constant). `seen`: the second sum's partials are read afterwards.
fn water_sums(seen: bool, term: Option<u32>) -> NativeProgram {
    let mut body = vec![
        vop1(1, 7, 1), // v_mov_b32 v7, s1
        sop1(4, 12, EXEC),
        vop2(0x1d, 5, k(45), 0), // sparse EXEC across either half
        vopc(0xd4, 0, 5),
    ];
    body.extend(fp32_reduce(3));
    body.push(vop1(1, 8, 7)); // v_mov_b32 v8, s7: the first sum
    body.extend(fp32_reduce(3));
    body.push(vop1(1, 10, k(0))); // v_mov_b32 v10, 0
    match term {
        Some(hi) => body.extend([vop1(1, 11, LIT), hi]),
        None => body.push(vop1(1, 11, 2)), // v_mov_b32 v11, s2
    }
    body.extend([
        0xBE92_25C1, // s_or_saveexec_b64 s[18:19], -1
        0x7E04_0280, // v_mov_b32 v2, 0
        0x7E06_0280, // v_mov_b32 v3, 0
        0xD501_0002,
        0x004A_1502, // v_cndmask_b32 v2, v2, v10, s[18:19]
        0xD501_0003,
        0x004A_1703, // v_cndmask_b32 v3, v3, v11, s[18:19]
    ]);
    for dpp in [0xDE54_C100, 0x9360_1200, 0x0009_2400] {
        body.extend([
            0x7E08_02E9,
            dpp | 2, // v_mov_b32 v4, v2 dpp8:[...]
            0x7E0A_02E9,
            dpp | 3, // v_mov_b32 v5, v3 dpp8:[...]
            0xD564_0002,
            0x0002_0504, // v_add_f64 v[2:3], v[4:5], v[2:3]
        ]);
    }
    body.extend([
        0x7E08_02FA,
        0xFF09_4002, // v_mov_b32 v4, v2 row_mirror bound_ctrl:1
        0x7E0A_02FA,
        0xFF09_4003, // v_mov_b32 v5, v3 row_mirror bound_ctrl:1
        0xD564_0002,
        0x0002_0504,
        0xD778_0004,
        0x0201_0102, // v_permlanex16_b32 v4, v2, 0, 0
        0xD778_0005,
        0x0201_0103, // v_permlanex16_b32 v5, v3, 0, 0
        0xD564_0002,
        0x0002_0504,
        0xD760_0010,
        0x0001_4102, // v_readlane_b32 s16, v2, 32
        0xD760_0011,
        0x0001_4103, // v_readlane_b32 s17, v3, 32
        0xD564_0002,
        0x0002_0410, // v_add_f64 v[2:3], s[16:17], v[2:3]
        0xD760_0010,
        0x0001_0102, // v_readlane_b32 s16, v2, 0
        0xD760_0011,
        0x0001_0103, // v_readlane_b32 s17, v3, 0
        sop1(3, 14, 16),
        sop1(3, 15, 17),
        sop1(4, EXEC, 18), // s_mov_b64 exec, s[18:19]
        sop1(4, EXEC, 12),
        vop1(1, 9, 7),   // the second sum
        vop1(1, 10, 14), // the count's low dword
        vop1(1, 11, if seen { v(1) } else { 15 }),
    ]);
    body.extend(stores([8, 9, 10, 11]));
    native(&body)
}

/// With the guest's float mode confirmed, the water's sums translate in the paired form; a
/// partial sum read afterwards, or a 64-bit sum that may round, is refused. (In a process of
/// its own, which has the switch set.)
#[test]
fn paired_fp32_takes_the_water_sums() {
    const TEST: &str = "WAVE64_FP32_WATER_TEST";
    if std::env::var_os(TEST).is_some() {
        let bytes = crate::dxbc::build(&[]);
        let c = crate::dxbc::Container::parse(&bytes).unwrap();
        let translate = |program: NativeProgram| {
            let p = crate::spill::build(&program).unwrap();
            let old = lower::TEST_HOST_WAVE.replace(Some(32));
            let r = super::super::paired_lanes(&c, &program, &p).map(|(_, wave)| wave);
            lower::TEST_HOST_WAVE.set(old);
            r
        };
        let one = Some(0x3FF0_0000);
        assert!(matches!(translate(water_sums(false, one)), Ok(Some(32))));
        // -1.0 and 0.0 count too
        assert!(matches!(translate(water_sums(false, Some(0xBFF0_0000))), Ok(Some(32))));
        assert!(matches!(translate(water_sums(false, Some(0))), Ok(Some(32))));
        // a partial sum read afterwards is no full reduction
        assert!(matches!(
            translate(water_sums(true, one)),
            Err(ShaderError::Unsupported {
                what: "a paired FP32 section without a proven full reduction",
                ..
            })
        ));
        // 64-bit float sums that may round (2^1023 overflows), or of a term not known: refused
        for term in [Some(0x7FE0_0000), None] {
            assert!(matches!(
                translate(water_sums(false, term)),
                Err(ShaderError::Unsupported { what: "a paired FP64 reduction", .. })
            ));
        }
        return;
    }
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["paired_fp32_takes_the_water_sums", "--nocapture"])
        .env(TEST, "1")
        .env("VICTORY_WAVE_PAIRS_FP32", "non-ieee-rne-ftz")
        .env_remove("VICTORY_SHADER_OPT")
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn paired_permute_rejects_gds() {
    // v_mov_b32 v2, 11; ds_bpermute_b32 v1, v0, v2 gds
    let mut body = vec![vop1(0x01, 2, k(11)), 0xdace_0000, 0x0100_0200];
    body.extend(stores([1, 0, 2, 0]));
    let native = native(&body);
    let p = crate::spill::build(&native).unwrap();
    let bytes = crate::dxbc::build(&[]);
    let c = crate::dxbc::Container::parse(&bytes).unwrap();
    let old = lower::TEST_HOST_WAVE.replace(Some(32));
    let result = super::super::paired_lanes(&c, &native, &p);
    lower::TEST_HOST_WAVE.set(old);
    assert!(matches!(result, Err(ShaderError::Unsupported { what: "GDS", .. })));
}

/// A host group has 32 KiB of LDS: the program's, and with several host waves `wave_base`'s
/// counter behind it.
#[test]
fn paired_lds_respects_host_shared_memory_limit() {
    let mut body = vec![
        vop2(0x1a, 1, k(2), 0),
        0xd834_0000,
        0x0000_0001, // ds_write_b32 v1, v0
    ];
    body.extend(stores([0; 4]));
    let bytes = crate::dxbc::build(&[]);
    let c = crate::dxbc::Container::parse(&bytes).unwrap();
    let old = lower::TEST_HOST_WAVE.replace(Some(32));
    for (threads, lds_units, allowed) in [(64, 64, true), (64, 65, false), (128, 64, false)] {
        let mut native = native(&body);
        let StageIo::Cs(cs) = &mut native.io else {
            unreachable!()
        };
        cs.threads = [threads, 1, 1];
        cs.rsrc2 |= lds_units << 15;
        let p = crate::spill::build(&native).unwrap();
        assert_eq!(
            super::super::paired_lanes(&c, &native, &p).is_ok(),
            allowed,
            "{threads} threads, {lds_units} LDS units"
        );
    }
    lower::TEST_HOST_WAVE.set(old);
}

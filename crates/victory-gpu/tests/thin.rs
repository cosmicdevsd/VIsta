//! `VICTORY_THIN=1` through the title's own interface: lists recorded by several threads at
//! once, reset right after they are given to a queue, two queues that wait for each other's
//! values in the middle of a list, lists let go of unsubmitted, and a present each frame.
//! The same run without the switch is the control. (An integration test, as the crate's
//! unit tests leave the translation out: `list::thin`.)
#![cfg(windows)]

use std::ffi::c_void;
use std::sync::atomic::{AtomicU64, Ordering::SeqCst};
use std::time::{Duration, Instant};
use victory_gpu::object::{Iid, guid};

type Raw = *const c_void;
const LEVEL: Iid = guid(0x189819f1, 0x1db6, 0x4b57, [0xbe, 0x54, 0x18, 0x21, 0x33, 0x9b, 0x85, 0xf7]);
const QUEUE: Iid = guid(0x0ec870a6, 0x5d7e, 0x4c22, [0x8c, 0xfc, 0x5b, 0xaa, 0xe0, 0x76, 0x16, 0xed]);
const ALLOCATOR: Iid = guid(0x6102dee4, 0xaf59, 0x4b09, [0xb9, 0x99, 0xb4, 0x4d, 0x73, 0xf0, 0x9b, 0x24]);
const LIST: Iid = guid(0x5b160d0f, 0xac1b, 0x4185, [0x8b, 0xa8, 0xb3, 0xae, 0x42, 0xa5, 0xa4, 0x55]);
const FENCE: Iid = guid(0x0a753dcf, 0xc4d8, 0x4b91, [0xad, 0xf6, 0xbe, 0x5a, 0x60, 0xd9, 0x5a, 0x76]);

/// The method at `slot` of an object's table.
fn method<F: Copy>(object: usize, slot: usize) -> F {
    // SAFETY: an object of the crate's; the caller names the slot's signature.
    unsafe { std::mem::transmute_copy(&*(*(object as *const *const *const ())).add(slot)) }
}

fn call0(o: usize, slot: usize) -> i32 {
    method::<extern "system" fn(usize) -> i32>(o, slot)(o)
}
fn reset(list: usize, allocator: usize) {
    assert_eq!(method::<extern "system" fn(usize, usize, usize) -> i32>(list, 10)(list, allocator, 0), 0);
}
fn write64(list: usize, at: &AtomicU64, value: u64) {
    method::<extern "system" fn(usize, u64, u64, u32, u32)>(list, 70)(list, at.as_ptr() as u64, value, 0, 0);
}
/// The list waits until `at` is `value` or more.
fn wait64(list: usize, at: &AtomicU64, value: u64) {
    method::<extern "system" fn(usize, u64, u32, u64)>(list, 72)(list, at.as_ptr() as u64, 7, value);
}
fn execute(queue: usize, lists: &[usize]) {
    method::<extern "system" fn(usize, u32, *const usize)>(queue, 10)(queue, lists.len() as u32, lists.as_ptr());
}
fn state_calls(list: usize) {
    let viewport = [0.0f32, 0.0, 64.0, 64.0, 0.0, 1.0];
    let constants = [1u32, 2, 3, 4];
    for i in 0..60u32 {
        method::<extern "system" fn(usize, u32)>(list, 20)(list, 4);
        method::<extern "system" fn(usize, u32, *const f32)>(list, 21)(list, 1, viewport.as_ptr());
        method::<extern "system" fn(usize, u32, u32, *const u32, u32)>(list, 39)(list, i % 8, 4, constants.as_ptr(), 0);
        method::<extern "system" fn(usize, u32, u32, u32)>(list, 38)(list, i % 8, i, 0);
        method::<extern "system" fn(usize, u32, u64)>(list, 42)(list, i % 8, 0);
    }
}

const THREADS: usize = 4;
const LISTS: usize = 25;
const FRAMES: u64 = 60;

#[test]
#[ignore = "run by `the_title_sees_the_same_with_and_without`"]
fn title() {
    let null: Raw = std::ptr::null();
    let mut device = 0usize;
    let parameters = [0x20a00u32; 32];
    victory_gpu::device::create(null.cast(), parameters.as_ptr(), &LEVEL, (&raw mut device).cast());
    assert_ne!(device, 0);
    let make = |slot: usize, iid: &Iid| -> usize {
        let mut out = 0usize;
        match slot {
            8 => method::<extern "system" fn(usize, *const [u32; 4], *const Iid, *mut usize) -> i32>(device, 8)(device, &[0; 4], iid, &mut out),
            9 => method::<extern "system" fn(usize, u32, *const Iid, *mut usize) -> i32>(device, 9)(device, 0, iid, &mut out),
            _ => method::<extern "system" fn(usize, u64, u32, *const Iid, *mut usize) -> i32>(device, 36)(device, 0, 0, iid, &mut out),
        };
        assert_ne!(out, 0, "slot {slot}");
        out
    };
    let (q1, q2, fence) = (make(8, &QUEUE), make(8, &QUEUE), make(36, &FENCE));
    let allocator = make(9, &ALLOCATOR);
    let list = || {
        let mut out = 0usize;
        method::<extern "system" fn(usize, u32, u32, usize, usize, *const Iid, *mut usize) -> i32>(device, 12)(
            device, 0, 0, allocator, 0, &LIST, &mut out,
        );
        assert_ne!(out, 0);
        assert_eq!(call0(out, 9), 0);
        out
    };
    let lists: Vec<Vec<usize>> = (0..THREADS).map(|_| (0..LISTS).map(|_| list()).collect()).collect();
    let (first, second, lost) = (list(), list(), list());
    let done: Vec<AtomicU64> = (0..THREADS * LISTS).map(|_| AtomicU64::new(0)).collect();
    let [x, y, z, never] = [const { AtomicU64::new(0) }; 4];
    let began = Instant::now();
    let mut recording = Duration::ZERO;
    for frame in 1..=FRAMES {
        let record = Instant::now();
        std::thread::scope(|s| {
            for (t, mine) in lists.iter().enumerate() {
                let done = &done;
                s.spawn(move || {
                    for (i, &l) in mine.iter().enumerate() {
                        reset(l, allocator);
                        state_calls(l);
                        write64(l, &done[t * LISTS + i], frame);
                        assert_eq!(call0(l, 9), 0);
                    }
                });
            }
        });
        recording += record.elapsed();
        // Each queue's list stands at a value the other's writes before its own wait.
        reset(first, allocator);
        write64(first, &x, frame);
        wait64(first, &y, frame);
        write64(first, &z, frame);
        call0(first, 9);
        reset(second, allocator);
        wait64(second, &x, frame);
        write64(second, &y, frame);
        call0(second, 9);
        execute(q2, &[second]);
        execute(q1, &[first]);
        for mine in &lists {
            execute(q1, mine);
        }
        // Let go of unsubmitted: what it recorded never runs.
        reset(lost, allocator);
        state_calls(lost);
        write64(lost, &never, frame);
        call0(lost, 9);
        reset(lost, allocator);
        // The title may record into them again at once.
        reset(first, allocator);
        reset(second, allocator);
        assert_eq!(method::<extern "system" fn(usize, usize, u64) -> i32>(q1, 14)(q1, fence, frame), 0);
        method::<extern "system" fn(usize, u32, Raw, Raw) -> i32>(q1, 30)(q1, 0, null, null);
        let asked = Instant::now();
        while method::<extern "system" fn(usize) -> u64>(fence, 8)(fence) < frame {
            assert!(asked.elapsed() < Duration::from_secs(15), "frame {frame} never finished");
            std::thread::yield_now();
        }
        assert!(done.iter().all(|d| d.load(SeqCst) == frame), "a list of frame {frame} had not run at its fence");
        assert_eq!([&x, &y, &z, &never].map(|v| v.load(SeqCst)), [frame, frame, frame, 0]);
        call0(first, 9);
        call0(second, 9);
        call0(lost, 9);
    }
    println!(
        "thin={}: {FRAMES} frames in {:.0} ms, {:.2} ms a frame recording",
        std::env::var("VICTORY_THIN").unwrap_or_default(),
        began.elapsed().as_secs_f64() * 1e3,
        recording.as_secs_f64() * 1e3 / FRAMES as f64
    );
    for l in lists.concat().into_iter().chain([first, second, lost]) {
        assert_eq!(call0(l, 2), 0);
    }
}

#[test]
fn the_title_sees_the_same_with_and_without() {
    for thin in ["0", "1"] {
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "title", "--ignored", "--nocapture"])
            .env("VICTORY_THIN", thin)
            .env("VICTORY_ASYNC_SUBMIT", "1")
            .env("VICTORY_RELAY", "1")
            .env("VICTORY_LATE_WAIT", "2")
            .env("VICTORY_MERGE_SUBMISSIONS", "1")
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&out.stdout);
        println!("{text}");
        assert!(out.status.success(), "VICTORY_THIN={thin}: {text}\n{}", String::from_utf8_lossy(&out.stderr));
    }
}

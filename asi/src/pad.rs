//! Controller and keyboard presses for the radio wheel: hold d-pad left (the wheel) and press B for Deezer's next song,
//! X to go back, d-pad up / down for the station's volume (volume.rs); on the keyboard hold the left arrow and press
//! the up / down arrows. Read straight from the controller through XInput (as larp reads it) and the keyboard through
//! GetAsyncKeyState, only while the game window is in front; link.rs acts on a press only while the player's car radio
//! plays our station. `controller_skip = false` / `volume_control = false` in vi_radio.toml turn skipping / volume off.
//! The game sees the buttons too (with the wheel open X and B do nothing there). A held volume key repeats after a
//! short delay.

use crate::log;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::WAIT_OBJECT_0;
use windows_sys::Win32::Foundation::{FreeLibrary, HMODULE};
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows_sys::Win32::System::Threading::WaitForSingleObject;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

// XINPUT_GAMEPAD wButtons
const DPAD_UP: u16 = 0x0001;
const DPAD_DOWN: u16 = 0x0002;
const DPAD_LEFT: u16 = 0x0004;
const B: u16 = 0x2000;
const X: u16 = 0x4000;

// virtual-key codes of the keyboard's d-pad (bindings.ini: DpadLeft = Left, DpadUp = Up, DpadDown = Down)
const VK_LEFT: i32 = 0x25;
const VK_UP: i32 = 0x26;
const VK_DOWN: i32 = 0x28;

/// A press waits this long for link.rs (a busy tick can take a moment); older ones are dropped, never acted on late.
const FRESH: Duration = Duration::from_secs(2);
const POLL: Duration = Duration::from_millis(10);
/// An empty controller slot is slow to ask (XInput); empty ones are looked at this often.
const SCAN: Duration = Duration::from_secs(2);
/// A held volume key fires once at once, then repeats: first after REPEAT_DELAY, then every REPEAT_EVERY.
const REPEAT_DELAY: Duration = Duration::from_millis(450);
const REPEAT_EVERY: Duration = Duration::from_millis(140);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Skip { Next, Previous }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Event { Skip(Skip), VolumeUp, VolumeDown }

static STOP: AtomicBool = AtomicBool::new(false);
static DO_SKIP: AtomicBool = AtomicBool::new(true);
static DO_VOLUME: AtomicBool = AtomicBool::new(true);
static THREAD: Mutex<Option<JoinHandle<()>>> = Mutex::new(None);
static PRESSES: Mutex<Vec<(Instant, Event)>> = Mutex::new(Vec::new());

/// XINPUT_STATE
#[repr(C)]
#[derive(Default)]
struct State { packet: u32, buttons: u16, lt: u8, rt: u8, lx: i16, ly: i16, rx: i16, ry: i16 }
type GetState = unsafe extern "system" fn(u32, *mut State) -> u32;

fn presses() -> std::sync::MutexGuard<'static, Vec<(Instant, Event)>> { PRESSES.lock().unwrap_or_else(|p| p.into_inner()) }

/// The presses waiting for link.rs, oldest first, with when each was made; each is handed out once.
pub fn take() -> Vec<(Instant, Event)> {
    presses().drain(..).filter(|(t, _)| fresh(*t)).collect()
}

/// A press made at `t` may still be acted on (link.rs checks again right before acting).
pub fn fresh(t: Instant) -> bool { t.elapsed() < FRESH }

/// A press is waiting (link.rs then ticks at once).
pub fn pending() -> bool { presses().iter().any(|(t, _)| fresh(*t)) }

/// Start listening for the presses `skip` (XInput + keyboard: B / X with d-pad left) and `volume` (d-pad up / down
/// with d-pad left; keyboard: up / down arrows with the left arrow). Nothing is started when both are off.
pub fn start(skip: bool, volume: bool) {
    let mut t = match THREAD.lock() { Ok(t) => t, Err(_) => return };
    // an unload has begun (vi_link_stop): nothing new starts (checked under the lock stop() takes)
    if t.is_some() || crate::QUIT.load(Ordering::SeqCst) || !(skip || volume) { return; }
    DO_SKIP.store(skip, Ordering::SeqCst);
    DO_VOLUME.store(volume, Ordering::SeqCst);
    STOP.store(false, Ordering::SeqCst);
    match std::thread::Builder::new().name("vi_radio pad".into()).spawn(run) {
        Ok(h) => { *t = Some(h); }
        Err(e) => log(&format!("pad: thread spawn failed: {e}")),
    }
}

/// Stop the thread and wait for it (up to 5 s). true = gone.
pub fn stop() -> bool {
    STOP.store(true, Ordering::SeqCst);
    let h = match THREAD.lock() { Ok(mut t) => t.take(), Err(_) => return false };
    let Some(h) = h else { return true };
    use std::os::windows::io::AsRawHandle;
    if unsafe { WaitForSingleObject(h.as_raw_handle() as _, 5000) } != WAIT_OBJECT_0 {
        log("pad: thread did not stop within 5 s");
        if let Ok(mut t) = THREAD.lock() { *t = Some(h); }
        return false;
    }
    let _ = h.join();
    true
}

/// XInput, loaded here (no import of ours, so no load failure where it is missing); run() frees it when it ends.
fn xinput() -> Option<(HMODULE, GetState)> {
    for name in ["xinput1_4.dll", "xinput9_1_0.dll"] {
        let w: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
        unsafe {
            let m = LoadLibraryW(w.as_ptr());
            if m.is_null() { continue; }
            if let Some(f) = GetProcAddress(m, b"XInputGetState\0".as_ptr()) {
                return Some((m, std::mem::transmute::<unsafe extern "system" fn() -> isize, GetState>(f)));
            }
            FreeLibrary(m);
        }
    }
    None
}

/// The foreground window belongs to this process (the game), so a press meant for another window is not taken.
fn game_in_front() -> bool {
    unsafe {
        let w = GetForegroundWindow();
        if w.is_null() { return false; }
        let mut pid = 0u32;
        GetWindowThreadProcessId(w, &mut pid);
        pid == std::process::id()
    }
}

/// A held volume key: the new press fires at once (edge), a hold repeats after REPEAT_DELAY then every REPEAT_EVERY.
#[derive(Default)]
struct Hold { next: Option<Instant> }

impl Hold {
    fn step(&mut self, down: bool, edge: bool, t: Instant) -> bool {
        if !down { self.next = None; return false; }
        if edge { self.next = Some(t + REPEAT_DELAY); return true; }
        if self.next.is_some_and(|at| t >= at) { self.next = Some(t + REPEAT_EVERY); return true; }
        false
    }
}

/// One controller's new reading: its buttons now (`now`) and at the last poll (`last`), at time `t`.
struct Pad { last: u16, up: Hold, down: Hold }

impl Pad {
    fn new() -> Self { Self { last: 0, up: Hold::default(), down: Hold::default() } }
    /// The button that went down since the last poll: `bit` pressed now and not before.
    fn edge(&self, now: u16, bit: u16) -> bool { now & bit != 0 && self.last & bit == 0 }
    fn events(&mut self, now: u16, front: bool, t: Instant) -> Vec<Event> {
        let left = front && now & DPAD_LEFT != 0;
        let mut out = Vec::new();
        if DO_SKIP.load(Ordering::Relaxed) && left {
            let up = self.edge(now, B);
            let prev = self.edge(now, X);
            if up { out.push(Event::Skip(Skip::Next)); }
            if prev { out.push(Event::Skip(Skip::Previous)); }
        }
        if DO_VOLUME.load(Ordering::Relaxed) && left {
            if self.up.step(now & DPAD_UP != 0, self.edge(now, DPAD_UP), t) { out.push(Event::VolumeUp); }
            if self.down.step(now & DPAD_DOWN != 0, self.edge(now, DPAD_DOWN), t) { out.push(Event::VolumeDown); }
        } else {
            self.up.step(false, false, t);
            self.down.step(false, false, t);
        }
        self.last = now;
        out
    }
}

/// The keyboard's d-pad keys (left arrow with the up / down arrows), read through GetAsyncKeyState.
#[derive(Default)]
struct Keys { prev_up: bool, prev_down: bool, up: Hold, down: Hold }

impl Keys {
    fn down(vk: i32) -> bool { unsafe { (GetAsyncKeyState(vk) as u16 & 0x8000) != 0 } }
    fn events(&mut self, front: bool, t: Instant) -> Vec<Event> {
        let mut out = Vec::new();
        // only ask the keyboard while it can matter
        let (left, up, down) = if front && DO_VOLUME.load(Ordering::Relaxed) {
            (Self::down(VK_LEFT), Self::down(VK_UP), Self::down(VK_DOWN))
        } else { (false, false, false) };
        let up_edge = up && !self.prev_up;
        let down_edge = down && !self.prev_down;
        self.prev_up = up;
        self.prev_down = down;
        if left {
            if self.up.step(up, up_edge, t) { out.push(Event::VolumeUp); }
            if self.down.step(down, down_edge, t) { out.push(Event::VolumeDown); }
        }
        if !left || !up { self.up.step(false, false, t); }
        if !left || !down { self.down.step(false, false, t); }
        out
    }
}

fn push(events: Vec<Event>, t: Instant) {
    if events.is_empty() { return; }
    let mut p = presses();
    p.retain(|(t, _)| t.elapsed() < FRESH); // none taken (the link thread gone): no pile-up
    p.extend(events.into_iter().map(|e| (t, e)));
}

fn run() {
    let Some((module, get)) = xinput() else { log("pad: XInput not found; no controller skip or volume"); return };
    if DO_SKIP.load(Ordering::Relaxed) { log("pad: hold d-pad left (radio wheel) and press B = next song, X = previous"); }
    if DO_VOLUME.load(Ordering::Relaxed) { log("pad: hold d-pad left (radio wheel) and press d-pad up/down = volume (keyboard: hold left arrow, press up/down)"); }
    let mut pads: [Pad; 4] = std::array::from_fn(|_| Pad::new());
    let mut connected = [false; 4];
    let mut keys = Keys::default();
    let mut next_scan = Instant::now();
    while !STOP.load(Ordering::SeqCst) {
        let t = Instant::now();
        let scan = t >= next_scan;
        if scan { next_scan = t + SCAN; }
        let front = game_in_front();
        for i in 0..4 {
            if !connected[i] && !scan { continue; }
            let mut s = State::default();
            let ok = unsafe { get(i as u32, &mut s) } == 0;
            let now = if ok { s.buttons } else { 0 };
            if ok != connected[i] {
                log(&format!("pad: controller {} {}", i + 1, if ok { "connected" } else { "gone" }));
                connected[i] = ok;
                // the first reading is the baseline: buttons already down then (held through a reconnect, or at
                // start) are not new presses
                pads[i] = Pad::new();
                pads[i].last = now;
                continue;
            }
            if !ok { pads[i].last = 0; continue; }
            let ev = pads[i].events(now, front, t);
            push(ev, t);
        }
        push(keys.events(front, t), t);
        std::thread::sleep(POLL);
    }
    unsafe { FreeLibrary(module); }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pad(last: u16, now: u16) -> Vec<Event> {
        let mut p = Pad::new();
        p.last = last;
        p.events(now, true, Instant::now())
    }

    #[test]
    fn x_and_b_skip_only_with_dpad_left_held() {
        assert_eq!(pad(0, X), vec![]);                                   // X alone: the game's
        assert_eq!(pad(DPAD_LEFT, DPAD_LEFT | X), vec![Event::Skip(Skip::Previous)]);
        assert_eq!(pad(DPAD_LEFT, DPAD_LEFT | B), vec![Event::Skip(Skip::Next)]);
        assert_eq!(pad(0, DPAD_LEFT | X), vec![Event::Skip(Skip::Previous)]); // both in the same poll
        assert_eq!(pad(DPAD_LEFT | X, DPAD_LEFT | X), vec![]);           // held: once, not every poll
        assert_eq!(pad(X, DPAD_LEFT | X), vec![]);                       // X first, then the wheel: not a new press
        assert_eq!(pad(DPAD_LEFT, DPAD_LEFT | X | B), vec![Event::Skip(Skip::Next), Event::Skip(Skip::Previous)]);
    }

    #[test]
    fn volume_needs_the_wheel_and_is_a_press_event() {
        assert_eq!(pad(0, DPAD_UP), vec![]);                             // up alone: the game's
        assert_eq!(pad(DPAD_LEFT, DPAD_LEFT | DPAD_UP), vec![Event::VolumeUp]);
        assert_eq!(pad(DPAD_LEFT, DPAD_LEFT | DPAD_DOWN), vec![Event::VolumeDown]);
        assert_eq!(pad(0, DPAD_LEFT | DPAD_DOWN), vec![Event::VolumeDown]); // wheel and down in the same poll
        assert_eq!(pad(DPAD_LEFT | DPAD_UP, DPAD_LEFT | DPAD_UP), vec![]);  // held: the Hold repeats, not the edge
    }

    #[test]
    fn held_volume_key_repeats() {
        let t0 = Instant::now();
        let mut h = Hold::default();
        assert!(h.step(true, true, t0));                                  // first press
        assert!(!h.step(true, false, t0 + Duration::from_millis(200)));
        assert!(h.step(true, false, t0 + REPEAT_DELAY));                  // first repeat
        assert!(!h.step(true, false, t0 + REPEAT_DELAY + Duration::from_millis(50)));
        assert!(h.step(true, false, t0 + REPEAT_DELAY + REPEAT_EVERY));   // next repeat
        assert!(!h.step(false, false, t0 + Duration::from_secs(1)));      // released
        assert!(h.step(true, true, t0 + Duration::from_secs(2)));         // a fresh press fires at once
    }

    #[test]
    fn keyboard_edges_fire_on_press_only() {
        let t = Instant::now();
        let mut h = Hold::default();
        let mut prev = false;
        let mut run = |down: bool, at: Instant| { let e = down && !prev; prev = down; h.step(down, e, at) };
        assert!(run(true, t));
        assert!(!run(true, t + Duration::from_millis(100)));
        assert!(!run(false, t + Duration::from_millis(200)));
        assert!(run(true, t + Duration::from_millis(300)));
    }
}

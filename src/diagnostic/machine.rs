//! Ce qu'on demande a la machine : le temps de la carte graphique et la memoire
//! du jeu. Un fil a part s'en charge, tant que le tableau est ouvert.

use std::{
    sync::{
        Mutex, PoisonError,
        atomic::{AtomicBool, AtomicU64, Ordering::Relaxed},
    },
    thread,
    time::{Duration, Instant},
};

use bevy::{
    prelude::*,
    render::{
        RenderApp,
        render_resource::PollType,
        renderer::{
            PendingCommandBuffers, RenderDevice, RenderGraph, RenderGraphSystems, RenderQueue,
        },
    },
};

use super::is_open;

/// La precision du temps de la carte graphique.
const PRECISION: Duration = Duration::from_micros(250);
const MEMORY_EVERY: Duration = Duration::from_secs(1);

/// En octets ; 0 tant qu'on ne sait pas.
static MEMORY: AtomicU64 = AtomicU64::new(0);
static WATCHING: AtomicBool = AtomicBool::new(false);
static GPU: Mutex<Gpu> = Mutex::new(Gpu {
    time: Duration::ZERO,
    frames: 0,
    last: None,
});

struct Gpu {
    time: Duration,
    frames: u32,
    /// La fin de l'image d'avant.
    last: Option<Instant>,
}

impl Gpu {
    /// Une image envoyee a `sent` est finie. Elle a pu attendre son tour
    /// derriere celle d'avant : cette attente ne compte pas.
    fn finish(&mut self, sent: Instant, done: Instant) {
        let start = self.last.map_or(sent, |last| last.max(sent));
        self.time += done.saturating_duration_since(start);
        self.frames += 1;
    }
}

/// Le temps moyen d'une image depuis l'appel d'avant.
pub fn gpu_time() -> Option<Duration> {
    let mut gpu = GPU.lock().unwrap_or_else(PoisonError::into_inner);
    let time = gpu.time.checked_div(gpu.frames);
    (gpu.time, gpu.frames) = (Duration::ZERO, 0);
    time
}

pub fn memory() -> Option<u64> {
    Some(MEMORY.load(Relaxed)).filter(|&bytes| bytes > 0)
}

pub fn plug(app: &mut App) {
    let Some(render) = app.get_sub_app_mut(RenderApp) else {
        return;
    };
    render.add_systems(
        RenderGraph,
        (
            send_drawing
                .after(RenderGraphSystems::Render)
                .before(RenderGraphSystems::Submit),
            watch.in_set(RenderGraphSystems::Finish),
        )
            .run_if(is_open),
    );
}

/// Les cartes savent donner leur temps, mais pas a Bevy sur Mac : on regarde
/// donc partout quand le travail envoye est fini. La derniere etape, la copie
/// sur l'ecran, attend que celui-ci soit pret : elle part a part, sans compter.
fn send_drawing(mut pending: ResMut<PendingCommandBuffers>, queue: Res<RenderQueue>) {
    let mut drawing: Vec<_> = pending.finish().collect();
    let copy = drawing.pop();
    let sent = Instant::now();
    queue.submit(drawing);
    queue.on_submitted_work_done(move || {
        let mut gpu = GPU.lock().unwrap_or_else(PoisonError::into_inner);
        gpu.finish(sent, Instant::now());
    });
    pending.push(copy);
}

fn watch(queue: Res<RenderQueue>, device: Res<RenderDevice>) {
    queue.on_submitted_work_done(|| {
        let mut gpu = GPU.lock().unwrap_or_else(PoisonError::into_inner);
        gpu.last = Some(Instant::now());
    });
    if WATCHING.swap(true, Relaxed) {
        return;
    }
    let device = device.clone();
    thread::spawn(move || {
        let mut next = Instant::now();
        // Une erreur : la carte graphique a ete perdue, Bevy en reprend une.
        while is_open() && device.poll(PollType::Poll).is_ok() {
            if Instant::now() >= next {
                next = Instant::now() + MEMORY_EVERY;
                MEMORY.store(read_memory().unwrap_or(0), Relaxed);
            }
            thread::sleep(PRECISION);
        }
        WATCHING.store(false, Relaxed);
    });
}

/// Le meme nombre que dans le Moniteur d'activite.
#[cfg(target_os = "macos")]
fn read_memory() -> Option<u64> {
    // SAFETY : que des nombres, le systeme les remplit.
    let mut usage: libc::rusage_info_v4 = unsafe { std::mem::zeroed() };
    // SAFETY : `usage` a la forme que demande RUSAGE_INFO_V4.
    let error = unsafe {
        libc::proc_pid_rusage(
            std::process::id() as i32,
            libc::RUSAGE_INFO_V4,
            (&raw mut usage).cast(),
        )
    };
    (error == 0).then_some(usage.ri_phys_footprint)
}

#[cfg(not(target_os = "macos"))]
fn read_memory() -> Option<u64> {
    use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, get_current_pid};

    let id = get_current_pid().ok()?;
    let mut system = System::new().ok()?;
    system.refresh_processes_specifics(
        ProcessesToUpdate::Some(&[id]),
        true,
        ProcessRefreshKind::nothing().with_memory(),
    );
    system.process(id).map(|process| process.memory())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waiting_for_the_frame_before_does_not_count() {
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        let mut gpu = Gpu {
            time: Duration::ZERO,
            frames: 0,
            last: None,
        };
        gpu.finish(at(0), at(10));
        // La premiere arrive a l'ecran apres l'envoi de la deuxieme.
        gpu.last = Some(at(12));
        gpu.finish(at(4), at(15));
        gpu.last = Some(at(16));
        gpu.finish(at(20), at(22));
        assert_eq!((gpu.time.as_millis(), gpu.frames), (15, 3));
    }

    #[test]
    fn the_memory_is_known() {
        // Un programme de test pese au moins 1 Mo.
        assert!(read_memory().unwrap() > 1_000_000);
    }
}

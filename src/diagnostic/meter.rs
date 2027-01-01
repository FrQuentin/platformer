//! Le temps passe dans chaque systeme. Bevy annonce quand chacun commence et
//! finit, par des « spans » (voir bevy_ecs/trace dans Cargo.toml) ; on les
//! ecoute, mais seulement quand le tableau est ouvert.

use std::{
    cell::RefCell,
    collections::HashMap,
    fmt::Debug,
    sync::{
        Arc, Mutex, PoisonError,
        atomic::{AtomicU64, Ordering::Relaxed},
    },
    time::{Duration, Instant},
};

use bevy::log::{
    tracing::{
        Id, Subscriber,
        field::{Field, Visit},
        span::Attributes,
    },
    tracing_subscriber::{Layer, layer::Context, registry::LookupSpan},
};

use super::is_open;

/// Le temps d'un systeme, ou d'un groupe de systemes, depuis le dernier releve.
#[derive(Default)]
struct Meter {
    /// Du debut a la fin.
    total: AtomicU64,
    /// Sans ce qu'il a lance lui-meme, et qui est compte a part.
    own: AtomicU64,
}

type Meters = HashMap<String, Arc<Meter>>;

static SYSTEMS: Mutex<Option<Meters>> = Mutex::new(None);
static SCHEDULES: Mutex<Option<Meters>> = Mutex::new(None);

/// Un systeme commence, pas encore fini.
struct Running {
    id: Id,
    meter: Arc<Meter>,
    start: Instant,
    inside: Duration,
}

thread_local! {
    /// Ceux de ce fil : chacun est lance par celui d'avant.
    static RUNNING: RefCell<Vec<Running>> = const { RefCell::new(Vec::new()) };
}

pub struct Listener;

impl<S: Subscriber + for<'a> LookupSpan<'a>> Layer<S> for Listener {
    fn on_new_span(&self, span: &Attributes, id: &Id, context: Context<S>) {
        let meters = match span.metadata().name() {
            // Ses commandes, appliquees plus tard, sont a son compte.
            "system" | "system_commands" => &SYSTEMS,
            // Ceux-la sont annonces a chaque image.
            "schedule" if is_open() => &SCHEDULES,
            _ => return,
        };
        let mut name = Name(String::new());
        span.record(&mut name);
        let mut meters = meters.lock().unwrap_or_else(PoisonError::into_inner);
        let meter = meters.get_or_insert_default().entry(name.0).or_default();
        if let Some(span) = context.span(id) {
            span.extensions_mut().insert(meter.clone());
        }
    }

    fn on_enter(&self, id: &Id, context: Context<S>) {
        if !is_open() {
            return;
        }
        let Some(span) = context.span(id) else {
            return;
        };
        let Some(meter) = span.extensions().get::<Arc<Meter>>().cloned() else {
            return;
        };
        RUNNING.with_borrow_mut(|running| {
            running.push(Running {
                id: id.clone(),
                meter,
                start: Instant::now(),
                inside: Duration::ZERO,
            });
        });
    }

    fn on_exit(&self, id: &Id, _: Context<S>) {
        RUNNING.with_borrow_mut(|running| {
            // Commence avant l'ouverture du tableau : pas compte.
            let Some(done) = running.pop_if(|last| last.id == *id) else {
                return;
            };
            let time = done.start.elapsed();
            let own = time.saturating_sub(done.inside);
            done.meter.total.fetch_add(time.as_nanos() as u64, Relaxed);
            done.meter.own.fetch_add(own.as_nanos() as u64, Relaxed);
            if let Some(parent) = running.last_mut() {
                parent.inside += time;
            }
        });
    }
}

struct Name(String);

impl Visit for Name {
    fn record_str(&mut self, field: &Field, value: &str) {
        if field.name() == "name" {
            self.0 = value.into();
        }
    }

    fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
        if field.name() == "name" {
            self.0 = format!("{value:?}");
        }
    }
}

/// Ce qui a ete mesure depuis l'appel d'avant.
#[derive(Default)]
pub struct Reading {
    /// Chaque systeme, sans ce qu'il a lance.
    pub systems: Vec<(String, Duration)>,
    /// Chaque groupe, du debut a la fin.
    schedules: Vec<(String, Duration)>,
}

impl Reading {
    pub fn take() -> Self {
        Self {
            systems: empty(&SYSTEMS, |meter| &meter.own),
            schedules: empty(&SCHEDULES, |meter| &meter.total),
        }
    }

    pub fn schedule(&self, name: &str) -> Duration {
        find(&self.schedules, |other| other == name)
    }

    /// `name` : la fin de son nom.
    pub fn system(&self, name: &str) -> Duration {
        find(&self.systems, |other| other.ends_with(name))
    }
}

fn find(list: &[(String, Duration)], is_it: impl Fn(&str) -> bool) -> Duration {
    let found = list.iter().filter(|(name, _)| is_it(name));
    found.map(|(_, time)| *time).sum()
}

fn empty(
    meters: &Mutex<Option<Meters>>,
    part: impl Fn(&Meter) -> &AtomicU64,
) -> Vec<(String, Duration)> {
    let meters = meters.lock().unwrap_or_else(PoisonError::into_inner);
    let mut list = Vec::new();
    for (name, meter) in meters.iter().flatten() {
        let time = part(meter).load(Relaxed);
        meter.total.store(0, Relaxed);
        meter.own.store(0, Relaxed);
        if time > 0 {
            list.push((name.clone(), Duration::from_nanos(time)));
        }
    }
    list
}

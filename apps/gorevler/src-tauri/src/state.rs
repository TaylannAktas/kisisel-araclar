//! Görev listesinin veri modeli ve tüm durum değişiklikleri.
//!
//! Sayaç "kalan süre" olarak değil zaman damgalarıyla tutulur:
//! `elapsed_ms` daha önce çalışılan süredir, görev çalışıyorsa `started_at`
//! o oturumun başladığı andır. Böylece uygulama kapalıyken ya da ileride
//! başka bir cihazla senkronize edilirken kalan süre her zaman doğru hesaplanır.

use serde::{Deserialize, Serialize};

pub const STATE_VERSION: u32 = 1;
pub const MAX_DURATION_MIN: u32 = 600;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Idle,
    Running,
    Paused,
    Expired,
    Done,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Task {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub desc: String,
    pub duration_min: u32,
    #[serde(default)]
    pub elapsed_ms: i64,
    #[serde(default)]
    pub started_at: Option<i64>,
    pub status: Status,
    #[serde(default)]
    pub carried: bool,
    pub created_at: i64,
    pub updated_at: i64,
}

impl Task {
    pub fn total_ms(&self) -> i64 {
        i64::from(self.duration_min) * 60_000
    }

    /// Şu ana kadar çalışılan toplam süre.
    pub fn worked_ms(&self, now: i64) -> i64 {
        let live = match (self.status, self.started_at) {
            (Status::Running, Some(s)) => (now - s).max(0),
            _ => 0,
        };
        self.elapsed_ms + live
    }

    pub fn remaining_ms(&self, now: i64) -> i64 {
        (self.total_ms() - self.worked_ms(now)).max(0)
    }

    fn pause(&mut self, now: i64) {
        if self.status == Status::Running {
            self.elapsed_ms = self.worked_ms(now).min(self.total_ms());
            self.started_at = None;
            self.status = Status::Paused;
            self.updated_at = now;
        }
    }

    fn start(&mut self, now: i64) {
        self.status = Status::Running;
        self.started_at = Some(now);
        self.updated_at = now;
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct AppState {
    pub version: u32,
    /// Listenin ait olduğu gün, yerel saatle YYYY-AA-GG.
    pub day: String,
    pub tasks: Vec<Task>,
    #[serde(default)]
    pub current_id: Option<String>,
    /// "system", "light" ya da "dark".
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default)]
    pub panel_open: bool,
    /// Kenar kartının yeri; panel de bu kenardan açılır.
    #[serde(default)]
    pub tab: TabPos,
    /// Aktif görev kartı elle taşındıysa kartın ortası (fiziksel piksel,
    /// sanal masaüstü koordinatı). Yoksa kart görev çubuğunda durur.
    #[serde(default)]
    pub pill: Option<PillPos>,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct PillPos {
    pub x: i32,
    pub y: i32,
}

fn default_theme() -> String {
    "system".into()
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum Side {
    Left,
    #[default]
    Right,
}

/// Kenar kartının konumu: hangi kenarda ve kartın ortasının çalışma
/// alanının yüksekliğine oranı (0 = üst, 1 = alt).
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct TabPos {
    pub side: Side,
    pub y: f64,
}

impl Default for TabPos {
    fn default() -> Self {
        Self { side: Side::Right, y: 0.5 }
    }
}

impl AppState {
    pub fn new(day: String) -> Self {
        Self {
            version: STATE_VERSION,
            day,
            tasks: Vec::new(),
            current_id: None,
            theme: default_theme(),
            panel_open: true,
            tab: TabPos::default(),
            pill: None,
        }
    }

    /// Bitmemiş görevler listenin başında, bitenler sonunda durur.
    pub fn active_count(&self) -> usize {
        self.tasks.iter().filter(|t| t.status != Status::Done).count()
    }

    fn index_of(&self, id: &str) -> Option<usize> {
        self.tasks.iter().position(|t| t.id == id)
    }

    fn pause_running_except(&mut self, id: Option<&str>, now: i64) {
        for t in self.tasks.iter_mut() {
            if t.status == Status::Running && Some(t.id.as_str()) != id {
                t.pause(now);
            }
        }
    }

    /// Aktif görev kartında gösterilecek görev: çalışan görev, yoksa en son ele alınan.
    pub fn current(&self) -> Option<&Task> {
        self.tasks
            .iter()
            .find(|t| t.status == Status::Running)
            .or_else(|| {
                let id = self.current_id.as_deref()?;
                self.tasks.iter().find(|t| t.id == id && t.status != Status::Done)
            })
    }

    /// Süresi dolan çalışan görevleri işaretler, dolanları döndürür.
    pub fn tick(&mut self, now: i64) -> Vec<Task> {
        let mut expired = Vec::new();
        for t in self.tasks.iter_mut() {
            if t.status == Status::Running && t.remaining_ms(now) == 0 {
                t.elapsed_ms = t.total_ms();
                t.started_at = None;
                t.status = Status::Expired;
                t.updated_at = now;
                expired.push(t.clone());
            }
        }
        expired
    }

    /// Gün değiştiyse bitmeyen görevleri yeni güne aktarır.
    /// Bitenleri geçmişe yazılmak üzere döndürür.
    pub fn roll_over(&mut self, today: &str, now: i64) -> Option<(String, Vec<Task>)> {
        if self.day == today {
            return None;
        }
        let old_day = std::mem::replace(&mut self.day, today.to_string());
        let (done, mut keep): (Vec<Task>, Vec<Task>) =
            self.tasks.drain(..).partition(|t| t.status == Status::Done);
        for t in keep.iter_mut() {
            t.pause(now);
            t.carried = true;
            t.updated_at = now;
        }
        self.tasks = keep;
        if let Some(id) = self.current_id.clone() {
            if self.index_of(&id).is_none() {
                self.current_id = None;
            }
        }
        Some((old_day, done))
    }

    pub fn apply(&mut self, action: Action, now: i64, new_id: impl FnOnce() -> String) {
        match action {
            Action::Add { title, desc, duration_min } => {
                let title = title.trim().to_string();
                if title.is_empty() {
                    return;
                }
                let at = self.active_count();
                self.tasks.insert(
                    at,
                    Task {
                        id: new_id(),
                        title,
                        desc: desc.trim().to_string(),
                        duration_min: clamp_duration(duration_min),
                        elapsed_ms: 0,
                        started_at: None,
                        status: Status::Idle,
                        carried: false,
                        created_at: now,
                        updated_at: now,
                    },
                );
            }
            Action::Update { id, title, desc, duration_min } => {
                let title = title.trim().to_string();
                let Some(i) = self.index_of(&id) else { return };
                if title.is_empty() {
                    return;
                }
                let t = &mut self.tasks[i];
                t.title = title;
                t.desc = desc.trim().to_string();
                t.duration_min = clamp_duration(duration_min);
                t.updated_at = now;
                if t.status == Status::Done {
                    return;
                }
                let worked = t.worked_ms(now);
                if worked >= t.total_ms() {
                    if t.status != Status::Idle {
                        t.elapsed_ms = t.total_ms();
                        t.started_at = None;
                        t.status = Status::Expired;
                    }
                } else if t.status == Status::Expired {
                    t.elapsed_ms = worked;
                    t.status = Status::Paused;
                }
            }
            Action::Delete { id } => {
                if let Some(i) = self.index_of(&id) {
                    self.tasks.remove(i);
                    if self.current_id.as_deref() == Some(id.as_str()) {
                        self.current_id = None;
                    }
                }
            }
            Action::Restore { mut task, index } => {
                if self.index_of(&task.id).is_some() {
                    return;
                }
                task.pause(now);
                let at = if task.status == Status::Done {
                    self.tasks.len()
                } else {
                    index.min(self.active_count())
                };
                self.tasks.insert(at, task);
            }
            Action::Toggle { id } => {
                let Some(i) = self.index_of(&id) else { return };
                match self.tasks[i].status {
                    Status::Done | Status::Expired => {}
                    Status::Running => {
                        self.tasks[i].pause(now);
                        self.current_id = Some(id);
                    }
                    Status::Idle | Status::Paused => {
                        self.pause_running_except(Some(&id), now);
                        self.tasks[i].start(now);
                        self.current_id = Some(id);
                    }
                }
            }
            Action::Complete { id } => {
                let Some(i) = self.index_of(&id) else { return };
                let mut t = self.tasks.remove(i);
                if t.status == Status::Done {
                    t.status = Status::Idle;
                    t.elapsed_ms = 0;
                    t.started_at = None;
                    t.updated_at = now;
                    let at = self.active_count();
                    self.tasks.insert(at, t);
                } else {
                    t.pause(now);
                    t.status = Status::Done;
                    t.updated_at = now;
                    self.tasks.push(t);
                    if self.current_id.as_deref() == Some(id.as_str()) {
                        self.current_id = None;
                    }
                }
            }
            Action::Extend { id, minutes } => {
                let Some(i) = self.index_of(&id) else { return };
                if self.tasks[i].status == Status::Done {
                    return;
                }
                self.pause_running_except(Some(&id), now);
                let t = &mut self.tasks[i];
                t.pause(now);
                t.elapsed_ms = t.elapsed_ms.min(t.total_ms());
                t.duration_min = clamp_duration(t.duration_min + minutes.max(1));
                t.start(now);
                self.current_id = Some(id);
            }
            Action::Move { from, to } => {
                let n = self.active_count();
                if from >= n || to >= n || from == to {
                    return;
                }
                let t = self.tasks.remove(from);
                self.tasks.insert(to, t);
            }
            Action::SetTheme { theme } => {
                if matches!(theme.as_str(), "system" | "light" | "dark") {
                    self.theme = theme;
                }
            }
            Action::SetPanelOpen { open } => {
                self.panel_open = open;
            }
        }
    }
}

fn clamp_duration(min: u32) -> u32 {
    min.clamp(1, MAX_DURATION_MIN)
}

#[derive(Deserialize, Debug)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Action {
    Add { title: String, desc: String, duration_min: u32 },
    Update { id: String, title: String, desc: String, duration_min: u32 },
    Delete { id: String },
    Restore { task: Task, index: usize },
    Toggle { id: String },
    Complete { id: String },
    Extend { id: String, minutes: u32 },
    Move { from: usize, to: usize },
    SetTheme { theme: String },
    SetPanelOpen { open: bool },
}

#[cfg(test)]
mod tests {
    use super::*;

    fn add(s: &mut AppState, title: &str, min: u32, now: i64) -> String {
        let id = format!("id-{title}");
        let id2 = id.clone();
        s.apply(
            Action::Add { title: title.into(), desc: String::new(), duration_min: min },
            now,
            move || id2,
        );
        id
    }

    fn act(s: &mut AppState, a: Action, now: i64) {
        s.apply(a, now, || unreachable!());
    }

    #[test]
    fn timer_counts_from_timestamps_and_expires() {
        let mut s = AppState::new("2026-11-28".into());
        let a = add(&mut s, "a", 1, 0);
        act(&mut s, Action::Toggle { id: a.clone() }, 0);
        assert_eq!(s.tasks[0].remaining_ms(30_000), 30_000);
        act(&mut s, Action::Toggle { id: a.clone() }, 30_000);
        assert_eq!(s.tasks[0].status, Status::Paused);
        assert_eq!(s.tasks[0].remaining_ms(99_000), 30_000);
        act(&mut s, Action::Toggle { id: a.clone() }, 100_000);
        assert!(s.tick(120_000).is_empty());
        let exp = s.tick(130_000);
        assert_eq!(exp.len(), 1);
        assert_eq!(s.tasks[0].status, Status::Expired);
        act(&mut s, Action::Extend { id: a.clone(), minutes: 5 }, 140_000);
        assert_eq!(s.tasks[0].status, Status::Running);
        assert_eq!(s.tasks[0].remaining_ms(140_000), 5 * 60_000);
    }

    #[test]
    fn only_one_task_runs() {
        let mut s = AppState::new("d".into());
        let a = add(&mut s, "a", 10, 0);
        let b = add(&mut s, "b", 10, 0);
        act(&mut s, Action::Toggle { id: a.clone() }, 0);
        act(&mut s, Action::Toggle { id: b.clone() }, 1_000);
        assert_eq!(s.tasks[0].status, Status::Paused);
        assert_eq!(s.tasks[0].elapsed_ms, 1_000);
        assert_eq!(s.tasks[1].status, Status::Running);
        assert_eq!(s.current().unwrap().id, b);
    }

    #[test]
    fn done_tasks_go_last_and_come_back() {
        let mut s = AppState::new("d".into());
        let a = add(&mut s, "a", 10, 0);
        add(&mut s, "b", 10, 0);
        add(&mut s, "c", 10, 0);
        act(&mut s, Action::Complete { id: a.clone() }, 0);
        let order: Vec<_> = s.tasks.iter().map(|t| t.title.as_str()).collect();
        assert_eq!(order, ["b", "c", "a"]);
        let d = add(&mut s, "d", 10, 0);
        assert_eq!(s.tasks[2].id, d);
        act(&mut s, Action::Complete { id: a.clone() }, 0);
        assert_eq!(s.tasks[3].id, a);
        assert_eq!(s.tasks[3].status, Status::Idle);
        act(&mut s, Action::Move { from: 3, to: 0 }, 0);
        assert_eq!(s.tasks[0].id, a);
    }

    #[test]
    fn rollover_carries_unfinished_and_archives_done() {
        let mut s = AppState::new("2026-11-28".into());
        let a = add(&mut s, "a", 10, 0);
        let b = add(&mut s, "b", 10, 0);
        act(&mut s, Action::Toggle { id: a.clone() }, 0);
        act(&mut s, Action::Complete { id: b.clone() }, 0);
        assert!(s.roll_over("2026-11-28", 1).is_none());
        let (old, done) = s.roll_over("2026-11-29", 60_000).unwrap();
        assert_eq!(old, "2026-11-28");
        assert_eq!(done.len(), 1);
        assert_eq!(s.tasks.len(), 1);
        assert!(s.tasks[0].carried);
        assert_eq!(s.tasks[0].status, Status::Paused);
        assert_eq!(s.tasks[0].elapsed_ms, 60_000);
    }

    #[test]
    fn shortening_duration_below_worked_time_expires() {
        let mut s = AppState::new("d".into());
        let a = add(&mut s, "a", 30, 0);
        act(&mut s, Action::Toggle { id: a.clone() }, 0);
        act(
            &mut s,
            Action::Update { id: a.clone(), title: "a".into(), desc: String::new(), duration_min: 5 },
            10 * 60_000,
        );
        assert_eq!(s.tasks[0].status, Status::Expired);
        act(
            &mut s,
            Action::Update { id: a.clone(), title: "a".into(), desc: String::new(), duration_min: 15 },
            11 * 60_000,
        );
        assert_eq!(s.tasks[0].status, Status::Paused);
        assert_eq!(s.tasks[0].remaining_ms(0), 10 * 60_000);
    }

    #[test]
    fn delete_and_restore_keep_position() {
        let mut s = AppState::new("d".into());
        add(&mut s, "a", 10, 0);
        let b = add(&mut s, "b", 10, 0);
        add(&mut s, "c", 10, 0);
        let task = s.tasks[1].clone();
        act(&mut s, Action::Delete { id: b.clone() }, 0);
        assert_eq!(s.tasks.len(), 2);
        act(&mut s, Action::Restore { task, index: 1 }, 0);
        assert_eq!(s.tasks[1].id, b);
    }

    #[test]
    fn action_json_shape() {
        let a: Action = serde_json::from_str(
            r#"{"type":"add","title":"Rapor","desc":"","durationMin":60}"#,
        )
        .unwrap();
        assert!(matches!(a, Action::Add { duration_min: 60, .. }));
        let a: Action =
            serde_json::from_str(r#"{"type":"setPanelOpen","open":false}"#).unwrap();
        assert!(matches!(a, Action::SetPanelOpen { open: false }));
    }

    #[test]
    fn old_state_without_tab_gets_default_and_new_one_round_trips() {
        // 0.2.0 ve öncesinin state.json'unda "tab" alanı yok.
        let old = r#"{"version":1,"day":"2026-11-29","tasks":[],"panelOpen":false}"#;
        let s: AppState = serde_json::from_str(old).unwrap();
        assert_eq!(s.tab, TabPos { side: Side::Right, y: 0.5 });

        let mut s = s;
        s.tab = TabPos { side: Side::Left, y: 0.2 };
        let json = serde_json::to_string(&s).unwrap();
        assert!(json.contains(r#""tab":{"side":"left","y":0.2}"#));
        let back: AppState = serde_json::from_str(&json).unwrap();
        assert_eq!(back.tab, s.tab);
    }

    #[test]
    fn old_state_without_pill_keeps_it_on_taskbar_and_new_one_round_trips() {
        // 0.3.0 ve öncesinin state.json'unda "pill" alanı yok.
        let old = r#"{"version":1,"day":"2026-12-11","tasks":[],"panelOpen":false}"#;
        let mut s: AppState = serde_json::from_str(old).unwrap();
        assert_eq!(s.pill, None);

        s.pill = Some(PillPos { x: -800, y: 300 });
        let json = serde_json::to_string(&s).unwrap();
        assert!(json.contains(r#""pill":{"x":-800,"y":300}"#));
        let back: AppState = serde_json::from_str(&json).unwrap();
        assert_eq!(back.pill, s.pill);
    }
}

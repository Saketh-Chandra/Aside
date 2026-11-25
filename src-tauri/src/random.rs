use chrono::{DateTime, Duration, FixedOffset, Local, NaiveDate, Timelike, Utc};
use rand::Rng;
use serde::{Deserialize, Serialize};

use crate::settings::Settings;

pub const RANDOM_STATE_SCHEMA_VERSION: u32 = 1;
pub const TRIGGER_RANDOM: &str = "random.appearance";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RandomState {
    pub schema_version: u32,
    pub next_deadline_utc_ms: Option<i64>,
    pub presented_count: u32,
    pub count_day: String,
    pub cooldown_until_utc_ms: Option<i64>,
}

impl Default for RandomState {
    fn default() -> Self {
        Self {
            schema_version: RANDOM_STATE_SCHEMA_VERSION,
            next_deadline_utc_ms: None,
            presented_count: 0,
            count_day: String::new(),
            cooldown_until_utc_ms: None,
        }
    }
}

impl RandomState {
    pub fn validated_or_default(self) -> Self {
        if self.schema_version != RANDOM_STATE_SCHEMA_VERSION {
            return Self::default();
        }
        self
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Constraints {
    pub appearance_busy: bool,
    pub work_running: bool,
    pub snoozed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RandomTick {
    None,
    Present,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RandomSnapshot {
    pub enabled: bool,
    pub presented_today: u32,
    pub daily_cap: u32,
    pub next_deadline_utc_ms: Option<i64>,
}

#[derive(Debug, Clone, Copy)]
enum Roller {
    Thread,
    #[cfg(test)]
    Fixed(u32),
}

impl Roller {
    fn roll(self, min: u32, max: u32) -> u32 {
        let (low, high) = if min <= max { (min, max) } else { (max, min) };
        match self {
            Self::Thread => rand::thread_rng().gen_range(low..=high),
            #[cfg(test)]
            Self::Fixed(value) => value.clamp(low, high),
        }
    }
}

#[derive(Debug)]
pub struct RandomSchedule {
    state: RandomState,
    roller: Roller,
}

impl Default for RandomSchedule {
    fn default() -> Self {
        Self::new()
    }
}

impl RandomSchedule {
    pub fn new() -> Self {
        Self::from_saved(RandomState::default())
    }

    pub fn from_saved(state: RandomState) -> Self {
        Self {
            state: state.validated_or_default(),
            roller: Roller::Thread,
        }
    }

    #[cfg(test)]
    pub fn with_fixed_roll(state: RandomState, minutes: u32) -> Self {
        Self {
            state: state.validated_or_default(),
            roller: Roller::Fixed(minutes),
        }
    }

    pub fn state(&self) -> &RandomState {
        &self.state
    }

    pub fn snapshot(&self, settings: &Settings) -> RandomSnapshot {
        RandomSnapshot {
            enabled: settings.random_enabled,
            presented_today: self.state.presented_count,
            daily_cap: settings.random_daily_cap,
            next_deadline_utc_ms: self.state.next_deadline_utc_ms,
        }
    }

    pub fn tick(
        &mut self,
        settings: &Settings,
        now: DateTime<Utc>,
        offset: FixedOffset,
        constraints: Constraints,
    ) -> RandomTick {
        if !settings.random_enabled {
            return RandomTick::None;
        }

        self.sync_day(now, offset);
        self.expire_cooldown(now);

        if self.state.next_deadline_utc_ms.is_none() {
            self.schedule_next(settings, now, offset, None);
            return RandomTick::None;
        }

        self.ensure_deadline_in_window(settings, now, offset);

        let Some(deadline_ms) = self.state.next_deadline_utc_ms else {
            return RandomTick::None;
        };
        if now.timestamp_millis() < deadline_ms {
            return RandomTick::None;
        }
        if constraints.snoozed || constraints.work_running || constraints.appearance_busy {
            self.schedule_next(settings, now, offset, None);
            return RandomTick::None;
        }
        if self.state.presented_count >= settings.random_daily_cap {
            self.schedule_after_cap(settings, now, offset);
            return RandomTick::None;
        }
        if !in_active_hours(now.with_timezone(&offset), settings) {
            self.schedule_next(settings, now, offset, None);
            return RandomTick::None;
        }

        RandomTick::Present
    }

    /// The due visit is accepted. The daily cap waits for a presented frame.
    pub fn accept_due(&mut self, settings: &Settings, now: DateTime<Utc>, offset: FixedOffset) {
        self.sync_day(now, offset);
        self.expire_cooldown(now);
        self.schedule_next(settings, now, offset, None);
    }

    pub fn record_presentation(&mut self, count: bool, now: DateTime<Utc>, offset: FixedOffset) {
        if !count {
            return;
        }
        self.sync_day(now, offset);
        self.state.presented_count = self.state.presented_count.saturating_add(1);
    }

    #[cfg(test)]
    pub fn commit_presented(
        &mut self,
        settings: &Settings,
        now: DateTime<Utc>,
        offset: FixedOffset,
    ) {
        self.sync_day(now, offset);
        self.state.presented_count = self.state.presented_count.saturating_add(1);
        self.schedule_next(settings, now, offset, None);
    }

    pub fn on_random_dismissed(
        &mut self,
        settings: &Settings,
        now: DateTime<Utc>,
        offset: FixedOffset,
    ) {
        let cooldown = now + Duration::minutes(i64::from(settings.random_cooldown_minutes));
        self.state.cooldown_until_utc_ms = Some(cooldown.timestamp_millis());
        self.schedule_next(settings, now, offset, Some(cooldown));
    }

    /// The surface lead for a random deadline that is still ahead and would be allowed.
    pub fn wants_surface_lead(
        &self,
        settings: &Settings,
        now: DateTime<Utc>,
        offset: FixedOffset,
        lead: Duration,
        work_running: bool,
        snoozed: bool,
    ) -> bool {
        if !settings.random_enabled || work_running || snoozed {
            return false;
        }
        if self.state.presented_count >= settings.random_daily_cap {
            return false;
        }
        if self
            .state
            .cooldown_until_utc_ms
            .is_some_and(|until| now.timestamp_millis() < until)
        {
            return false;
        }
        let Some(deadline_ms) = self.state.next_deadline_utc_ms else {
            return false;
        };
        let Some(deadline) = utc_from_millis(deadline_ms) else {
            return false;
        };
        let remaining_ms = deadline.timestamp_millis() - now.timestamp_millis();
        if remaining_ms <= 0 || remaining_ms > lead.num_milliseconds() {
            return false;
        }
        in_active_hours(deadline.with_timezone(&offset), settings)
    }

    pub fn ensure_scheduled(
        &mut self,
        settings: &Settings,
        now: DateTime<Utc>,
        offset: FixedOffset,
    ) {
        if !settings.random_enabled {
            return;
        }
        self.sync_day(now, offset);
        if self.state.next_deadline_utc_ms.is_none() {
            self.schedule_next(settings, now, offset, None);
        } else {
            self.ensure_deadline_in_window(settings, now, offset);
        }
    }

    fn schedule_next(
        &mut self,
        settings: &Settings,
        now: DateTime<Utc>,
        offset: FixedOffset,
        cooldown: Option<DateTime<Utc>>,
    ) {
        let rolled = self.roller.roll(
            settings.random_interval_min_minutes,
            settings.random_interval_max_minutes,
        );
        let mut when = now + Duration::minutes(i64::from(rolled));
        if let Some(floor) =
            cooldown.or_else(|| self.state.cooldown_until_utc_ms.and_then(utc_from_millis))
        {
            if when < floor {
                when = floor;
            }
        }
        when = place_in_window(when, offset, settings, self.roller);
        self.state.next_deadline_utc_ms = Some(when.timestamp_millis());
    }

    fn schedule_after_cap(&mut self, settings: &Settings, now: DateTime<Utc>, offset: FixedOffset) {
        let local = now.with_timezone(&offset);
        let tomorrow = local.date_naive() + Duration::days(1);
        let open = at_minutes(tomorrow, settings.random_active_start_minutes, offset);
        let rolled = self.roller.roll(
            settings.random_interval_min_minutes,
            settings.random_interval_max_minutes,
        );
        let when = clamp_offset_into_window(open, rolled, settings, offset);
        self.state.next_deadline_utc_ms = Some(when.timestamp_millis());
    }

    fn ensure_deadline_in_window(
        &mut self,
        settings: &Settings,
        now: DateTime<Utc>,
        offset: FixedOffset,
    ) {
        let Some(deadline_ms) = self.state.next_deadline_utc_ms else {
            return;
        };
        let Some(deadline) = utc_from_millis(deadline_ms) else {
            self.schedule_next(settings, now, offset, None);
            return;
        };
        if in_active_hours(deadline.with_timezone(&offset), settings) {
            return;
        }
        let lifted = place_in_window(deadline.max(now), offset, settings, self.roller);
        self.state.next_deadline_utc_ms = Some(lifted.timestamp_millis());
    }

    fn sync_day(&mut self, now: DateTime<Utc>, offset: FixedOffset) {
        let today = now.with_timezone(&offset).date_naive().to_string();
        if self.state.count_day != today {
            self.state.count_day = today;
            self.state.presented_count = 0;
        }
    }

    fn expire_cooldown(&mut self, now: DateTime<Utc>) {
        if let Some(until) = self.state.cooldown_until_utc_ms {
            if now.timestamp_millis() >= until {
                self.state.cooldown_until_utc_ms = None;
            }
        }
    }
}

pub fn local_offset() -> FixedOffset {
    *Local::now().offset()
}

fn utc_from_millis(ms: i64) -> Option<DateTime<Utc>> {
    DateTime::from_timestamp_millis(ms)
}

fn in_active_hours(local: DateTime<FixedOffset>, settings: &Settings) -> bool {
    let minutes = local.hour() * 60 + local.minute();
    minutes >= settings.random_active_start_minutes && minutes < settings.random_active_end_minutes
}

fn at_minutes(date: NaiveDate, minutes: u32, offset: FixedOffset) -> DateTime<Utc> {
    let hour = minutes / 60;
    let minute = minutes % 60;
    date.and_hms_opt(hour, minute, 0)
        .expect("valid local time")
        .and_local_timezone(offset)
        .unwrap()
        .with_timezone(&Utc)
}

fn place_in_window(
    when: DateTime<Utc>,
    offset: FixedOffset,
    settings: &Settings,
    roller: Roller,
) -> DateTime<Utc> {
    let local = when.with_timezone(&offset);
    if in_active_hours(local, settings) {
        return when;
    }

    let today_open = at_minutes(
        local.date_naive(),
        settings.random_active_start_minutes,
        offset,
    );
    let open = if when < today_open {
        today_open
    } else {
        at_minutes(
            local.date_naive() + Duration::days(1),
            settings.random_active_start_minutes,
            offset,
        )
    };
    let rolled = roller.roll(
        settings.random_interval_min_minutes,
        settings.random_interval_max_minutes,
    );
    clamp_offset_into_window(open, rolled, settings, offset)
}

fn clamp_offset_into_window(
    open: DateTime<Utc>,
    offset_minutes: u32,
    settings: &Settings,
    tz: FixedOffset,
) -> DateTime<Utc> {
    let end = at_minutes(
        open.with_timezone(&tz).date_naive(),
        settings.random_active_end_minutes,
        tz,
    );
    let candidate = open + Duration::minutes(i64::from(offset_minutes));
    if candidate < end {
        candidate
    } else {
        end - Duration::minutes(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Settings;

    fn utc(year: i32, month: u32, day: u32, hour: u32, minute: u32) -> DateTime<Utc> {
        DateTime::from_naive_utc_and_offset(
            NaiveDate::from_ymd_opt(year, month, day)
                .unwrap()
                .and_hms_opt(hour, minute, 0)
                .unwrap(),
            Utc,
        )
    }

    fn offset() -> FixedOffset {
        FixedOffset::east_opt(0).unwrap()
    }

    fn idle() -> Constraints {
        Constraints {
            appearance_busy: false,
            work_running: false,
            snoozed: false,
        }
    }

    fn settings() -> Settings {
        Settings::default()
    }

    #[test]
    fn first_tick_schedules_without_presenting() {
        let mut schedule = RandomSchedule::with_fixed_roll(RandomState::default(), 40);
        let now = utc(2026, 9, 6, 10, 0);
        assert_eq!(
            schedule.tick(&settings(), now, offset(), idle()),
            RandomTick::None
        );
        assert!(schedule.state().next_deadline_utc_ms.is_some());
        assert_eq!(
            schedule.tick(&settings(), now, offset(), idle()),
            RandomTick::None
        );
    }

    #[test]
    fn due_visit_presents_and_commit_increments_cap() {
        let mut schedule = RandomSchedule::with_fixed_roll(RandomState::default(), 40);
        let now = utc(2026, 9, 6, 10, 0);
        schedule.tick(&settings(), now, offset(), idle());
        let due = now + Duration::minutes(40);
        assert_eq!(
            schedule.tick(&settings(), due, offset(), idle()),
            RandomTick::Present
        );
        schedule.commit_presented(&settings(), due, offset());
        assert_eq!(schedule.state().presented_count, 1);
        assert!(schedule.state().next_deadline_utc_ms.unwrap() > due.timestamp_millis());
    }

    #[test]
    fn skip_during_running_work_does_not_count() {
        let mut schedule = RandomSchedule::with_fixed_roll(RandomState::default(), 40);
        let now = utc(2026, 9, 6, 10, 0);
        schedule.tick(&settings(), now, offset(), idle());
        let due = now + Duration::minutes(40);
        let mut busy = idle();
        busy.work_running = true;
        assert_eq!(
            schedule.tick(&settings(), due, offset(), busy),
            RandomTick::None
        );
        assert_eq!(schedule.state().presented_count, 0);
        assert!(schedule.state().next_deadline_utc_ms.unwrap() > due.timestamp_millis());
    }

    #[test]
    fn skip_while_appearance_busy() {
        let mut schedule = RandomSchedule::with_fixed_roll(RandomState::default(), 40);
        let now = utc(2026, 9, 6, 10, 0);
        schedule.tick(&settings(), now, offset(), idle());
        let due = now + Duration::minutes(40);
        let mut busy = idle();
        busy.appearance_busy = true;
        assert_eq!(
            schedule.tick(&settings(), due, offset(), busy),
            RandomTick::None
        );
        assert_eq!(schedule.state().presented_count, 0);
    }

    #[test]
    fn skip_while_snoozed() {
        let mut schedule = RandomSchedule::with_fixed_roll(RandomState::default(), 40);
        let now = utc(2026, 9, 6, 10, 0);
        schedule.tick(&settings(), now, offset(), idle());
        let due = now + Duration::minutes(40);
        let mut snoozed = idle();
        snoozed.snoozed = true;
        assert_eq!(
            schedule.tick(&settings(), due, offset(), snoozed),
            RandomTick::None
        );
    }

    #[test]
    fn presents_during_paused_or_break_because_work_is_not_running() {
        let mut schedule = RandomSchedule::with_fixed_roll(RandomState::default(), 40);
        let now = utc(2026, 9, 6, 10, 0);
        schedule.tick(&settings(), now, offset(), idle());
        let due = now + Duration::minutes(40);
        assert_eq!(
            schedule.tick(&settings(), due, offset(), idle()),
            RandomTick::Present
        );
    }

    #[test]
    fn daily_cap_counts_only_presented_visits() {
        let mut schedule = RandomSchedule::with_fixed_roll(RandomState::default(), 40);
        let settings = settings();
        let mut now = utc(2026, 9, 6, 10, 0);
        for _ in 0..6 {
            schedule.tick(&settings, now, offset(), idle());
            now += Duration::minutes(40);
            assert_eq!(
                schedule.tick(&settings, now, offset(), idle()),
                RandomTick::Present
            );
            schedule.commit_presented(&settings, now, offset());
        }
        schedule.tick(&settings, now, offset(), idle());
        now += Duration::minutes(40);
        assert_eq!(
            schedule.tick(&settings, now, offset(), idle()),
            RandomTick::None
        );
        assert_eq!(schedule.state().presented_count, 6);
    }

    #[test]
    fn cap_resets_on_local_date_change() {
        let mut state = RandomState::default();
        state.presented_count = 6;
        state.count_day = "2026-09-06".into();
        let mut schedule = RandomSchedule::with_fixed_roll(state, 40);
        let next_day = utc(2026, 9, 7, 10, 0);
        schedule.tick(&settings(), next_day, offset(), idle());
        assert_eq!(schedule.state().presented_count, 0);
    }

    #[test]
    fn deadline_outside_hours_lifts_to_next_window_plus_offset() {
        let mut schedule = RandomSchedule::with_fixed_roll(RandomState::default(), 40);
        let evening = utc(2026, 9, 6, 19, 0);
        schedule.tick(&settings(), evening, offset(), idle());
        let deadline = utc_from_millis(schedule.state().next_deadline_utc_ms.unwrap()).unwrap();
        let local = deadline.with_timezone(&offset());
        assert_eq!(
            local.date_naive(),
            NaiveDate::from_ymd_opt(2026, 9, 7).unwrap()
        );
        assert_eq!(local.hour() * 60 + local.minute(), 9 * 60 + 40);
    }

    #[test]
    fn dismiss_applies_cooldown_floor() {
        let mut schedule = RandomSchedule::with_fixed_roll(RandomState::default(), 10);
        let mut custom = settings();
        custom.random_interval_min_minutes = 10;
        custom.random_interval_max_minutes = 10;
        custom.random_cooldown_minutes = 20;
        let now = utc(2026, 9, 6, 10, 0);
        schedule.on_random_dismissed(&custom, now, offset());
        let deadline = utc_from_millis(schedule.state().next_deadline_utc_ms.unwrap()).unwrap();
        assert!(deadline >= now + Duration::minutes(20));
    }

    #[test]
    fn a_due_visit_presents_before_it_is_counted() {
        let mut schedule = RandomSchedule::with_fixed_roll(RandomState::default(), 40);
        let now = utc(2026, 9, 6, 10, 0);
        schedule.tick(&settings(), now, offset(), idle());
        let due = now + Duration::minutes(40);
        assert_eq!(
            schedule.tick(&settings(), due, offset(), idle()),
            RandomTick::Present
        );
        assert_eq!(schedule.state().presented_count, 0);
        schedule.accept_due(&settings(), due, offset());
        assert_eq!(schedule.state().presented_count, 0);
        assert!(schedule.state().next_deadline_utc_ms.unwrap() > due.timestamp_millis());
        schedule.record_presentation(false, due, offset());
        assert_eq!(schedule.state().presented_count, 0);
    }

    #[test]
    fn a_random_deadline_at_least_two_seconds_old_is_rescheduled_and_not_presented() {
        let mut schedule = RandomSchedule::with_fixed_roll(RandomState::default(), 40);
        let settings = settings();
        let now = utc(2026, 9, 6, 10, 0);
        schedule.tick(&settings, now, offset(), idle());
        let due_at = now + Duration::minutes(40);
        assert_eq!(
            schedule.tick(&settings, due_at, offset(), idle()),
            RandomTick::Present
        );
        let saved = schedule.state().next_deadline_utc_ms;
        let noticed = std::time::Instant::now();
        let due = noticed
            .checked_sub(crate::appearance::FIRST_FRAME_BUDGET)
            .unwrap();
        let present = crate::due_if_frame_budget_remains(
            &mut schedule,
            &settings,
            due_at,
            offset(),
            due,
            noticed,
        );
        assert!(present.is_none());
        assert_eq!(schedule.state().presented_count, 0);
        assert_ne!(schedule.state().next_deadline_utc_ms, saved);
        assert!(schedule.state().next_deadline_utc_ms.unwrap() > due_at.timestamp_millis());
    }

    #[test]
    fn a_random_deadline_inside_the_frame_budget_keeps_its_due() {
        let mut schedule = RandomSchedule::with_fixed_roll(RandomState::default(), 40);
        let settings = settings();
        let now = utc(2026, 9, 6, 10, 0);
        schedule.tick(&settings, now, offset(), idle());
        let due_at = now + Duration::minutes(40);
        assert_eq!(
            schedule.tick(&settings, due_at, offset(), idle()),
            RandomTick::Present
        );
        let saved = schedule.state().next_deadline_utc_ms;
        let noticed = std::time::Instant::now();
        let due = noticed
            .checked_sub(
                crate::appearance::FIRST_FRAME_BUDGET - std::time::Duration::from_millis(1),
            )
            .unwrap();
        let present = crate::due_if_frame_budget_remains(
            &mut schedule,
            &settings,
            due_at,
            offset(),
            due,
            noticed,
        );
        assert_eq!(present, Some(due));
        assert_ne!(present, Some(noticed));
        assert_eq!(schedule.state().presented_count, 0);
        assert_eq!(schedule.state().next_deadline_utc_ms, saved);
    }

    fn schedule_due_in(now: DateTime<Utc>, ms: i64) -> RandomSchedule {
        let mut state = RandomState::default();
        state.count_day = now.date_naive().to_string();
        state.next_deadline_utc_ms = Some((now + Duration::milliseconds(ms)).timestamp_millis());
        RandomSchedule::from_saved(state)
    }

    #[test]
    fn a_random_deadline_inside_two_seconds_wants_the_surface() {
        let now = utc(2026, 9, 6, 10, 0);
        let lead = Duration::seconds(2);
        let settings = settings();
        assert!(schedule_due_in(now, 1_500).wants_surface_lead(
            &settings,
            now,
            offset(),
            lead,
            false,
            false
        ));
        assert!(schedule_due_in(now, 2_000).wants_surface_lead(
            &settings,
            now,
            offset(),
            lead,
            false,
            false
        ));
        assert!(!schedule_due_in(now, 2_001).wants_surface_lead(
            &settings,
            now,
            offset(),
            lead,
            false,
            false
        ));
        assert!(!schedule_due_in(now, 0).wants_surface_lead(
            &settings,
            now,
            offset(),
            lead,
            false,
            false
        ));
    }

    #[test]
    fn a_random_lead_waits_when_the_visit_would_not_be_allowed() {
        let now = utc(2026, 9, 6, 10, 0);
        let lead = Duration::seconds(2);
        let settings = settings();
        let schedule = schedule_due_in(now, 1_500);
        assert!(!schedule.wants_surface_lead(&settings, now, offset(), lead, true, false));
        assert!(!schedule.wants_surface_lead(&settings, now, offset(), lead, false, true));

        let mut disabled = settings.clone();
        disabled.random_enabled = false;
        assert!(!schedule.wants_surface_lead(&disabled, now, offset(), lead, false, false));

        let mut capped = schedule_due_in(now, 1_500);
        capped.state.presented_count = settings.random_daily_cap;
        assert!(!capped.wants_surface_lead(&settings, now, offset(), lead, false, false));

        let mut cooling = schedule_due_in(now, 1_500);
        cooling.state.cooldown_until_utc_ms =
            Some((now + Duration::minutes(1)).timestamp_millis());
        assert!(!cooling.wants_surface_lead(&settings, now, offset(), lead, false, false));

        let early = utc(2026, 9, 6, 8, 0);
        assert!(!schedule_due_in(early, 1_500).wants_surface_lead(
            &settings,
            early,
            offset(),
            lead,
            false,
            false
        ));
    }
}

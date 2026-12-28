use crate::UtcInstant;
use updraft_geo::LatLon;
use updraft_units::{Length, Speed};

/// A step faster than this can be a position jump.
const MAX_SPEED: Speed = Speed::from_meters_per_second(150.);

/// A step shorter than this is never a position jump.
const MIN_DISTANCE: Length = Length::from_kilometers(2.);

/// The check ignores a longer fix-UTC step, because the recording rules
/// handle it.
const MAX_INTERVAL_MILLISECONDS: i64 = 3 * 60 * 60 * 1000;

/// The plausible fixes after a candidate that confirm it.
const CONFIRMATIONS: u8 = 3;

#[derive(Clone, Copy, Debug)]
struct TimedPosition {
    utc: UtcInstant,
    position: LatLon,
}

#[derive(Clone, Copy, Debug)]
struct Candidate {
    last: TimedPosition,
    confirmations: u8,
}

/// What [`PositionJumpCheck`] knows about a fix.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PositionCheck {
    /// The fix has the same UTC as the fix before it. The check ignores it.
    Ignored,
    /// The glider can reach this position from the last accepted fix, or the
    /// check does not apply. It does not apply to the first fix, to a fix with
    /// an earlier UTC, and to a fix more than 3 h later. An open candidate was
    /// wrong.
    Accepted,
    /// No glider can reach this position from the fixes before it. The fix
    /// starts a new candidate. An open candidate was wrong.
    Candidate,
    /// The fix follows from the candidate, but does not confirm it yet.
    FollowsCandidate,
    /// The fix confirms a jump. The value is the distance from the last
    /// accepted fix.
    Jump(Length),
}

/// Checks the fixes of the selected GPS for a position jump.
///
/// A candidate is a fix that no glider can reach from the last accepted
/// fix. The next fixes confirm the candidate when each one follows
/// plausibly from the one before. Otherwise, a fix that follows plausibly
/// from the last accepted fix cancels the candidate.
#[derive(Clone, Copy, Debug, Default)]
pub struct PositionJumpCheck {
    accepted: Option<TimedPosition>,
    candidate: Option<Candidate>,
}

impl PositionJumpCheck {
    /// Checks the next fix and returns what it means for the position.
    pub fn observe(&mut self, utc: UtcInstant, position: LatLon) -> PositionCheck {
        let fix = TimedPosition { utc, position };
        let Some(accepted) = self.accepted else {
            return self.accept(fix);
        };
        let last = self.candidate.map_or(accepted, |candidate| candidate.last);
        if utc == last.utc {
            return PositionCheck::Ignored;
        }
        let confirmations = match (self.candidate, Step::between(last, fix)) {
            (_, Step::Unchecked) | (None, Step::Plausible) => return self.accept(fix),
            (Some(candidate), Step::Plausible) => candidate.confirmations + 1,
            (Some(_), Step::Implausible) if Step::between(accepted, fix) == Step::Plausible => {
                return self.accept(fix);
            }
            (_, Step::Implausible) => 0,
        };
        if confirmations == CONFIRMATIONS {
            self.accept(fix);
            return PositionCheck::Jump(accepted.position.distance(position));
        }
        self.candidate = Some(Candidate {
            last: fix,
            confirmations,
        });
        match confirmations {
            0 => PositionCheck::Candidate,
            _ => PositionCheck::FollowsCandidate,
        }
    }

    fn accept(&mut self, fix: TimedPosition) -> PositionCheck {
        self.accepted = Some(fix);
        self.candidate = None;
        PositionCheck::Accepted
    }
}

/// Holds back each fix that can be a wrong position until [`PositionJumpCheck`]
/// accepts or drops it.
///
/// `T` has the values of a fix that the user of this type needs.
#[derive(Debug)]
pub struct HeldBackFixes<T> {
    check: PositionJumpCheck,
    /// The fixes of the open candidate.
    candidate: Vec<T>,
}

impl<T> Default for HeldBackFixes<T> {
    fn default() -> Self {
        Self {
            check: PositionJumpCheck::default(),
            candidate: Vec::new(),
        }
    }
}

/// A fix with an accepted position, from [`HeldBackFixes::observe()`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AcceptedFix<T> {
    pub fix: T,
    /// Whether this is the first fix after a confirmed position jump.
    pub follows_jump: bool,
}

impl<T> HeldBackFixes<T> {
    /// Checks the next fix and returns the fixes that are accepted now, in time order.
    ///
    /// The list is empty while the fix is held back, and for a fix with the same UTC as the fix
    /// before it. A fix that cancels a candidate drops the fixes of the candidate. A fix that
    /// confirms a position jump accepts them.
    pub fn observe(&mut self, utc: UtcInstant, position: LatLon, fix: T) -> Vec<AcceptedFix<T>> {
        let is_jump = match self.check.observe(utc, position) {
            PositionCheck::Ignored => return Vec::new(),
            PositionCheck::Candidate => {
                self.candidate = vec![fix];
                return Vec::new();
            }
            PositionCheck::FollowsCandidate => {
                self.candidate.push(fix);
                return Vec::new();
            }
            PositionCheck::Accepted => {
                self.candidate.clear();
                false
            }
            PositionCheck::Jump(_) => true,
        };
        self.candidate.push(fix);
        let fixes = std::mem::take(&mut self.candidate).into_iter().enumerate();
        let fixes = fixes.map(|(index, fix)| AcceptedFix {
            fix,
            follows_jump: is_jump && index == 0,
        });
        fixes.collect()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    /// The fix UTC does not advance, or advances by more than 3 h.
    Unchecked,
    Plausible,
    Implausible,
}

impl Step {
    fn between(from: TimedPosition, to: TimedPosition) -> Self {
        let interval = to.utc.unix_milliseconds() - from.utc.unix_milliseconds();
        if !(1..=MAX_INTERVAL_MILLISECONDS).contains(&interval) {
            return Self::Unchecked;
        }
        let distance = from.position.distance(to.position);
        let speed = Speed::from_meters_per_second(distance.as_meters() * 1_000. / interval as f64);
        match distance > MIN_DISTANCE && speed > MAX_SPEED {
            true => Self::Implausible,
            false => Self::Plausible,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 2026-01-01T12:00:00Z
    const UTC: i64 = 1_767_268_800_000;
    const HOURS: i64 = 60 * 60 * 1000;

    fn observe(check: &mut PositionJumpCheck, utc: i64, latitude_degrees: f64) -> bool {
        let utc = UtcInstant::from_unix_milliseconds(UTC + utc);
        let check = check.observe(utc, LatLon::from_degrees(latitude_degrees, 6.0));
        matches!(check, PositionCheck::Jump(_))
    }

    /// Observes one fix per second and returns the fixes that confirm a
    /// jump.
    fn jumps(latitudes: &[f64]) -> Vec<usize> {
        jumps_with_interval(1_000, latitudes)
    }

    fn jumps_with_interval(milliseconds: i64, latitudes: &[f64]) -> Vec<usize> {
        let mut check = PositionJumpCheck::default();
        (0..latitudes.len())
            .filter(|&index| observe(&mut check, index as i64 * milliseconds, latitudes[index]))
            .collect()
    }

    #[test]
    fn each_fix_has_an_outcome() {
        let mut check = PositionJumpCheck::default();
        let track = [50., 50., 51., 51., 50., 51., 52., 52., 52., 52., 52.];
        let outcomes = track.into_iter().zip(0..).map(|(latitude, second)| {
            let utc = UtcInstant::from_unix_milliseconds(UTC + second * 1_000);
            check.observe(utc, LatLon::from_degrees(latitude, 6.0))
        });
        let distance = LatLon::from_degrees(50., 6.).distance(LatLon::from_degrees(52., 6.));
        assert_eq!(
            outcomes.collect::<Vec<_>>(),
            [
                PositionCheck::Accepted,
                PositionCheck::Accepted,
                PositionCheck::Candidate,
                PositionCheck::FollowsCandidate,
                PositionCheck::Accepted,
                PositionCheck::Candidate,
                PositionCheck::Candidate,
                PositionCheck::FollowsCandidate,
                PositionCheck::FollowsCandidate,
                PositionCheck::Jump(distance),
                PositionCheck::Accepted,
            ]
        );
    }

    #[test]
    fn held_back_fixes_are_dropped_or_accepted_together() {
        let mut held_back = HeldBackFixes::default();
        let track = [50., 51., 51., 50., 52., 53., 53., 53., 53., 53.];
        let accepted = track.into_iter().zip(0..).map(|(latitude, second)| {
            let utc = UtcInstant::from_unix_milliseconds(UTC + second * 1_000);
            let fixes = held_back.observe(utc, LatLon::from_degrees(latitude, 6.0), second);
            let fixes = fixes.into_iter().map(|it| (it.fix, it.follows_jump));
            fixes.collect::<Vec<_>>()
        });
        let jump = vec![(5, true), (6, false), (7, false), (8, false)];
        let expected = [
            vec![(0, false)],
            vec![],
            vec![],
            vec![(3, false)],
            vec![],
            vec![],
            vec![],
            vec![],
            jump,
            vec![(9, false)],
        ];
        assert_eq!(accepted.collect::<Vec<_>>(), expected);
    }

    #[test]
    fn third_plausible_fix_after_the_jump_confirms_it() {
        assert_eq!(jumps(&[50.0, 50.0, 51.0, 51.0, 51.0, 51.0, 51.0]), [5]);
    }

    #[test]
    fn one_bad_fix_is_not_a_jump() {
        assert_eq!(
            jumps(&[50.0, 50.0, 51.0, 50.0, 50.0, 50.0, 50.0]),
            Vec::<usize>::new()
        );
    }

    #[test]
    fn return_to_the_old_track_cancels_the_candidate() {
        assert_eq!(
            jumps(&[50.0, 51.0, 51.0, 51.0, 50.0, 50.0, 50.0]),
            Vec::<usize>::new()
        );
    }

    #[test]
    fn implausible_step_after_the_jump_starts_a_new_candidate() {
        assert_eq!(jumps(&[50.0, 51.0, 51.0, 52.0, 52.0, 52.0, 52.0]), [6]);
    }

    #[test]
    fn jump_at_a_low_fix_rate_is_confirmed() {
        // 0.027° is about 3 km. The fix 30 s after the old track follows
        // from both tracks.
        let latitudes = [50.0, 50.027, 50.027, 50.027, 50.027];
        assert_eq!(jumps_with_interval(10_000, &latitudes), [4]);
    }

    #[test]
    fn short_fast_change_is_not_a_jump() {
        // 0.017° is about 1.9 km.
        assert_eq!(
            jumps(&[50.0, 50.017, 50.017, 50.017, 50.017]),
            Vec::<usize>::new()
        );
    }

    #[test]
    fn long_slow_change_is_not_a_jump() {
        let mut check = PositionJumpCheck::default();
        observe(&mut check, 0, 50.0);
        // 0.1° is about 11 km, which is 111 m/s after 100 s.
        for (index, latitude) in [50.1, 50.1, 50.1, 50.1].into_iter().enumerate() {
            assert!(!observe(
                &mut check,
                100_000 + index as i64 * 1_000,
                latitude
            ));
        }
    }

    #[test]
    fn fix_utc_that_does_not_advance_is_not_checked() {
        let mut check = PositionJumpCheck::default();
        observe(&mut check, 0, 50.0);
        for _ in 0..4 {
            assert!(!observe(&mut check, 0, 51.0));
        }
        for second in 1..=4 {
            assert!(!observe(&mut check, second * 1_000, 50.0));
        }
    }

    #[test]
    fn backward_fix_utc_restarts_the_check() {
        const DAY: i64 = 24 * HOURS;
        let mut check = PositionJumpCheck::default();
        observe(&mut check, 0, 50.0);
        assert!(!observe(&mut check, -DAY, 50.0));
        for second in 1..=3 {
            assert!(!observe(&mut check, -DAY + second * 1_000, 51.0));
        }
        assert!(observe(&mut check, -DAY + 4_000, 51.0));
    }

    #[test]
    fn fix_utc_that_advances_more_than_3_hours_is_not_checked() {
        let mut check = PositionJumpCheck::default();
        observe(&mut check, 0, 50.0);
        let utc = 3 * HOURS + 1;
        for second in 0..4 {
            assert!(!observe(&mut check, utc + second * 1_000, 51.0));
        }
    }

    #[test]
    fn fix_utc_that_advances_3_hours_is_checked() {
        let mut check = PositionJumpCheck::default();
        observe(&mut check, 0, 50.0);
        // The antipode is about 20,000 km away, which needs about 1.9 km/s.
        let far = |check: &mut PositionJumpCheck, utc: i64| {
            let utc = UtcInstant::from_unix_milliseconds(UTC + utc);
            let check = check.observe(utc, LatLon::from_degrees(-50.0, -174.0));
            matches!(check, PositionCheck::Jump(_))
        };
        assert!(!far(&mut check, 3 * HOURS));
        assert!(!far(&mut check, 3 * HOURS + 1_000));
        assert!(!far(&mut check, 3 * HOURS + 2_000));
        assert!(far(&mut check, 3 * HOURS + 3_000));
    }
}

use crate::position_jump::{PositionCheck, PositionJumpCheck};
use crate::topic::{Contest, ContestResult, ContestRoute, ContestRouteKind, ContestRoutePoint};
use crate::topic::{ContestScore, LatLon};
use crate::{Sample, UtcInstant};
use aeroscore::{
    AreaBonus, ContestOptimizer, DmstFreeRoute, Fix, Line, OutAndReturn, Route, RoutePoint, Routes,
    Solution, SpeedScore, Triangle,
};

impl Contest {
    /// Returns the state of a recording without a result.
    pub(crate) fn calculating(recording_start: UtcInstant) -> Self {
        Self {
            recording_start: recording_start.unix_milliseconds(),
            result: None,
        }
    }
}

/// Finds the contest routes and scores of one flight recording.
///
/// The scorer keeps its state between samples, so a calculation after each
/// sample usually takes less than a millisecond. A calculation for a complete
/// flight can take some seconds, so the shell runs it outside the core.
///
/// The scorer does not use a sample without an altitude. It holds back a sample
/// that no glider can reach until [`PositionJumpCheck`] accepts or drops its
/// position. A confirmed position jump divides the flight into sections. A route
/// never contains fixes of two sections, so the jump gives no distance.
#[derive(Debug, Default)]
pub struct ContestScorer {
    position_check: PositionJumpCheck,
    /// The samples of the open candidate for a position jump.
    held_back: Vec<ScoredSample>,
    sections: Vec<Section>,
}

#[derive(Clone, Copy, Debug)]
struct ScoredSample {
    sample: Sample,
    altitude_meters: i32,
}

#[derive(Debug)]
struct Section {
    optimizer: ContestOptimizer,
    /// The UTC of each fix in the optimizer.
    utc: Vec<UtcInstant>,
}

impl ContestScorer {
    /// Adds the next sample of the recording. Its UTC must be later than the
    /// UTC of the sample before it.
    pub fn push(&mut self, sample: Sample) {
        let Some(altitude) = sample.altitude_msl else {
            return;
        };
        let sample = ScoredSample {
            sample,
            altitude_meters: altitude.into_inner().as_meters().round() as i32,
        };
        match self
            .position_check
            .observe(sample.sample.utc, sample.sample.position)
        {
            PositionCheck::Ignored => {}
            PositionCheck::Accepted => {
                self.held_back.clear();
                if self.sections.is_empty() {
                    self.sections.push(Section::default());
                }
                self.add(sample);
            }
            PositionCheck::Candidate => self.held_back = vec![sample],
            PositionCheck::FollowsCandidate => self.held_back.push(sample),
            PositionCheck::Jump(_) => {
                self.sections.push(Section::default());
                for held_back in std::mem::take(&mut self.held_back) {
                    self.add(held_back);
                }
                self.add(sample);
            }
        }
    }

    fn add(&mut self, sample: ScoredSample) {
        let section = self.sections.last_mut().expect("a section was added");
        section.push(sample);
    }

    /// Returns the result for all samples so far.
    ///
    /// Returns `None` without a usable sample, or when `keep_going` returns
    /// `false` before the calculation is complete. The next call continues the
    /// calculation. `keep_going` runs up to some million times for each second
    /// of the calculation, so it must be fast.
    pub fn solve_while(&mut self, mut keep_going: impl FnMut() -> bool) -> Option<ContestResult> {
        let mut solved = Vec::new();
        for section in &mut self.sections {
            let Solution::Final(routes) = section.optimizer.solve_while(&mut keep_going) else {
                return None;
            };
            solved.push(SolvedSection {
                routes,
                utc: &section.utc,
            });
        }
        let last_fix = *solved.last()?.utc.last()?;
        Some(result(&solved, last_fix))
    }
}

impl Default for Section {
    fn default() -> Self {
        Self {
            optimizer: ContestOptimizer::all(),
            utc: Vec::new(),
        }
    }
}

impl Section {
    fn push(&mut self, sample: ScoredSample) {
        let ScoredSample {
            sample: Sample { utc, position, .. },
            altitude_meters,
        } = sample;
        let start = self.utc.first().unwrap_or(&utc);
        let seconds = (utc.unix_milliseconds() - start.unix_milliseconds()) / 1_000;
        let fix = Fix::new(
            i32::try_from(seconds).unwrap_or(i32::MAX),
            position.latitude().as_degrees(),
            position.longitude().as_degrees(),
            altitude_meters,
        );
        let Ok(fix) = fix else {
            return;
        };
        if self.optimizer.push(fix).is_ok() {
            self.utc.push(utc);
        }
    }
}

/// The points of one contest and the routes that give them.
type SectionScore = (f64, Vec<ContestRoute>);

struct SolvedSection<'a> {
    routes: Routes,
    utc: &'a [UtcInstant],
}

impl SolvedSection<'_> {
    fn route(
        &self,
        kind: ContestRouteKind,
        distance_meters: f64,
        points: impl IntoIterator<Item = RoutePoint>,
    ) -> ContestRoute {
        let points = points.into_iter().map(|point| ContestRoutePoint {
            unix_milliseconds: self.utc[point.index].unix_milliseconds(),
            position: LatLon {
                latitude_degrees: point.fix.latitude(),
                longitude_degrees: point.fix.longitude(),
            },
        });
        ContestRoute {
            kind,
            distance_meters,
            points: points.collect(),
        }
    }

    fn turnpoint_route(&self, kind: ContestRouteKind, route: &Route) -> ContestRoute {
        self.route(kind, route.distance(), route.points().iter().copied())
    }

    fn triangle(&self, triangle: &Triangle) -> ContestRoute {
        let [a, b, c] = *triangle.turnpoints();
        let points = [triangle.start(), a, b, c, triangle.finish()];
        self.route(ContestRouteKind::FaiTriangle, triangle.distance(), points)
    }

    fn out_and_return(&self, route: &OutAndReturn) -> ContestRoute {
        let points = [route.start(), route.turnpoint(), route.finish()];
        self.route(ContestRouteKind::OutAndReturn, route.distance(), points)
    }

    fn line(&self, kind: ContestRouteKind, line: &Line) -> ContestRoute {
        self.route(kind, line.distance(), [line.start(), line.finish()])
    }

    /// Returns the best route of each kind.
    fn routes(&self) -> impl Iterator<Item = ContestRoute> {
        use ContestRouteKind as Kind;

        let routes = &self.routes;
        let free_5 = routes.free_5_turnpoints.as_ref();
        let free_3 = routes.free_3_turnpoints.as_ref();
        let straight_line = routes.straight_line.as_ref();
        let olc_distance = routes.olc_distance.as_ref();
        let speed_2 = routes.speed_2_turnpoints.as_ref();
        let speed_3 = routes.speed_3_turnpoints.as_ref();
        [
            free_5.map(|route| self.turnpoint_route(Kind::FreeDistance5Turnpoints, route)),
            free_3.map(|route| self.turnpoint_route(Kind::FreeDistance3Turnpoints, route)),
            routes.triangle.as_ref().map(|route| self.triangle(route)),
            routes
                .out_and_return
                .as_ref()
                .map(|route| self.out_and_return(route)),
            straight_line.map(|line| self.line(Kind::StraightLine, line)),
            olc_distance.map(|line| self.line(Kind::OlcDistance, line)),
            speed_2.map(|route| self.turnpoint_route(Kind::Speed2Turnpoints, route)),
            speed_3.map(|route| self.turnpoint_route(Kind::Speed3Turnpoints, route)),
        ]
        .into_iter()
        .flatten()
    }

    fn weglide_free(&self) -> Option<SectionScore> {
        let score = self.routes.weglide()?;
        let kind = ContestRouteKind::FreeDistance5Turnpoints;
        let area_bonus = match score.area_bonus() {
            AreaBonus::Triangle(triangle) => self.triangle(triangle),
            AreaBonus::OutAndReturn(route) => self.out_and_return(route),
        };
        let routes = vec![
            self.turnpoint_route(kind, score.free_distance()),
            area_bonus,
        ];
        Some((score.points(), routes))
    }

    fn dmst_free(&self) -> Option<SectionScore> {
        use ContestRouteKind as Kind;

        let score = self.routes.dmst_free()?;
        let route = match score.route() {
            DmstFreeRoute::FreeDistance(route) => {
                self.turnpoint_route(Kind::FreeDistance3Turnpoints, route)
            }
            DmstFreeRoute::Triangle(triangle) => self.triangle(triangle),
            DmstFreeRoute::OutAndReturn(route) => self.out_and_return(route),
            DmstFreeRoute::StraightLine(line) => self.line(Kind::StraightLine, line),
        };
        Some((score.points(), vec![route]))
    }

    fn olc_plus(&self) -> Option<SectionScore> {
        use ContestRouteKind as Kind;

        let score = self.routes.olc_plus()?;
        let mut routes = vec![self.turnpoint_route(Kind::FreeDistance5Turnpoints, score.classic())];
        routes.extend(score.triangle().map(|triangle| self.triangle(triangle)));
        routes.push(self.line(Kind::OlcDistance, score.olc_distance()));
        Some((score.points(), routes))
    }

    fn speed(&self, kind: ContestRouteKind, score: Option<SpeedScore>) -> Option<SectionScore> {
        let score = score?;
        Some((
            score.points(),
            vec![self.turnpoint_route(kind, score.route())],
        ))
    }

    fn weglide_speed(&self) -> Option<SectionScore> {
        self.speed(
            ContestRouteKind::Speed2Turnpoints,
            self.routes.weglide_speed(),
        )
    }

    fn dmst_speed(&self) -> Option<SectionScore> {
        self.speed(ContestRouteKind::Speed2Turnpoints, self.routes.dmst_speed())
    }

    fn speed_olc(&self) -> Option<SectionScore> {
        self.speed(ContestRouteKind::Speed3Turnpoints, self.routes.speed_olc())
    }
}

/// The routes of a result, without duplicates.
#[derive(Default)]
struct RouteList(Vec<ContestRoute>);

impl RouteList {
    /// Returns the index of the route, or `None` for a route without a
    /// distance, which is not in the list.
    fn index(&mut self, route: ContestRoute) -> Option<usize> {
        if route.distance_meters <= 0. {
            return None;
        }
        let index = self.0.iter().position(|known| *known == route);
        Some(index.unwrap_or_else(|| {
            self.0.push(route);
            self.0.len() - 1
        }))
    }
}

fn result(sections: &[SolvedSection<'_>], last_fix: UtcInstant) -> ContestResult {
    let mut best: Vec<ContestRoute> = Vec::new();
    for route in sections.iter().flat_map(SolvedSection::routes) {
        match best.iter_mut().find(|best| best.kind == route.kind) {
            Some(best) if route.distance_meters > best.distance_meters => *best = route,
            Some(_) => {}
            None => best.push(route),
        }
    }
    let mut routes = RouteList::default();
    for route in best {
        routes.index(route);
    }

    let mut score = |score: fn(&SolvedSection<'_>) -> Option<SectionScore>| {
        let (points, used) = sections
            .iter()
            .filter_map(score)
            .max_by(|(a, _), (b, _)| a.total_cmp(b))
            .unwrap_or_default();
        let routes = used.into_iter().filter_map(|route| routes.index(route));
        ContestScore {
            points,
            routes: routes.collect(),
        }
    };
    let weglide_free = score(|section| section.weglide_free());
    let dmst_free = score(|section| section.dmst_free());
    let olc_plus = score(|section| section.olc_plus());
    let weglide_speed = score(|section| section.weglide_speed());
    let dmst_speed = score(|section| section.dmst_speed());
    let speed_olc = score(|section| section.speed_olc());
    ContestResult {
        last_fix: last_fix.unix_milliseconds(),
        routes: routes.0,
        weglide_free,
        dmst_free,
        olc_plus,
        weglide_speed,
        dmst_speed,
        speed_olc,
    }
}

#[cfg(test)]
mod tests;

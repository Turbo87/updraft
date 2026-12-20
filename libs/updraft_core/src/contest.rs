use crate::position_jump::{PositionCheck, PositionJumpCheck};
use crate::topic::{
    ClosingRoute, Contest, ContestPart, ContestResult, ContestRoute, ContestRouteKind,
    ContestRoutePoint, ContestScore, ContestScores, HomeProjection, LatLon, ProjectedRoute,
};
use crate::{GlideSnapshot, Sample, UtcInstant};
use aeroscore::{
    AreaBonus, ContestOptimizer, DmstFreeRoute, FinalGlide, Fix, Line, OutAndReturn,
    ProjectedPoint, ProjectedRoutes, Route, RoutePoint, Routes, Solution, SpeedScore, Triangle,
};
use updraft_units::{Length, MslAltitude};

impl Contest {
    /// Returns the state of a recording without a result.
    pub(crate) fn calculating(recording_start: UtcInstant) -> Self {
        Self {
            recording_start: recording_start.unix_milliseconds(),
            result: None,
        }
    }
}

/// A straight way home with a constant glide ratio.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HomeGlide {
    position: updraft_geo::LatLon,
    arrival_altitude: MslAltitude,
    /// The distance over the ground divided by the height loss.
    glide_ratio: f64,
}

impl HomeGlide {
    /// Creates the way to the position of `home` with the values of `glide`.
    ///
    /// The arrival altitude is the terrain elevation at home plus the arrival
    /// reserve. Without a terrain elevation, the altitude of `home` replaces it.
    /// Returns `None` when both are missing, or when
    /// [`GlideSnapshot::glide_ratio_to()`] gives no value.
    pub fn new(
        glide: &GlideSnapshot,
        home: &Sample,
        terrain_elevation_meters: Option<f64>,
    ) -> Option<Self> {
        let elevation = match terrain_elevation_meters {
            Some(meters) => Length::from_meters(meters),
            None => home.altitude_msl?.into_inner(),
        };
        let reserve = Length::from_meters(glide.arrival_reserve.meters());
        Some(Self {
            position: home.position,
            arrival_altitude: MslAltitude::new(elevation + reserve),
            glide_ratio: glide.glide_ratio_to(home.position)?,
        })
    }

    fn final_glide(&self) -> Option<FinalGlide> {
        FinalGlide::new(
            self.position.latitude().as_degrees(),
            self.position.longitude().as_degrees(),
            whole_meters(self.arrival_altitude),
            self.glide_ratio,
        )
        .ok()
    }
}

fn whole_meters(altitude: MslAltitude) -> i32 {
    altitude.into_inner().as_meters().round() as i32
}

/// The first fix that counts for the contest scores.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum ScoreStart {
    /// The first fix of the recording, when the takeoff is unknown.
    #[default]
    FirstFix,
    /// Always the newest fix, so the distance of a launch in progress does not count.
    NewestFix,
    /// The first fix at or after this time, such as the release.
    At(UtcInstant),
}

/// A time with a running engine. Its distance does not count for the contest scores.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EngineRun {
    /// The fixes up to this time still count.
    pub start: UtcInstant,
    /// The fixes from this time on count again. This is `None` while the engine runs.
    pub stop: Option<UtcInstant>,
}

impl EngineRun {
    /// Returns whether the time is after the start and not after the stop.
    fn contains(&self, utc: UtcInstant) -> bool {
        utc > self.start && self.stop.is_none_or(|stop| utc <= stop)
    }
}

/// The part of the flight recording that the contest scores use.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScoredFlight {
    /// The sample at the takeoff of the latest flight. Its UTC is the published
    /// [`FlightState::takeoff`](crate::FlightState::takeoff).
    ///
    /// This is `None` until a takeoff is confirmed, and after a start in the air.
    pub takeoff: Option<Sample>,
    pub start: ScoreStart,
    /// The confirmed engine runs of the recording in time order, also before the start.
    pub engine_runs: Vec<EngineRun>,
}

/// Finds the contest routes and scores of one flight recording.
///
/// The scorer keeps its state between samples, so a calculation after each
/// sample usually takes less than a millisecond. A calculation for a complete
/// flight can take some seconds, so the shell runs it outside the core.
///
/// The scorer does not use a sample without an altitude. It holds back a sample
/// that no glider can reach until [`PositionJumpCheck`] accepts or drops its
/// position. A confirmed position jump and an [`EngineRun`] divide the flight into
/// sections. A route never contains fixes of two sections, so they give no distance.
///
/// The [`ScoreStart`] and the engine runs can change at any time, because the scorer
/// keeps all samples.
#[derive(Debug, Default)]
pub struct ContestScorer {
    first: Option<Sample>,
    position_check: PositionJumpCheck,
    /// The samples of the open candidate for a position jump.
    held_back: Vec<ScoredSample>,
    /// All samples with an accepted position, also before the start.
    samples: Vec<ScoredSample>,
    start: ScoreStart,
    engine_runs: Vec<EngineRun>,
    /// The sections from the start on.
    sections: Vec<Section>,
}

#[derive(Clone, Copy, Debug)]
struct ScoredSample {
    utc: UtcInstant,
    position: updraft_geo::LatLon,
    altitude_meters: i32,
    /// Whether this is the first sample after a confirmed position jump.
    follows_jump: bool,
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
        self.first.get_or_insert(sample);
        let Sample { utc, position, .. } = sample;
        let sample = ScoredSample {
            utc,
            position,
            altitude_meters: whole_meters(altitude),
            follows_jump: false,
        };
        match self.position_check.observe(utc, position) {
            PositionCheck::Ignored => {}
            PositionCheck::Accepted => {
                self.held_back.clear();
                self.add(sample);
            }
            PositionCheck::Candidate => self.held_back = vec![sample],
            PositionCheck::FollowsCandidate => self.held_back.push(sample),
            PositionCheck::Jump(_) => {
                self.held_back.push(sample);
                self.held_back[0].follows_jump = true;
                for held_back in std::mem::take(&mut self.held_back) {
                    self.add(held_back);
                }
            }
        }
    }

    /// Changes the first sample that the result uses. This also applies to later samples.
    pub fn start_at(&mut self, start: ScoreStart) {
        if self.start == start {
            return;
        }
        self.start = start;
        self.divide();
    }

    /// Changes the engine runs that divide the flight. This also applies to later samples.
    pub fn split_at(&mut self, engine_runs: Vec<EngineRun>) {
        if self.engine_runs == engine_runs {
            return;
        }
        self.engine_runs = engine_runs;
        self.divide();
    }

    /// Creates the sections again from all samples.
    fn divide(&mut self) {
        self.sections.clear();
        for index in 0..self.samples.len() {
            self.score(self.samples[index]);
        }
    }

    /// Returns the first sample with an altitude. Its position is the home of
    /// the home projection until a takeoff is confirmed.
    pub fn first_sample(&self) -> Option<&Sample> {
        self.first.as_ref()
    }

    fn add(&mut self, sample: ScoredSample) {
        self.samples.push(sample);
        self.score(sample);
    }

    /// Adds the sample to the sections unless it is before the start.
    fn score(&mut self, sample: ScoredSample) {
        match self.start {
            ScoreStart::At(start) if sample.utc < start => return,
            ScoreStart::NewestFix => self.sections.clear(),
            _ => {}
        }
        let mut engine_runs = self.engine_runs.iter().rev();
        let engine_run = engine_runs.find(|run| run.contains(sample.utc));
        if let Some(run) = engine_run {
            // The newest fix replaces the fix before it, so the engine run has no distance. The
            // fix at the stop stays and starts the next section.
            let in_run = |utc: &UtcInstant| *utc > run.start;
            self.sections
                .pop_if(|section| section.utc.first().is_none_or(in_run));
        }
        if engine_run.is_some() || sample.follows_jump || self.sections.is_empty() {
            self.sections.push(Section::default());
        }
        let section = self.sections.last_mut().expect("a section was added");
        section.push(sample);
    }

    /// Returns the result for all samples from the start on.
    ///
    /// The projections start at the last sample that the scorer uses. Without
    /// `home`, the result has no home projection.
    ///
    /// Returns `None` without a usable sample from the start on, or when `keep_going` returns
    /// `false` before the calculation is complete. The next call continues the
    /// calculation. `keep_going` runs up to some million times for each second
    /// of the calculation, so it must be fast.
    pub fn solve_while(
        &mut self,
        home: Option<HomeGlide>,
        mut keep_going: impl FnMut() -> bool,
    ) -> Option<ContestResult> {
        let mut routes = Vec::new();
        for section in &mut self.sections {
            routes.push(complete(section.optimizer.solve_while(&mut keep_going))?);
        }

        let current = self.sections.last_mut()?;
        let last_fix = *current.utc.last()?;
        let home = match home.and_then(|home| home.final_glide()) {
            Some(glide) => Some(complete(
                current.optimizer.project_while(glide, &mut keep_going),
            )?),
            None => None,
        };
        let closing = complete(current.optimizer.project_closing_while(&mut keep_going))?;

        let solved: Vec<_> = routes
            .into_iter()
            .zip(&self.sections)
            .map(|(routes, section)| SolvedSection {
                routes,
                utc: &section.utc,
            })
            .collect();
        let current = solved.last()?;
        let closing_route =
            |route: Option<aeroscore::ClosingRoute>| route.map(|route| current.closing(&route));
        let current_part = (solved.len() > 1).then(|| ContestPart {
            start: current.utc[0].unix_milliseconds(),
            scores: best_scores(std::slice::from_ref(current)),
        });
        Some(ContestResult {
            last_fix: last_fix.unix_milliseconds(),
            best: best_scores(&solved),
            current_part,
            home_projection: home.and_then(|routes| current.home_projection(routes)),
            closing_triangle: closing_route(closing.triangle),
            closing_out_and_return: closing_route(closing.out_and_return),
        })
    }
}

fn complete<T>(solution: Solution<T>) -> Option<T> {
    match solution {
        Solution::Final(result) => Some(result),
        Solution::Interim(_) => None,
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
            utc,
            position,
            altitude_meters,
            ..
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
        ContestRoute {
            kind,
            distance_meters,
            points: points.into_iter().map(|point| self.point(point)).collect(),
        }
    }

    fn point(&self, point: RoutePoint) -> ContestRoutePoint {
        ContestRoutePoint {
            unix_milliseconds: self.utc[point.index].unix_milliseconds(),
            position: LatLon {
                latitude_degrees: point.fix.latitude(),
                longitude_degrees: point.fix.longitude(),
            },
        }
    }

    fn home_projection(&self, routes: ProjectedRoutes) -> Option<HomeProjection> {
        Some(HomeProjection {
            level_distance_meters: routes.level_distance(),
            free_distance_5_turnpoints: self.projected(&routes.free_5_turnpoints?),
            free_distance_3_turnpoints: self.projected(&routes.free_3_turnpoints?),
        })
    }

    fn projected(&self, route: &aeroscore::ProjectedRoute) -> ProjectedRoute {
        let mut projected = ProjectedRoute {
            distance_meters: route.distance(),
            points: Vec::new(),
            finish_on_way_home: None,
        };
        for point in route.points() {
            match point {
                ProjectedPoint::Recorded(point) => projected.points.push(self.point(*point)),
                ProjectedPoint::Glide(point) => {
                    projected.finish_on_way_home = Some(LatLon {
                        latitude_degrees: point.latitude(),
                        longitude_degrees: point.longitude(),
                    });
                }
            }
        }
        projected
    }

    fn closing(&self, route: &aeroscore::ClosingRoute) -> ClosingRoute {
        let turnpoints = route.turnpoints().iter().map(|point| self.point(*point));
        ClosingRoute {
            distance_meters: route.distance(),
            start: self.point(route.start()),
            turnpoints: turnpoints.collect(),
            distance_to_start_meters: route.distance_to_start(),
            bearing_to_start_degrees: route.bearing_to_start(),
            min_finish_altitude_msl_meters: route.min_finish_altitude().into(),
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

/// Returns the best routes and scores of the sections.
fn best_scores(sections: &[SolvedSection<'_>]) -> ContestScores {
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
    ContestScores {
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

use crate::{Airspace, AirspaceDataset, AirspaceId};
use updraft_geo::{BoundingBox, CheapRuler, LatLon, PointOnLine};
use updraft_units::Length;

/// The horizontal distance from a position to the boundary of one airspace.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AirspaceBoundaryDistance<'a> {
    /// The measured airspace.
    pub airspace: &'a Airspace,
    /// Whether the airspace contains the position.
    pub inside: bool,
    /// The closest point on the boundary and its distance from the position.
    pub closest: PointOnLine,
}

impl<'a> AirspaceBoundaryDistance<'a> {
    fn measure(airspace: &'a Airspace, ruler: &CheapRuler, position: LatLon) -> Self {
        Self {
            airspace,
            inside: airspace.polygon.contains(position),
            closest: airspace.polygon.closest_boundary_point(ruler, position),
        }
    }
}

/// One part of a line that is inside an airspace.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AirspaceCrossing<'a> {
    /// The crossed airspace.
    pub airspace: &'a Airspace,
    /// The distance along the line where it enters the airspace, or `None`
    /// when the line starts inside.
    pub entry: Option<Length>,
    /// The distance along the line where it leaves the airspace, or `None`
    /// when the line ends inside.
    pub exit: Option<Length>,
}

impl AirspaceDataset {
    /// Returns the airspaces that contain `position` and that `filter`
    /// accepts, in dataset order.
    ///
    /// The query is horizontal only. It ignores the altitude limits. The
    /// containment test follows [`Polygon::contains()`].
    ///
    /// [`Polygon::contains()`]: updraft_geo::Polygon::contains
    pub fn containing<F>(&self, position: LatLon, filter: F) -> impl Iterator<Item = &Airspace>
    where
        F: Fn(&Airspace) -> bool,
    {
        self.candidates(move |bounding_box| bounding_box.contains(position))
            .filter(move |airspace| filter(airspace) && airspace.polygon.contains(position))
    }

    /// Returns the airspaces within `radius` of `position` that `filter`
    /// accepts, in dataset order.
    ///
    /// An airspace is within the radius when it contains `position` or when
    /// its boundary is at most `radius` away. The distance is horizontal and
    /// follows [`Polygon::closest_boundary_point()`].
    ///
    /// [`Polygon::closest_boundary_point()`]: updraft_geo::Polygon::closest_boundary_point
    pub fn within<F>(
        &self,
        position: LatLon,
        radius: Length,
        filter: F,
    ) -> impl Iterator<Item = &Airspace>
    where
        F: Fn(&Airspace) -> bool,
    {
        let ruler = CheapRuler::new(position.latitude());
        self.candidates_near(&ruler, position, radius)
            .filter(move |airspace| {
                filter(airspace)
                    && (airspace.polygon.contains(position)
                        || airspace
                            .polygon
                            .closest_boundary_point(&ruler, position)
                            .distance
                            <= radius)
            })
    }

    /// Returns the boundary distance of each airspace within `radius` of
    /// `position` that `filter` accepts, in dataset order.
    ///
    /// The query selects the same airspaces as [`Self::within()`]. For an
    /// airspace that contains `position`, the boundary distance can be
    /// larger than `radius`.
    pub fn boundary_distances<F>(
        &self,
        position: LatLon,
        radius: Length,
        filter: F,
    ) -> impl Iterator<Item = AirspaceBoundaryDistance<'_>>
    where
        F: Fn(&Airspace) -> bool,
    {
        let ruler = CheapRuler::new(position.latitude());
        self.candidates_near(&ruler, position, radius)
            .filter(move |airspace| filter(airspace))
            .map(move |airspace| AirspaceBoundaryDistance::measure(airspace, &ruler, position))
            .filter(move |result| result.inside || result.closest.distance <= radius)
    }

    /// Returns the boundary distance of the airspace `id` from `position`,
    /// or `None` if the dataset has no airspace with this ID.
    ///
    /// The query has no radius. It measures the airspace at any distance and
    /// skips the bounding-box test.
    pub fn boundary_distance(
        &self,
        id: AirspaceId,
        position: LatLon,
    ) -> Option<AirspaceBoundaryDistance<'_>> {
        let airspace = self.airspaces().get(usize::try_from(id.0).ok()?)?;
        let ruler = CheapRuler::new(position.latitude());
        Some(AirspaceBoundaryDistance::measure(
            airspace, &ruler, position,
        ))
    }

    /// Returns the parts of `line` inside the airspaces that `filter`
    /// accepts, in order of their entry along the line.
    ///
    /// A line that leaves an airspace and enters it again gives one result
    /// for each part. Parts that start at the same distance keep the dataset
    /// order. The distances along the line use a [`CheapRuler`] at the first
    /// point of `line`. A line with a non-finite coordinate has no
    /// crossings. The query is horizontal only and follows
    /// [`Polygon::crossings()`].
    ///
    /// [`Polygon::crossings()`]: updraft_geo::Polygon::crossings
    pub fn crossings<F>(&self, line: &[LatLon], filter: F) -> Vec<AirspaceCrossing<'_>>
    where
        F: Fn(&Airspace) -> bool,
    {
        let Some(range) = BoundingBox::from_points(line.iter().copied()) else {
            return Vec::new();
        };
        let ruler = CheapRuler::new(line[0].latitude());
        let mut crossings: Vec<_> = self
            .candidates(|bounding_box| bounding_box.intersects(range))
            .filter(|airspace| filter(airspace))
            .flat_map(|airspace| {
                let crossings = airspace.polygon.crossings(&ruler, line);
                crossings.into_iter().map(move |crossing| AirspaceCrossing {
                    airspace,
                    entry: crossing.entry,
                    exit: crossing.exit,
                })
            })
            .collect();
        crossings.sort_by(|a, b| {
            let entry =
                |crossing: &AirspaceCrossing<'_>| crossing.entry.map_or(0., Length::as_meters);
            entry(a).total_cmp(&entry(b))
        });
        crossings
    }

    /// Returns the airspaces whose bounding box is within `radius` of
    /// `position`, as `ruler` measures it.
    fn candidates_near<'a>(
        &'a self,
        ruler: &CheapRuler,
        position: LatLon,
        radius: Length,
    ) -> impl Iterator<Item = &'a Airspace> + use<'a> {
        // The closest boundary point is inside the bounding box of the
        // airspace. `range` uses the same east and north scale as the
        // distance, so the bounding-box test keeps each matching airspace.
        let range = ruler.buffer_point(position, radius);
        self.candidates(move |bounding_box| bounding_box.intersects(range))
    }

    /// Returns the airspaces whose bounding box passes `test`.
    fn candidates<T>(&self, test: T) -> impl Iterator<Item = &Airspace>
    where
        T: Fn(BoundingBox) -> bool,
    {
        self.airspaces()
            .iter()
            .zip(&self.bounding_boxes)
            .filter(move |&(_, &bounding_box)| test(bounding_box))
            .map(|(airspace, _)| airspace)
    }
}

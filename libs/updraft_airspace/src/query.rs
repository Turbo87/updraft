use crate::{Airspace, AirspaceDataset};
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
            .filter_map(move |airspace| {
                let inside = airspace.polygon.contains(position);
                let closest = airspace.polygon.closest_boundary_point(&ruler, position);
                (inside || closest.distance <= radius).then_some(AirspaceBoundaryDistance {
                    airspace,
                    inside,
                    closest,
                })
            })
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

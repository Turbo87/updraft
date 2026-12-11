use crate::{Airspace, AirspaceDataset};
use updraft_geo::{BoundingBox, CheapRuler, LatLon};
use updraft_units::Length;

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
        // The closest boundary point is inside the bounding box of the
        // airspace. `range` uses the same east and north scale as the
        // distance, so the bounding-box test keeps each matching airspace.
        let range = ruler.buffer_point(position, radius);
        self.candidates(move |bounding_box| bounding_box.intersects(range))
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

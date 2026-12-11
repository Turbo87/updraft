use crate::{Airspace, AirspaceDataset};
use updraft_geo::{BoundingBox, LatLon};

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

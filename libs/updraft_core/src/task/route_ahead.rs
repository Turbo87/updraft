use updraft_geo::LatLon;
use updraft_units::{Angle, Length};

/// The rest of the route from the next point to the finish.
#[derive(Clone, Debug, PartialEq)]
pub struct RouteAhead {
    /// The place to which task navigation guides. This is the target of an area, or the center of another point.
    pub target: LatLon,
    /// The distance and the initial bearing of each leg after [`Self::target`]. The last leg goes to the center of the
    /// finish.
    pub later_legs: Vec<(Length, Angle)>,
}

impl RouteAhead {
    /// Returns the route through these places. `None` without a place.
    pub fn through(places: &[LatLon]) -> Option<Self> {
        let legs = places.windows(2);
        Some(Self {
            target: *places.first()?,
            later_legs: legs.map(|leg| leg[0].distance_bearing(leg[1])).collect(),
        })
    }
}

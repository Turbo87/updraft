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
    /// The places of the complete route of an AAT, see [`TaskValues::route`](super::TaskValues::route). The list is empty
    /// in a racing task.
    pub places: Vec<LatLon>,
}

impl RouteAhead {
    /// Returns the rest of the route of an AAT through these `places`. `next` is the index of the next point. `None` when
    /// this point has no place.
    pub fn of_aat(places: Vec<LatLon>, next: usize) -> Option<Self> {
        let ahead = places.get(next..)?;
        let legs = ahead.windows(2);
        Some(Self {
            target: *ahead.first()?,
            later_legs: legs.map(|leg| leg[0].distance_bearing(leg[1])).collect(),
            places,
        })
    }
}

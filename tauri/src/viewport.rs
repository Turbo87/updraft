use updraft_geo::BoundingBox;
use updraft_units::Angle;

/// Converts the bounds of the map in the frontend.
///
/// Bounds use `[west, south, east, north]`. Longitudes may span multiple world copies.
/// Pass `east >= west`, including when the viewport crosses the antimeridian.
pub fn viewport([west, south, east, north]: [f64; 4]) -> Result<BoundingBox, &'static str> {
    let width = east - west;
    if ![west, south, east, north, width]
        .iter()
        .all(|value| value.is_finite())
        || south < -90.
        || north > 90.
        || south > north
        || width < 0.
    {
        return Err("Invalid viewport bounds");
    }
    let (west, east) = if width >= 360. {
        (Angle::from_degrees(-180.), Angle::from_degrees(180.))
    } else {
        (
            Angle::from_degrees(west).normalized_signed(),
            Angle::from_degrees(east).normalized_signed(),
        )
    };
    Ok(BoundingBox::new(
        Angle::from_degrees(south),
        Angle::from_degrees(north),
        west,
        east,
    ))
}

use approx::assert_abs_diff_eq;
use claims::assert_le;
use updraft_geo::LatLon;
use updraft_obs_zone::{SectorZone, ZoneVisit};
use updraft_units::{Angle, Length};

const BERGISCHES_LAND: LatLon = LatLon::from_degrees(51., 7.);
const NEW_SOUTH_WALES: LatLon = LatLon::from_degrees(-33., 149.);
const ICELAND: LatLon = LatLon::from_degrees(64., -20.);
const ANTIMERIDIAN: LatLon = LatLon::from_degrees(0., 179.99);

const CYLINDER: SectorZone = SectorZone {
    center: BERGISCHES_LAND,
    axis: Angle::ZERO,
    outer_radius: Some(Length::from_meters(500.)),
    outer_half_angle: Angle::from_degrees(180.),
    inner_radius: Length::ZERO,
    inner_half_angle: Angle::ZERO,
};

const KEYHOLE: SectorZone = SectorZone {
    center: BERGISCHES_LAND,
    axis: Angle::from_degrees(200.),
    outer_radius: Some(Length::from_kilometers(10.)),
    outer_half_angle: Angle::from_degrees(45.),
    inner_radius: Length::from_meters(500.),
    inner_half_angle: Angle::from_degrees(180.),
};

const OPEN_KEYHOLE: SectorZone = SectorZone {
    center: NEW_SOUTH_WALES,
    axis: Angle::from_degrees(20.),
    outer_radius: None,
    ..KEYHOLE
};

const SECTOR: SectorZone = SectorZone {
    center: ICELAND,
    axis: Angle::from_degrees(270.),
    inner_radius: Length::ZERO,
    inner_half_angle: Angle::ZERO,
    ..KEYHOLE
};

/// A cylinder with a hole in the middle.
const RING: SectorZone = SectorZone {
    center: ANTIMERIDIAN,
    outer_radius: Some(Length::from_kilometers(3.)),
    inner_radius: Length::from_kilometers(1.),
    ..CYLINDER
};

/// A half disc that has only a narrow sector inside the inner radius.
const NARROW_KEYHOLE: SectorZone = SectorZone {
    center: BERGISCHES_LAND,
    axis: Angle::from_degrees(315.),
    outer_radius: Some(Length::from_kilometers(10.)),
    outer_half_angle: Angle::from_degrees(90.),
    inner_radius: Length::from_kilometers(2.),
    inner_half_angle: Angle::from_degrees(30.),
};

/// Positions 0.5 m or 1° from a limit of a zone, from the JavaScript version of `GeographicLib`.
const POSITIONS: [(SectorZone, (f64, f64), bool); 34] = [
    (CYLINDER, (50.9975544, 7.0059673), true),
    (CYLINDER, (50.9975495, 7.0059793), false),
    (KEYHOLE, (50.9155254, 6.9513683), true),
    (KEYHOLE, (50.915517, 6.9513634), false),
    (KEYHOLE, (50.9595998, 7.031197), false),
    (KEYHOLE, (50.9589374, 7.0289453), true),
    (KEYHOLE, (50.9802801, 6.9360083), true),
    (KEYHOLE, (50.9817013, 6.9349561), false),
    (KEYHOLE, (51.0042192, 7.0024339), true),
    (KEYHOLE, (51.0042276, 7.0024388), false),
    // 400 km from the center
    (OPEN_KEYHOLE, (-29.7442584, 147.1881776), false),
    (OPEN_KEYHOLE, (-29.6928787, 147.3198208), true),
    (OPEN_KEYHOLE, (-31.3613194, 152.7790021), true),
    (OPEN_KEYHOLE, (-31.4734113, 152.8456948), false),
    (OPEN_KEYHOLE, (-33.0042322, 148.9981718), true),
    (OPEN_KEYHOLE, (-33.0042407, 148.9981682), false),
    (SECTOR, (63.9998562, -20.2043554), true),
    (SECTOR, (63.9998562, -20.2043758), false),
    (SECTOR, (63.9993547, -20.0014196), false),
    (SECTOR, (63.9993769, -20.0014701), true),
    (SECTOR, (64.0006231, -20.0014701), true),
    (SECTOR, (64.0006453, -20.0014197), false),
    (RING, (0., 179.9989787), false),
    (RING, (0., 179.9989876), true),
    (RING, (0., -179.983055), true),
    (RING, (0., -179.983046), false),
    (NARROW_KEYHOLE, (51.0063557, 6.9899255), true),
    (NARROW_KEYHOLE, (51.0021738, 6.986177), false),
    (NARROW_KEYHOLE, (51.0024769, 6.9863056), true),
    (NARROW_KEYHOLE, (51.0086406, 6.9960727), true),
    (NARROW_KEYHOLE, (51.0087218, 6.9965531), false),
    (NARROW_KEYHOLE, (50.9875129, 6.9795159), false),
    (NARROW_KEYHOLE, (50.9875066, 6.9795057), true),
    (NARROW_KEYHOLE, (50.9676591, 6.9505556), false),
];

#[test]
fn contains_matches_geographiclib() {
    for (zone, (latitude, longitude), inside) in POSITIONS {
        let position = LatLon::from_degrees(latitude, longitude);
        assert_eq!(zone.contains(position), inside, "{zone:?} {position:?}");
    }
}

/// The latitude and longitude of the first and of the second position.
type Track = ((f64, f64), (f64, f64));

/// Asserts that a track visits a zone at the expected fractions, within 0.1 m along the track.
#[track_caller]
fn assert_visits(zone: SectorZone, track: Track, expected: &[(Option<f64>, Option<f64>)]) {
    let [from, to] = [track.0, track.1].map(|(lat, lon)| LatLon::from_degrees(lat, lon));
    let visits = zone.visits(from, to);
    assert_eq!(visits.len(), expected.len(), "{visits:?}");
    let epsilon = 0.1 / from.distance(to).as_meters();
    for (visit, &(entry, exit)) in visits.iter().zip(expected) {
        assert_abs_diff_eq!(visit.entry, entry, epsilon = epsilon);
        assert_abs_diff_eq!(visit.exit, exit, epsilon = epsilon);
    }
}

// The expected fractions come from a search along the geodesic between the two positions, with the
// JavaScript version of `GeographicLib`.

#[test]
fn a_track_between_two_positions_outside_visits_a_cylinder() {
    let expected = [(Some(0.252336785), Some(0.873447858))];
    let track = ((50.99723, 6.98795), (51.00315, 7.00864));
    assert_visits(CYLINDER, track, &expected);
}

#[test]
fn a_track_visits_a_keyhole_once_across_both_parts() {
    let (inside, outside) = ((50.99766, 7.00214), (50.91897, 6.91028));
    assert_visits(KEYHOLE, (inside, outside), &[(None, Some(0.90804563))]);
    assert_visits(KEYHOLE, (outside, inside), &[(Some(0.09195437), None)]);
    let sector = ((50.92918, 7.01976), (50.9595, 6.88906));
    assert_visits(KEYHOLE, sector, &[(None, None)]);
}

#[test]
fn a_track_can_visit_only_one_part_of_a_keyhole() {
    let expected = [(Some(0.245046944), Some(0.815655625))];
    let track = ((50.99859, 7.01263), (51.0036, 6.99013));
    assert_visits(KEYHOLE, track, &expected);
    // Behind the arc of the sector
    let track = ((50.89377, 6.97038), (50.91037, 6.9339));
    assert_visits(KEYHOLE, track, &[]);
}

#[test]
fn a_track_crosses_the_sides_of_a_sector_without_an_outer_limit() {
    // 40 km, 120 km, and 300 km from the center
    let exit = [(None, Some(0.307763872))];
    let track = ((-32.83568, 149.38067), (-32.85378, 149.4488));
    assert_visits(OPEN_KEYHOLE, track, &exit);
    let entry = [(Some(0.499807352), None)];
    let track = ((-32.06126, 148.36463), (-31.98155, 148.5654));
    assert_visits(OPEN_KEYHOLE, track, &entry);
    let entry = [(Some(0.331894212), None)];
    let track = ((-30.56071, 147.6296), (-30.48683, 147.77134));
    assert_visits(OPEN_KEYHOLE, track, &entry);
    // Through the cylinder into the sector
    let entry = [(Some(0.416662686), None)];
    let track = ((-33.02542, 148.98902), (-32.97458, 149.01098));
    assert_visits(OPEN_KEYHOLE, track, &entry);
}

#[test]
fn a_track_visits_a_sector_without_an_inner_part() {
    let exit = [(None, Some(0.959010292))];
    let track = ((63.96855, -20.12375), (63.99767, -20.00307));
    assert_visits(SECTOR, track, &exit);
    let expected = [(Some(0.063350338), Some(0.791937645))];
    let track = ((63.93811, -20.11797), (64.05367, -20.21279));
    assert_visits(SECTOR, track, &expected);
}

#[test]
fn a_track_can_visit_a_zone_twice() {
    let expected = [(None, Some(0.225242778)), (Some(0.662819936), None)];
    let track = ((0., 179.97203), (0.00393, -179.98788));
    assert_visits(RING, track, &expected);
    let expected = [
        (Some(0.111438249), Some(0.335283819)),
        (Some(0.553489589), Some(0.777335158)),
    ];
    let track = ((-0.00315, -179.9742), (0.00785, 179.94577));
    assert_visits(RING, track, &expected);
    let expected = [(None, Some(0.62965087)), (Some(0.964472845), None)];
    let track = ((50.99217, 6.92987), (51.00135, 6.9963));
    assert_visits(NARROW_KEYHOLE, track, &expected);
}

/// Returns the position at `x` meters to the east and `y` meters to the north of the center.
fn offset(zone: SectorZone, x: f64, y: f64) -> LatLon {
    let (bearing, distance) = (x.atan2(y), x.hypot(y));
    zone.center
        .destination(Angle::from_radians(bearing), Length::from_meters(distance))
}

#[test]
fn a_track_visits_a_zone_that_it_only_grazes() {
    let track = |y| CYLINDER.visits(offset(CYLINDER, -800., y), offset(CYLINDER, 700., y));
    assert_eq!(track(499.999).len(), 1);
    assert_eq!(track(500.001), []);
}

#[test]
fn a_track_that_a_sphere_puts_outside_can_enter() {
    // North of the equator, a sphere is up to 0.56 % longer than the ellipsoid. It puts the end of this
    // track 500.8 m from the center.
    let zone = SectorZone {
        center: LatLon::from_degrees(0., 0.),
        ..CYLINDER
    };
    let visits = zone.visits(offset(zone, 0., 1000.), offset(zone, 0., 498.));
    assert_eq!(visits.len(), 1);
}

#[test]
fn sides_on_the_same_line_do_not_split_a_visit() {
    // The left side of the outer sector is the extension of the right side of the inner sector.
    let zone = SectorZone {
        outer_half_angle: Angle::from_degrees(135.),
        inner_half_angle: Angle::from_degrees(45.),
        ..NARROW_KEYHOLE
    };
    let inside = offset(zone, -300., 300.);
    assert!(zone.contains(inside));
    for step in 0..1000 {
        let outside = offset(zone, 500., f64::from(step));
        let visits = zone.visits(inside, outside);
        assert_eq!(visits.len(), 1, "{visits:?}");
    }
}

#[test]
fn a_position_on_the_limit_is_the_same_for_the_tracks_before_and_after_it() {
    let radius = Length::from_meters(500.);
    for degrees in 0..360 {
        let bearing = Angle::from_degrees(f64::from(degrees));
        let limit = CYLINDER.center.destination(bearing, radius);
        let is_inside = CYLINDER.contains(limit);
        for other in [offset(CYLINDER, 900., -300.), offset(CYLINDER, 90., -30.)] {
            let arrival = CYLINDER.visits(other, limit);
            let departure = CYLINDER.visits(limit, other);
            assert_le!(arrival.len(), 1);
            assert_le!(departure.len(), 1);
            assert_eq!(arrival.iter().any(|visit| visit.exit.is_none()), is_inside);
            assert_eq!(
                departure.iter().any(|visit| visit.entry.is_none()),
                is_inside
            );
        }
    }
}

#[test]
fn a_rounding_error_at_the_end_of_a_track_does_not_split_a_visit() {
    // The second position is on the limit, and the calculated crossing is just before it.
    let zone = SectorZone {
        center: LatLon::from_degrees(-10.104572787803455, -74.79017343952253),
        outer_radius: Some(Length::from_kilometers(10.)),
        ..CYLINDER
    };
    let inside = LatLon::from_degrees(-10.145521672526794, -74.82595399945906);
    let limit = LatLon::from_degrees(-10.193127401017662, -74.80855894221503);
    assert_eq!(zone.visits(inside, limit).len(), 1);
    assert_eq!(zone.visits(limit, inside).len(), 1);
}

#[test]
fn the_center_is_inside_unless_the_zone_has_a_hole() {
    for zone in [CYLINDER, KEYHOLE, OPEN_KEYHOLE, SECTOR, NARROW_KEYHOLE] {
        assert!(zone.contains(zone.center), "{zone:?}");
    }
    assert!(!RING.contains(RING.center));
}

#[test]
fn a_stationary_glider_visits_only_a_zone_that_it_is_in() {
    let visit = ZoneVisit {
        entry: None,
        exit: None,
    };
    let inside = offset(CYLINDER, 100., 100.);
    assert_eq!(CYLINDER.visits(inside, inside), [visit]);
    let outside = offset(CYLINDER, 400., 400.);
    assert_eq!(CYLINDER.visits(outside, outside), []);
}

/// The angle from the axis in degrees and the distance from the center in kilometers.
type PolarPlace = (f64, f64);

/// Positions outside of a zone with the nearest place in it.
const NEAREST_PLACES: [(SectorZone, PolarPlace, PolarPlace); 13] = [
    (CYLINDER, (70., 2.), (70., 0.5)),
    (KEYHOLE, (10., 12.), (10., 10.)),
    // Beside the outer sector, at a right angle to its side
    (KEYHOLE, (75., 4.), (45., 3.464_101_615)),
    (KEYHOLE, (-75., 4.), (-45., 3.464_101_615)),
    (KEYHOLE, (50., 15.), (45., 10.)),
    (KEYHOLE, (180., 3.), (180., 0.5)),
    (OPEN_KEYHOLE, (75., 300.), (45., 259.807_621_1)),
    (SECTOR, (180., 3.), (0., 0.)),
    (RING, (30., 0.4), (30., 1.)),
    (RING, (-120., 5.), (-120., 3.)),
    // The inner sector is nearer than the outer one, and the other way round
    (NARROW_KEYHOLE, (60., 1.2), (30., 1.039_230_485)),
    (NARROW_KEYHOLE, (60., 1.9), (60., 2.)),
    (NARROW_KEYHOLE, (120., 4.), (90., 3.464_101_615)),
];

#[test]
fn the_nearest_place_is_on_the_edge_of_the_zone() {
    for (zone, position, expected) in NEAREST_PLACES {
        let [position, expected] = [position, expected].map(|(angle, kilometers)| {
            let bearing = zone.axis + Angle::from_degrees(angle);
            zone.center
                .destination(bearing, Length::from_kilometers(kilometers))
        });
        assert!(!zone.contains(position), "{zone:?} {position:?}");
        let error = zone.nearest_place(position).distance(expected);
        assert_le!(error, Length::from_meters(0.001), "{zone:?} {position:?}");
    }
}

#[test]
fn a_position_in_the_zone_is_its_own_nearest_place() {
    for (zone, (latitude, longitude), inside) in POSITIONS {
        let position = LatLon::from_degrees(latitude, longitude);
        let nearest = zone.nearest_place(position);
        if inside {
            assert_eq!(nearest, position, "{zone:?}");
        } else {
            assert_ne!(nearest, position, "{zone:?}");
        }
    }
}

#[test]
fn the_edges_go_around_each_part_of_the_zone() {
    let radius = |zone: &SectorZone| zone.outer_radius.unwrap_or_default().as_meters();
    // The number of places on each edge
    for (zone, expected) in [
        (CYLINDER, vec![72]),
        (KEYHOLE, vec![72, 18 + 12 + 18 + 12]),
        (OPEN_KEYHOLE, vec![]),
        (SECTOR, vec![18 + 12 + 12]),
        (RING, vec![72, 72]),
    ] {
        let edges = zone.edges();
        assert_eq!(edges.iter().map(Vec::len).collect::<Vec<_>>(), expected);
        for edge in edges {
            let following = edge.iter().cycle().skip(1);
            for (place, following) in edge.iter().zip(following) {
                let deviation = place.distance(zone.nearest_place(*place)).as_meters();
                assert_abs_diff_eq!(deviation, 0., epsilon = 1e-3);
                assert_le!(place.distance(*following).as_meters(), radius(&zone) * 0.09);
            }
        }
    }
}

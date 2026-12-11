//! Measures the spatial queries of `AirspaceDataset` on the airspaces of a
//! regional competition.

use criterion::{BenchmarkId, Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use updraft_airspace::{Airspace, AirspaceDataset};
use updraft_geo::LatLon;
use updraft_units::Length;

const EUREGIOCUP_2026: &[u8] = include_bytes!("../../../testdata/airspace/euregiocup_2026.txt");

/// The position with the most airspaces within 20 km on a grid over the
/// dataset.
const POSITION: LatLon = LatLon::from_degrees(49.48, 11.66);

/// The radii of the measured queries. The largest radius includes every
/// airspace of the dataset.
const RADII_KILOMETERS: [f64; 4] = [0., 20., 50., 2000.];

fn any(_: &Airspace) -> bool {
    true
}

fn bench_queries(c: &mut Criterion) {
    let dataset = AirspaceDataset::from_openair(EUREGIOCUP_2026).expect("a valid OpenAir fixture");
    let mut group = c.benchmark_group("queries");

    group.bench_function("containing", |b| {
        b.iter(|| dataset.containing(black_box(POSITION), any).count());
    });
    for kilometers in RADII_KILOMETERS {
        let radius = Length::from_kilometers(kilometers);
        let id = format!("{kilometers} km");
        group.bench_with_input(BenchmarkId::new("within", &id), &radius, |b, &radius| {
            b.iter(|| dataset.within(black_box(POSITION), radius, any).count());
        });
        group.bench_with_input(
            BenchmarkId::new("boundary_distances", &id),
            &radius,
            |b, &radius| {
                b.iter(|| {
                    dataset
                        .boundary_distances(black_box(POSITION), radius, any)
                        .count()
                });
            },
        );
    }

    group.finish();
}

criterion_group!(benches, bench_queries);
criterion_main!(benches);

use super::tiles::Tile;
use std::collections::BTreeMap;
use time::{Duration, OffsetDateTime};

/// The time between two images that the pilot can select.
pub const IMAGE_INTERVAL: Duration = Duration::minutes(10);
/// The app deletes images that are older than this.
const MAX_AGE: Duration = Duration::hours(3);
/// The number of past images that the pilot can select. They cover 2 hours.
const PAST_IMAGES: i32 = 12;

/// Returns the times of the past images that the pilot can select, the newest one first.
///
/// These are the 12 images before the image of the time `newest` at full 10 minutes, without the
/// images that the app deletes because of their age.
pub fn past_times(
    newest: OffsetDateTime,
    now: OffsetDateTime,
) -> impl DoubleEndedIterator<Item = OffsetDateTime> {
    let interval = IMAGE_INTERVAL.whole_seconds();
    let since_past = (newest.unix_timestamp() - 1).rem_euclid(interval) + 1;
    let last = newest - Duration::seconds(since_past);
    let times = (0..PAST_IMAGES).map(move |index| last - IMAGE_INTERVAL * index);
    times.filter(move |time| now - *time <= MAX_AGE)
}

/// One tile of the image of one time.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ImageTile {
    pub time: OffsetDateTime,
    pub tile: Tile,
}

/// The data of a tile with its media type: an encoded image, or the cells of a block with rain.
#[derive(Clone, Debug)]
pub struct TileImage {
    pub media_type: String,
    pub bytes: Vec<u8>,
}

/// The areas that need tiles, each from its center outward.
#[derive(Clone, Debug, Default)]
pub struct WantedTiles {
    pub ownship: Vec<Tile>,
    pub visible: Vec<Tile>,
}

/// A change of the images that the app must store.
#[derive(Debug)]
pub enum Change {
    Tile(ImageTile, TileImage),
    /// The image of this time is complete.
    Complete(OffsetDateTime),
    /// The image of this time and all its tiles are deleted.
    Delete(OffsetDateTime),
}

/// All loaded tiles with the same time.
#[derive(Debug, Default)]
struct Image {
    tiles: BTreeMap<Tile, TileImage>,
    /// Whether the image had all tiles around the ownship at any time.
    ///
    /// The tiles around the ownship change in flight, but a complete image stays complete.
    complete: bool,
}

impl Image {
    /// Returns whether the image has all `tiles`, and `false` without any tiles.
    fn covers(&self, tiles: &[Tile]) -> bool {
        !tiles.is_empty() && tiles.iter().all(|tile| self.tiles.contains_key(tile))
    }
}

/// The loaded images of a layer, and the one that the weather view shows.
#[derive(Debug, Default)]
pub struct LayerImages {
    images: BTreeMap<OffsetDateTime, Image>,
    shown: Option<OffsetDateTime>,
    changes: Vec<Change>,
}

impl LayerImages {
    /// Creates the images from stored tiles and the times of the complete images.
    pub fn from_stored(
        tiles: impl IntoIterator<Item = (ImageTile, TileImage)>,
        complete: impl IntoIterator<Item = OffsetDateTime>,
    ) -> Self {
        let mut images = BTreeMap::<_, Image>::new();
        for (ImageTile { time, tile }, image) in tiles {
            images.entry(time).or_default().tiles.insert(tile, image);
        }
        for time in complete {
            images.entry(time).or_default().complete = true;
        }
        Self {
            images,
            ..Self::default()
        }
    }

    /// The time of the shown image.
    pub fn shown(&self) -> Option<OffsetDateTime> {
        self.shown
    }

    /// The time of the newest image with a loaded tile.
    pub fn newest(&self) -> Option<OffsetDateTime> {
        self.images.keys().next_back().copied()
    }

    /// The loaded tiles of the image of this time.
    pub fn tiles(&self, time: OffsetDateTime) -> impl Iterator<Item = Tile> {
        let image = self.images.get(&time).into_iter();
        image.flat_map(|image| image.tiles.keys().copied())
    }

    pub fn get(&self, ImageTile { time, tile }: ImageTile) -> Option<&TileImage> {
        self.images.get(&time)?.tiles.get(&tile)
    }

    pub fn insert(&mut self, tile: ImageTile, image: TileImage) {
        self.changes.push(Change::Tile(tile, image.clone()));
        let ImageTile { time, tile } = tile;
        let tiles = &mut self.images.entry(time).or_default().tiles;
        tiles.insert(tile, image);
    }

    /// Returns the changes since the previous call, in order.
    pub fn take_changes(&mut self) -> Vec<Change> {
        std::mem::take(&mut self.changes)
    }

    /// Shows the newest image when it fills the visible map, and deletes old images.
    ///
    /// Without a shown image, this shows the newest complete image. An incomplete image is better
    /// than no image. While the weather view is closed, a newer complete image also replaces the
    /// shown one, so that the view opens with it.
    ///
    /// The shown image, the newest complete image, and the image of the time `newest` stay at any
    /// age. The app would otherwise load a deleted `newest` image again.
    pub fn update(
        &mut self,
        newest: Option<OffsetDateTime>,
        wanted: &WantedTiles,
        now: OffsetDateTime,
    ) {
        for (time, image) in &mut self.images {
            if !image.complete && image.covers(&wanted.ownship) {
                image.complete = true;
                self.changes.push(Change::Complete(*time));
            }
        }
        let mut newest_first = self.images.iter().rev();
        let newest_complete = newest_first.find(|(_, image)| image.complete);
        let newest_complete = newest_complete.map(|(time, _)| *time);

        let fills_the_map = newest
            .and_then(|time| self.images.get(&time))
            .is_some_and(|image| image.covers(&wanted.visible));
        if fills_the_map {
            self.shown = newest;
        } else if self.shown.is_none() {
            self.shown = newest_complete.or(self.newest());
        } else if wanted.visible.is_empty() {
            self.shown = self.shown.max(newest_complete);
        }

        let kept = [newest, self.shown, newest_complete];
        let old = self.images.extract_if(.., |time, _| {
            now - *time > MAX_AGE && !kept.contains(&Some(*time))
        });
        self.changes
            .extend(old.map(|(time, _)| Change::Delete(time)));
    }

    /// Returns the time of each image, and whether the image is complete.
    #[cfg(test)]
    pub fn times(&self) -> Vec<(OffsetDateTime, bool)> {
        let images = self.images.iter();
        images
            .map(|(time, image)| (*time, image.complete))
            .collect()
    }

    /// Returns the missing tiles in the order in which the app loads them.
    ///
    /// The missing tiles of the shown image are last, because the newest image replaces it as soon
    /// as it fills the visible map. Without a shown image, the image before the newest one follows,
    /// for the case that the server does not deliver the newest one.
    pub fn missing(&self, newest: OffsetDateTime, wanted: &WantedTiles) -> Vec<ImageTile> {
        let fallback = self.shown.unwrap_or(newest - IMAGE_INTERVAL);
        let newest_tiles = wanted.ownship.iter().chain(&wanted.visible);
        let newest_tiles = newest_tiles.map(|tile| (newest, *tile));
        let fallback_tiles = wanted.visible.iter().map(|tile| (fallback, *tile));
        let mut missing: Vec<ImageTile> = Vec::new();
        for (time, tile) in newest_tiles.chain(fallback_tiles) {
            let tile = ImageTile { time, tile };
            if self.get(tile).is_none() && !missing.contains(&tile) {
                missing.push(tile);
            }
        }
        missing
    }

    /// Returns the missing `tiles` of the image of this time, in the same order.
    pub fn missing_at(
        &self,
        time: OffsetDateTime,
        tiles: &[Tile],
    ) -> impl Iterator<Item = ImageTile> {
        let tiles = tiles.iter().map(move |&tile| ImageTile { time, tile });
        tiles.filter(|tile| self.get(*tile).is_none())
    }

    /// Returns the missing `tiles` of the images before `newest`, the newest image first.
    pub fn missing_past(
        &self,
        newest: OffsetDateTime,
        tiles: &[Tile],
        now: OffsetDateTime,
    ) -> Vec<ImageTile> {
        let past = past_times(newest, now);
        past.flat_map(|time| self.missing_at(time, tiles)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::assert_some_eq;
    use std::assert_matches;
    use time::macros::datetime;

    const OLD: OffsetDateTime = datetime!(2026-12-19 12:00 UTC);
    const NEW: OffsetDateTime = datetime!(2026-12-19 12:10 UTC);
    const NOW: OffsetDateTime = datetime!(2026-12-19 12:30 UTC);
    const NEAR: Tile = Tile {
        zoom: 7,
        x: 67,
        y: 43,
    };
    const VISIBLE: Tile = Tile {
        zoom: 7,
        x: 68,
        y: 43,
    };

    fn insert(images: &mut LayerImages, time: OffsetDateTime, tile: Tile) {
        let image = TileImage {
            media_type: "image/jpeg".into(),
            bytes: vec![1],
        };
        images.insert(ImageTile { time, tile }, image);
    }

    fn wanted() -> WantedTiles {
        WantedTiles {
            ownship: vec![NEAR],
            visible: vec![NEAR, VISIBLE],
        }
    }

    #[test]
    fn keeps_the_shown_image_until_the_newest_one_fills_the_map() {
        let mut images = LayerImages::default();
        insert(&mut images, OLD, NEAR);
        images.update(Some(OLD), &wanted(), NOW);
        assert_some_eq!(images.shown(), OLD);

        insert(&mut images, NEW, NEAR);
        images.update(Some(NEW), &wanted(), NOW);
        assert_some_eq!(images.shown(), OLD);
        assert!(images.tiles(OLD).eq([NEAR]));

        insert(&mut images, NEW, VISIBLE);
        images.update(Some(NEW), &wanted(), NOW);
        assert_some_eq!(images.shown(), NEW);
    }

    #[test]
    fn a_closed_view_changes_to_a_newer_complete_image() {
        let closed = WantedTiles {
            ownship: vec![NEAR],
            visible: vec![],
        };
        let mut images = LayerImages::default();
        insert(&mut images, OLD, VISIBLE);
        images.update(Some(OLD), &closed, NOW);
        assert_some_eq!(images.shown(), OLD);

        insert(&mut images, NEW, VISIBLE);
        images.update(Some(NEW), &closed, NOW);
        assert_some_eq!(images.shown(), OLD);

        insert(&mut images, NEW, NEAR);
        images.update(Some(NEW), &closed, NOW);
        assert_some_eq!(images.shown(), NEW);
    }

    #[test]
    fn a_closed_view_does_not_return_to_an_older_complete_image() {
        let mut images = stored(&[OLD], &[OLD]);
        insert(&mut images, NEW, VISIBLE);
        let open = WantedTiles {
            ownship: vec![],
            visible: vec![VISIBLE],
        };
        images.update(Some(NEW), &open, NOW);
        images.update(Some(NEW), &WantedTiles::default(), NOW);
        assert_some_eq!(images.shown(), NEW);
    }

    #[test]
    fn a_complete_image_stays_complete_when_the_ownship_moves() {
        let mut images = LayerImages::default();
        insert(&mut images, NEW, NEAR);
        images.update(Some(NEW), &wanted(), NOW);
        let moved = WantedTiles {
            ownship: vec![NEAR, VISIBLE],
            visible: vec![],
        };
        images.update(Some(NEW), &moved, NOW);
        assert_eq!(images.times(), [(NEW, true)]);
        let changes = images.take_changes();
        assert_matches!(changes[..], [Change::Tile(..), Change::Complete(time)] if time == NEW);
    }

    #[test]
    fn an_image_is_not_complete_without_a_position() {
        let mut images = LayerImages::default();
        insert(&mut images, NEW, NEAR);
        let wanted = WantedTiles {
            ownship: vec![],
            visible: vec![NEAR],
        };
        images.update(Some(NEW), &wanted, NOW);
        assert_eq!(images.times(), [(NEW, false)]);
    }

    /// Returns images with one tile each.
    fn stored(times: &[OffsetDateTime], complete: &[OffsetDateTime]) -> LayerImages {
        let mut images = LayerImages::default();
        for time in times {
            insert(&mut images, *time, NEAR);
        }
        let tiles = images
            .take_changes()
            .into_iter()
            .filter_map(|change| match change {
                Change::Tile(tile, image) => Some((tile, image)),
                _ => None,
            });
        LayerImages::from_stored(tiles, complete.iter().copied())
    }

    #[test]
    fn deletes_images_older_than_3_hours_except_the_newest_complete_one() {
        let times = [0, 10, 20, 30].map(|minutes| OLD + Duration::minutes(minutes));
        let mut images = stored(&times, &times[..2]);

        // The third image is exactly 3 hours old.
        images.update(None, &WantedTiles::default(), times[2] + MAX_AGE);
        let kept = [(times[1], true), (times[2], false), (times[3], false)];
        assert_eq!(images.times(), kept);
        let changes = images.take_changes();
        assert_matches!(changes[..], [Change::Delete(time)] if time == times[0]);

        images.update(None, &WantedTiles::default(), times[3] + Duration::days(1));
        assert_eq!(images.times(), [(times[1], true)]);
    }

    /// The app would otherwise load the newest image again and again.
    #[test]
    fn keeps_the_shown_and_the_newest_image_at_any_age() {
        let mut images = stored(&[OLD], &[]);
        let wanted = WantedTiles {
            ownship: vec![NEAR, VISIBLE],
            visible: vec![NEAR, VISIBLE],
        };
        images.update(Some(NEW), &wanted, NOW + Duration::days(1));
        insert(&mut images, NEW, VISIBLE);
        images.update(Some(NEW), &wanted, NOW + Duration::days(1));
        assert_some_eq!(images.shown(), OLD);
        assert_eq!(images.times(), [(OLD, false), (NEW, false)]);
    }

    #[test]
    fn starts_with_the_newest_complete_image() {
        let times = [OLD, NEW];
        for (complete, expected) in [(&times[..1], OLD), (&[], NEW)] {
            let mut images = stored(&times, complete);
            images.update(None, &WantedTiles::default(), NOW);
            assert_some_eq!(images.shown(), expected);
        }
    }

    /// The images of all layers must have the same times.
    #[test]
    fn past_images_have_full_10_minutes() {
        for newest in [NEW + Duration::minutes(5), NEW + IMAGE_INTERVAL] {
            let times: Vec<_> = past_times(newest, newest).collect();
            assert_eq!(times.len(), 12);
            assert_eq!(times[0], NEW);
            assert_eq!(times[11], NEW - IMAGE_INTERVAL * 11);
        }
    }

    #[test]
    fn loads_12_past_images_up_to_an_age_of_3_hours() {
        let mut images = LayerImages::default();
        insert(&mut images, OLD, NEAR);
        let missing = |now| -> Vec<_> {
            let missing = images.missing_past(NEW, &[NEAR, VISIBLE], now).into_iter();
            missing.map(|tile| (tile.time, tile.tile)).collect()
        };
        let before = OLD - IMAGE_INTERVAL;
        let expected = [(OLD, VISIBLE), (before, NEAR), (before, VISIBLE)];
        assert_eq!(missing(before + MAX_AGE), expected);
        assert_eq!(missing(NEW + MAX_AGE), []);
        assert_eq!(missing(NOW).len(), 12 * 2 - 1);
    }

    #[test]
    fn loads_the_newest_image_first_and_then_gaps_of_the_shown_one() {
        let mut images = LayerImages::default();
        let order = |images: &LayerImages| -> Vec<_> {
            let missing = images.missing(NEW, &wanted()).into_iter();
            missing.map(|tile| (tile.time, tile.tile)).collect()
        };
        let empty = [(NEW, NEAR), (NEW, VISIBLE), (OLD, NEAR), (OLD, VISIBLE)];
        assert_eq!(order(&images), empty);

        insert(&mut images, OLD, NEAR);
        images.update(Some(OLD), &wanted(), NOW);
        let gaps = [(NEW, NEAR), (NEW, VISIBLE), (OLD, VISIBLE)];
        assert_eq!(order(&images), gaps);

        insert(&mut images, NEW, NEAR);
        insert(&mut images, NEW, VISIBLE);
        images.update(Some(NEW), &wanted(), NOW);
        assert_eq!(order(&images), []);
    }
}

use super::tiles::Tile;
use std::collections::BTreeMap;
use time::{Duration, OffsetDateTime};

/// The time between two satellite images.
pub const IMAGE_INTERVAL: Duration = Duration::minutes(10);

/// One tile of the satellite image of one time.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ImageTile {
    pub time: OffsetDateTime,
    pub tile: Tile,
}

/// The encoded image of a tile with its media type.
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

/// The loaded satellite images, and the one that the weather view shows.
///
/// An image consists of all tiles with the same time.
#[derive(Debug, Default)]
pub struct SatelliteImages {
    images: BTreeMap<OffsetDateTime, BTreeMap<Tile, TileImage>>,
    shown: Option<OffsetDateTime>,
}

impl SatelliteImages {
    /// The time of the shown image.
    pub fn shown(&self) -> Option<OffsetDateTime> {
        self.shown
    }

    /// The loaded tiles of the shown image.
    pub fn shown_tiles(&self) -> Vec<Tile> {
        let image = self.shown.and_then(|time| self.images.get(&time));
        image
            .into_iter()
            .flat_map(|tiles| tiles.keys().copied())
            .collect()
    }

    pub fn get(&self, ImageTile { time, tile }: ImageTile) -> Option<&TileImage> {
        self.images.get(&time)?.get(&tile)
    }

    pub fn insert(&mut self, ImageTile { time, tile }: ImageTile, image: TileImage) {
        self.images.entry(time).or_default().insert(tile, image);
    }

    /// Shows the newest image when it fills the visible map, and deletes the images that are no
    /// longer necessary.
    ///
    /// Without a shown image, an incomplete image is better than no image.
    pub fn update_shown(&mut self, newest: Option<OffsetDateTime>, visible: &[Tile]) {
        let complete = newest
            .and_then(|time| self.images.get(&time))
            .is_some_and(|image| {
                !visible.is_empty() && visible.iter().all(|tile| image.contains_key(tile))
            });
        if complete {
            self.shown = newest;
        } else if self.shown.is_none() {
            self.shown = self.images.keys().next_back().copied();
        }
        self.images
            .retain(|time, _| Some(*time) == newest || Some(*time) == self.shown);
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
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::{assert_none, assert_some, assert_some_eq};
    use time::macros::datetime;

    const OLD: OffsetDateTime = datetime!(2026-12-19 12:00 UTC);
    const NEW: OffsetDateTime = datetime!(2026-12-19 12:10 UTC);
    const NEAR: Tile = Tile { x: 67, y: 43 };
    const VISIBLE: Tile = Tile { x: 68, y: 43 };

    fn insert(images: &mut SatelliteImages, time: OffsetDateTime, tile: Tile) {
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
        let mut images = SatelliteImages::default();
        insert(&mut images, OLD, NEAR);
        images.update_shown(Some(OLD), &wanted().visible);
        assert_some_eq!(images.shown(), OLD);

        insert(&mut images, NEW, NEAR);
        images.update_shown(Some(NEW), &wanted().visible);
        assert_some_eq!(images.shown(), OLD);
        assert_eq!(images.shown_tiles(), [NEAR]);

        insert(&mut images, NEW, VISIBLE);
        images.update_shown(Some(NEW), &wanted().visible);
        assert_some_eq!(images.shown(), NEW);
        let old = ImageTile {
            time: OLD,
            tile: NEAR,
        };
        assert_none!(images.get(old));
    }

    #[test]
    fn a_closed_view_keeps_the_shown_image() {
        let mut images = SatelliteImages::default();
        insert(&mut images, OLD, NEAR);
        images.update_shown(Some(OLD), &[]);
        insert(&mut images, NEW, NEAR);
        images.update_shown(Some(NEW), &[]);
        assert_some_eq!(images.shown(), OLD);
        assert_some!(images.get(ImageTile {
            time: NEW,
            tile: NEAR
        }));
    }

    #[test]
    fn loads_the_newest_image_first_and_then_gaps_of_the_shown_one() {
        let mut images = SatelliteImages::default();
        let order = |images: &SatelliteImages| -> Vec<_> {
            let missing = images.missing(NEW, &wanted()).into_iter();
            missing.map(|tile| (tile.time, tile.tile)).collect()
        };
        let empty = [(NEW, NEAR), (NEW, VISIBLE), (OLD, NEAR), (OLD, VISIBLE)];
        assert_eq!(order(&images), empty);

        insert(&mut images, OLD, NEAR);
        images.update_shown(Some(OLD), &wanted().visible);
        let gaps = [(NEW, NEAR), (NEW, VISIBLE), (OLD, VISIBLE)];
        assert_eq!(order(&images), gaps);

        insert(&mut images, NEW, NEAR);
        insert(&mut images, NEW, VISIBLE);
        images.update_shown(Some(NEW), &wanted().visible);
        assert_eq!(order(&images), []);
    }
}

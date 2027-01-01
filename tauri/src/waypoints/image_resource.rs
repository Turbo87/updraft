//! Serves the images of the waypoints from the stored CUPX files.

use super::commands::WaypointCommandState;
use crate::modes::Modes;
use crate::trail_resource::{empty_response, query_value};
use image::codecs::{jpeg::JpegEncoder, png::PngEncoder};
use image::{DynamicImage, ImageDecoder, ImageEncoder, ImageFormat, ImageReader};
use std::io::Cursor;
use std::num::NonZeroU32;
use std::sync::Arc;
use tauri::http::{Response, StatusCode, header};
use tauri::{AppHandle, Manager};
use updraft_core::{GetWaypointSnapshot, WaypointSnapshot, WaypointSource};

const JPEG_QUALITY: u8 = 85;

/// Serves a JPEG or PNG image of a waypoint.
///
/// `path` is `<waypoint ID>/<index>`, with the ID from
/// [`waypoint_feature()`](super::resource::waypoint_feature). `index` is the position in the images
/// of the waypoint, counted from 0.
///
/// The query value `size` is the largest permitted width and height in pixels. A larger image is
/// scaled down. Without a query, the response has the original image.
///
/// The response has the status 404 for an unknown image or an ID from another catalog generation, and
/// the status 500 for an image that cannot be read, decoded, or scaled.
pub async fn waypoint_image_response<R: tauri::Runtime>(
    app: AppHandle<R>,
    path: String,
    query: Option<String>,
) -> Response<Vec<u8>> {
    let size = query.map(|query| query_value(&query, "size"));
    let (Some(key), None | Some(Some(_))) = (ImageKey::parse(&path), size) else {
        return empty_response(StatusCode::BAD_REQUEST);
    };
    let handle = app.state::<Arc<Modes>>().normal().clone();
    let snapshot = match handle.send(GetWaypointSnapshot).await {
        Ok(snapshot) => snapshot,
        Err(error) => {
            tracing::warn!(%error, "Could not serve a waypoint image because the driver stopped");
            return empty_response(StatusCode::SERVICE_UNAVAILABLE);
        }
    };
    let Some((source_name, image_name)) = key.find(&snapshot) else {
        return empty_response(StatusCode::NOT_FOUND);
    };

    let state = app.state::<WaypointCommandState>();
    let process = move |bytes| fit_image(bytes, size.flatten());
    match state.process_image(source_name, image_name, process).await {
        Ok((bytes, format)) => Response::builder()
            .header(header::CONTENT_TYPE, format.to_mime_type())
            .header(header::CACHE_CONTROL, "no-store")
            .body(bytes)
            .expect("the fixed image response should be valid"),
        Err(error) => {
            tracing::warn!(%error, "Could not serve a waypoint image");
            empty_response(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

struct ImageKey {
    generation: u64,
    source_index: usize,
    waypoint_index: usize,
    image_index: usize,
}

impl ImageKey {
    fn parse(path: &str) -> Option<Self> {
        let (id, image_index) = path.split_once('/')?;
        let mut parts = id.split(':');
        let key = Self {
            generation: parts.next()?.parse().ok()?,
            source_index: parts.next()?.parse().ok()?,
            waypoint_index: parts.next()?.parse().ok()?,
            image_index: image_index.parse().ok()?,
        };
        parts.next().is_none().then_some(key)
    }

    /// Returns the names of the source and the image.
    fn find(&self, snapshot: &WaypointSnapshot) -> Option<(String, String)> {
        if self.generation != snapshot.generation {
            return None;
        }
        let (name, source) = snapshot.catalog.sources.iter().nth(self.source_index)?;
        let WaypointSource::Active(dataset) = source else {
            return None;
        };
        let waypoint = dataset.waypoints().get(self.waypoint_index)?;
        let image = waypoint.images.get(self.image_index)?;
        Some((name.clone(), image.clone()))
    }
}

/// Returns an image that is at most `size` pixels wide and high, and its format.
///
/// The format comes from the content, because some PNG images have the file name of a JPEG image. An
/// image that is small enough keeps its original bytes, and can thus be damaged. A scaled image keeps
/// the format and the color profile, and has the rotation from the EXIF data applied.
fn fit_image(bytes: Vec<u8>, size: Option<NonZeroU32>) -> anyhow::Result<(Vec<u8>, ImageFormat)> {
    let format = image::guess_format(&bytes)?;
    if !matches!(format, ImageFormat::Jpeg | ImageFormat::Png) {
        anyhow::bail!("The image format {format:?} is not supported");
    }
    let Some(size) = size.map(NonZeroU32::get) else {
        return Ok((bytes, format));
    };
    let mut decoder = ImageReader::with_format(Cursor::new(&bytes), format).into_decoder()?;
    let (width, height) = decoder.dimensions();
    if width.max(height) <= size {
        drop(decoder);
        return Ok((bytes, format));
    }
    let orientation = decoder.orientation()?;
    let color_profile = decoder.icc_profile()?;

    // `resize()` has more filters, but it needs more than twice the memory.
    let mut image = DynamicImage::from_decoder(decoder)?.thumbnail(size, size);
    image.apply_orientation(orientation);

    let mut output = Vec::new();
    if format == ImageFormat::Png {
        encode(&image, PngEncoder::new(&mut output), color_profile)?;
    } else {
        let encoder = JpegEncoder::new_with_quality(&mut output, JPEG_QUALITY);
        encode(&image, encoder, color_profile)?;
    }
    Ok((output, format))
}

fn encode(
    image: &DynamicImage,
    mut encoder: impl ImageEncoder,
    color_profile: Option<Vec<u8>>,
) -> anyhow::Result<()> {
    if let Some(color_profile) = color_profile {
        encoder.set_icc_profile(color_profile)?;
    }
    Ok(image.write_with_encoder(encoder)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::driver::DriverHandle;
    use crate::terrain::Terrain;
    use crate::test_support::{modes, spawn_driver};
    use crate::waypoints::storage::WaypointStorage;
    use claims::{assert_ok, assert_some_eq};
    use image::metadata::Orientation;
    use seeyou_cupx::{CupxWriter, cup::CupFile};
    use tauri::test::MockRuntime;
    use updraft_core::{AirspaceState, ReplaceWaypointCatalog, SettingsSnapshot};

    /// The EXIF data of an image that the viewer must rotate by 90 degrees clockwise.
    const ROTATED: &[u8] = b"MM\0\x2a\0\0\0\x08\0\x01\x01\x12\0\x03\0\0\0\x01\0\x06\0\0\0\0\0\0";
    const COLOR_PROFILE: &[u8] = b"color profile";

    fn jpeg(width: u32, height: u32) -> Vec<u8> {
        let mut bytes = Vec::new();
        let mut encoder = JpegEncoder::new(&mut bytes);
        assert_ok!(encoder.set_exif_metadata(ROTATED.to_vec()));
        assert_ok!(encoder.set_icc_profile(COLOR_PROFILE.to_vec()));
        assert_ok!(DynamicImage::new_rgb8(width, height).write_with_encoder(encoder));
        bytes
    }

    fn png(width: u32, height: u32) -> Vec<u8> {
        let mut bytes = Vec::new();
        let image = DynamicImage::new_rgba8(width, height);
        assert_ok!(image.write_with_encoder(PngEncoder::new(&mut bytes)));
        bytes
    }

    struct TestApp {
        app: tauri::App<MockRuntime>,
        _directory: tempfile::TempDir,
    }

    impl TestApp {
        /// Stores a CUPX file with one waypoint that has all images. Its ID is `1:0:0`.
        async fn new(images: &[(&str, &[u8])]) -> Self {
            let names: Vec<_> = images.iter().map(|(name, _)| *name).collect();
            let cup = format!(
                "name,code,country,lat,lon,elev,style,rwdir,rwlen,freq,desc,userdata,pics\n\
                Field,,,5000.000N,00600.000E,100m,2,,,,,,{}\n",
                names.join(";")
            );
            let (cup, _) = assert_ok!(CupFile::from_reader(cup.as_bytes()));
            let mut writer = CupxWriter::new(&cup);
            for (name, bytes) in images {
                writer.add_picture(name, *bytes);
            }

            let directory = assert_ok!(tempfile::tempdir());
            let storage = WaypointStorage::new(directory.path().to_owned());
            let bytes = assert_ok!(writer.write_to_vec());
            assert_ok!(assert_ok!(storage.import("a.cupx", &bytes)));

            let driver = spawn_driver(
                SettingsSnapshot::default(),
                AirspaceState::none_at_startup(),
            );
            let catalog = ReplaceWaypointCatalog(Arc::new(assert_ok!(storage.load())));
            assert_ok!(driver.send(catalog).await);

            let app = tauri::test::mock_app();
            app.manage(modes(driver));
            let elevations = Terrain::default().waypoint_elevations();
            app.manage(WaypointCommandState::new(storage, elevations));
            Self {
                app,
                _directory: directory,
            }
        }

        async fn get(&self, path: &str, query: Option<&str>) -> Response<Vec<u8>> {
            let app = self.app.handle().clone();
            waypoint_image_response(app, path.to_owned(), query.map(str::to_owned)).await
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn serves_the_original_of_a_small_image_with_the_type_of_its_content() {
        let (jpeg, png) = (jpeg(40, 20), png(30, 30));
        let app = TestApp::new(&[("a.jpg", &jpeg), ("b.jpeg", &png)]).await;
        for query in [None, Some("size=40")] {
            let response = app.get("1:0:0/0", query).await;
            assert_eq!(response.status(), StatusCode::OK);
            assert_eq!(response.headers()[header::CONTENT_TYPE], "image/jpeg");
            assert_eq!(response.headers()[header::CACHE_CONTROL], "no-store");
            assert_eq!(*response.body(), jpeg);

            let response = app.get("1:0:0/1", query).await;
            assert_eq!(response.headers()[header::CONTENT_TYPE], "image/png");
            assert_eq!(*response.body(), png);
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn scales_a_large_image_down_to_the_size() {
        let (jpeg, png) = (jpeg(400, 200), png(300, 600));
        let app = TestApp::new(&[("a.jpg", &jpeg), ("b.png", &png)]).await;

        let response = app.get("1:0:0/0", Some("size=100")).await;
        assert_eq!(response.headers()[header::CONTENT_TYPE], "image/jpeg");
        let reader = ImageReader::with_format(Cursor::new(response.body()), ImageFormat::Jpeg);
        let mut decoder = assert_ok!(reader.into_decoder());
        // The rotation is applied, so the viewer must not rotate the image again.
        assert_eq!(decoder.dimensions(), (50, 100));
        assert_eq!(assert_ok!(decoder.orientation()), Orientation::NoTransforms);
        assert_some_eq!(assert_ok!(decoder.icc_profile()), COLOR_PROFILE);

        let response = app.get("1:0:0/1", Some("size=100")).await;
        assert_eq!(response.headers()[header::CONTENT_TYPE], "image/png");
        let image = assert_ok!(image::load_from_memory(response.body()));
        assert_eq!((image.width(), image.height()), (50, 100));
        assert!(image.color().has_alpha());
    }

    #[tokio::test(flavor = "multi_thread")]
    #[tracing_test::traced_test]
    async fn fails_for_an_image_that_cannot_be_shown() {
        let mut damaged = png(300, 600);
        damaged.truncate(60);
        let gif = b"GIF89a\x01\0\x01\0\0\0\0;";
        let images: [(&str, &[u8]); _] = [("a.jpg", b"text"), ("b.gif", gif), ("c.png", &damaged)];
        let app = TestApp::new(&images).await;
        for index in 0..images.len() {
            let path = format!("1:0:0/{index}");
            let response = app.get(&path, Some("size=100")).await;
            assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
        }
        assert!(logs_contain("Could not serve a waypoint image"));
        assert!(logs_contain("The image format Gif is not supported"));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn rejects_unknown_images_and_malformed_requests() {
        let app = TestApp::new(&[("a.jpg", &jpeg(40, 20))]).await;
        for path in ["0:0:0/0", "1:1:0/0", "1:0:1/0", "1:0:0/1"] {
            let status = app.get(path, None).await.status();
            assert_eq!(status, StatusCode::NOT_FOUND, "{path}");
        }
        for path in ["1:0:0", "1:0/0", "1:0:0:0/0", "1:0:0/a", "1:0:0/0/0"] {
            let status = app.get(path, None).await.status();
            assert_eq!(status, StatusCode::BAD_REQUEST, "{path}");
        }
        for query in ["", "size=", "size=0", "size=-1", "width=1"] {
            let status = app.get("1:0:0/0", Some(query)).await.status();
            assert_eq!(status, StatusCode::BAD_REQUEST, "{query}");
        }
    }

    #[tokio::test]
    #[tracing_test::traced_test]
    async fn stopped_driver_returns_a_resource_error() {
        let app = tauri::test::mock_app();
        app.manage(modes(DriverHandle::stopped()));
        let response = waypoint_image_response(app.handle().clone(), "1:0:0/0".into(), None).await;
        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
        assert!(logs_contain(
            "Could not serve a waypoint image because the driver stopped"
        ));
    }
}

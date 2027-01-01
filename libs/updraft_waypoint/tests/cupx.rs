use claims::{assert_err, assert_none, assert_ok, assert_some_eq};
use seeyou_cupx::{CupxWriter, cup::CupFile};
use std::io::Cursor;
use updraft_waypoint::{WaypointDataset, WaypointImportError, read_cupx_image};

const CUP: &str = "name,code,country,lat,lon,elev,style,rwdir,rwlen,freq,desc,userdata,pics\n\
    Field,,,5000.000N,00600.000E,100m,2,90,800m,123.500,Notes,,field.jpg\n";

/// Returns a CUPX file with one image and the waypoints of the CUP data.
fn cupx(cup: &str) -> Vec<u8> {
    let (cup, _) = assert_ok!(CupFile::from_reader(cup.as_bytes()));
    let mut writer = CupxWriter::new(&cup);
    writer.add_picture("field.jpg", &b"image"[..]);
    assert_ok!(writer.write_to_vec())
}

fn import(bytes: &[u8]) -> Result<WaypointDataset, WaypointImportError> {
    WaypointDataset::from_cupx(Cursor::new(bytes))
}

#[test]
fn imports_the_same_waypoints_and_warnings_as_from_a_cup_file() {
    let (mut cup, _) = assert_ok!(CupFile::from_reader(CUP.as_bytes()));
    let mut invalid = cup.waypoints[0].clone();
    invalid.longitude = 999.;
    cup.waypoints.push(invalid);
    let mut text = Vec::new();
    assert_ok!(cup.to_writer(&mut text));

    let dataset = assert_ok!(import(&assert_ok!(CupxWriter::new(&cup).write_to_vec())));
    assert_eq!(dataset.waypoints().len(), 1);
    assert_eq!(dataset.warnings().len(), 1);
    assert_some_eq!(dataset.warnings()[0].line, 3);
    assert_eq!(dataset, assert_ok!(WaypointDataset::from_cup(&text)));
}

#[test]
fn a_waypoint_has_only_the_images_in_the_file() {
    let names = "b.jpg;missing.jpg;FIELD.JPG";
    let (cup, _) = assert_ok!(CupFile::from_reader(
        CUP.replace("field.jpg", names).as_bytes()
    ));
    let mut writer = CupxWriter::new(&cup);
    writer.add_picture("field.jpg", &b"field"[..]);
    writer.add_picture("b.jpg", &b"b"[..]);
    writer.add_picture("unused.jpg", &b"unused"[..]);
    let bytes = assert_ok!(writer.write_to_vec());

    let dataset = assert_ok!(import(&bytes));
    let images = &dataset.waypoints()[0].images;
    assert_eq!(images, &["b.jpg", "FIELD.JPG"]);
    let read = |name: &str| read_cupx_image(Cursor::new(&bytes), name);
    assert_eq!(assert_ok!(read(&images[0])), b"b");
    assert_eq!(assert_ok!(read(&images[1])), b"field");
    assert_err!(read("missing.jpg"));
}

#[test]
fn a_file_without_an_image_archive_gives_no_warning() {
    let (cup, _) = assert_ok!(CupFile::from_reader(CUP.as_bytes()));
    let bytes = assert_ok!(CupxWriter::new(&cup).write_to_vec());
    // Without images, the writer adds an empty ZIP archive. Its end record has 22 bytes.
    let dataset = assert_ok!(import(&bytes[22..]));
    assert_eq!(dataset.waypoints().len(), 1);
    assert_eq!(dataset.warnings(), []);
}

#[test]
fn a_damaged_image_archive_gives_a_warning() {
    let mut bytes = cupx(CUP);
    let is_directory_entry = |it: &[u8]| it == b"PK\x01\x02";
    let index = bytes.windows(4).position(is_directory_entry).unwrap();
    bytes[index] = 0;

    let dataset = assert_ok!(import(&bytes));
    assert_eq!(dataset.waypoints().len(), 1);
    assert!(dataset.waypoints()[0].images.is_empty());
    let [warning] = dataset.warnings() else {
        panic!("one warning")
    };
    assert_none!(warning.line);
    assert!(
        warning
            .message
            .starts_with("The image archive is damaged: "),
        "{}",
        warning.message
    );
}

#[test]
fn rejects_invalid_files_and_files_without_waypoints() {
    std::assert_matches!(import(CUP.as_bytes()), Err(WaypointImportError::Cupx(_)));
    let header = CUP.lines().next().unwrap();
    std::assert_matches!(import(&cupx(header)), Err(WaypointImportError::Empty));
}

//! The geometry of a UVTT map: walls, doors and lights, in grid units.
//!
//! A UVTT file (Universal VTT, `.uvtt` / `.dd2vtt`) is JSON with the map
//! image inside it as base64. The parser reads only the geometry; serde
//! skips the image.

use serde::{Deserialize, Serialize};

/// A point in grid units (1.0 = one cell).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct GridPoint {
    pub x: f64,
    pub y: f64,
}

/// A door.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct UvttPortal {
    pub position: GridPoint,
    pub bounds: [GridPoint; 2],
    pub rotation: f64,
    pub closed: bool,
    pub freestanding: bool,
}

/// A light drawn into the map.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct UvttLight {
    pub position: GridPoint,
    /// Range in grid units.
    pub range: f64,
    pub intensity: f64,
    /// RRGGBBAA hex, as in the file.
    pub color: String,
    pub shadows: bool,
}

/// What blocks sight and light on a map.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MapGeometry {
    /// Pixels per grid cell in the served image (scaled when the image was
    /// resized).
    pub pixels_per_grid: f64,
    /// Grid columns and rows.
    pub columns: f64,
    pub rows: f64,
    /// Walls: each is a polyline.
    pub walls: Vec<Vec<GridPoint>>,
    pub portals: Vec<UvttPortal>,
    pub lights: Vec<UvttLight>,
    /// The map's ambient light (RRGGBBAA hex), if the file has one.
    pub ambient_light: Option<String>,
    pub baked_lighting: bool,
}

#[derive(Deserialize)]
struct RawFile {
    #[serde(default)]
    resolution: Option<RawResolution>,
    #[serde(default)]
    line_of_sight: Vec<Vec<GridPoint>>,
    #[serde(default)]
    portals: Vec<RawPortal>,
    #[serde(default)]
    lights: Vec<RawLight>,
    #[serde(default)]
    environment: Option<RawEnvironment>,
}

#[derive(Deserialize)]
struct RawResolution {
    #[serde(default)]
    pixels_per_grid: Option<f64>,
    #[serde(default)]
    map_size: Option<GridPoint>,
}

#[derive(Deserialize)]
struct RawPortal {
    position: GridPoint,
    bounds: Vec<GridPoint>,
    #[serde(default)]
    rotation: f64,
    #[serde(default = "yes")]
    closed: bool,
    #[serde(default)]
    freestanding: bool,
}

#[derive(Deserialize)]
struct RawLight {
    position: GridPoint,
    #[serde(default = "five")]
    range: f64,
    #[serde(default = "one")]
    intensity: f64,
    #[serde(default = "white")]
    color: String,
    #[serde(default)]
    shadows: bool,
}

#[derive(Deserialize)]
struct RawEnvironment {
    #[serde(default)]
    baked_lighting: bool,
    #[serde(default)]
    ambient_light: Option<String>,
}

fn yes() -> bool {
    true
}
fn five() -> f64 {
    5.0
}
fn one() -> f64 {
    1.0
}
fn white() -> String {
    "ffffffff".to_string()
}

/// Parse the geometry of a UVTT file. `scaled_ppg` is the pixels per grid of
/// the served image when known (the resolution sidecar); else the file's.
pub fn parse_geometry(bytes: &[u8], scaled_ppg: Option<f64>) -> Result<MapGeometry, String> {
    let raw: RawFile =
        serde_json::from_slice(bytes).map_err(|e| format!("not a UVTT file: {e}"))?;
    let resolution = raw.resolution.as_ref();
    let size = resolution.and_then(|r| r.map_size);
    let file_ppg = resolution.and_then(|r| r.pixels_per_grid).unwrap_or(70.0);
    let portals = raw
        .portals
        .into_iter()
        .filter(|p| p.bounds.len() >= 2)
        .map(|p| UvttPortal {
            position: p.position,
            bounds: [p.bounds[0], p.bounds[1]],
            rotation: p.rotation,
            closed: p.closed,
            freestanding: p.freestanding,
        })
        .collect();
    let lights = raw
        .lights
        .into_iter()
        .map(|l| UvttLight {
            position: l.position,
            range: l.range,
            intensity: l.intensity,
            color: l.color,
            shadows: l.shadows,
        })
        .collect();
    let (ambient_light, baked_lighting) = match raw.environment {
        Some(env) => (env.ambient_light, env.baked_lighting),
        None => (None, false),
    };
    Ok(MapGeometry {
        pixels_per_grid: scaled_ppg.unwrap_or(file_ppg),
        columns: size.map(|s| s.x).unwrap_or(25.0),
        rows: size.map(|s| s.y).unwrap_or(25.0),
        walls: raw.line_of_sight,
        portals,
        lights,
        ambient_light,
        baked_lighting,
    })
}

/// A map image (PNG, JPEG or WebP) as a UVTT file with no walls: the grid
/// from `pixels_per_grid`, the image as it is (MIMIR-T-0720, web upload).
pub fn uvtt_from_image(bytes: &[u8], pixels_per_grid: f64) -> Result<Vec<u8>, String> {
    use base64::Engine;
    if !(10.0..=1000.0).contains(&pixels_per_grid) {
        return Err("the grid size must be 10 to 1000 pixels a square".into());
    }
    let reader = image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|e| format!("not an image: {e}"))?;
    if reader.format().is_none() {
        return Err("not a PNG, JPEG or WebP image".into());
    }
    let (w, h) = reader
        .into_dimensions()
        .map_err(|e| format!("not an image: {e}"))?;
    let file = serde_json::json!({
        "format": 1.0,
        "resolution": {
            "map_origin": { "x": 0.0, "y": 0.0 },
            "map_size": {
                "x": f64::from(w) / pixels_per_grid,
                "y": f64::from(h) / pixels_per_grid,
            },
            "pixels_per_grid": pixels_per_grid,
        },
        "line_of_sight": [],
        "portals": [],
        "lights": [],
        "image": base64::engine::general_purpose::STANDARD.encode(bytes),
    });
    serde_json::to_vec(&file).map_err(|e| e.to_string())
}

/// A UVTT file (`.dd2vtt`, `.uvtt`): JSON with the map image and its grid.
pub fn check_uvtt(bytes: &[u8]) -> Result<(), String> {
    let v: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|_| "the file is not a UVTT map (not JSON)")?;
    let image = v.get("image").and_then(|i| i.as_str()).unwrap_or("");
    if image.is_empty() {
        return Err("the UVTT file has no image".into());
    }
    if v.get("resolution").is_none() {
        return Err("the UVTT file has no resolution (grid)".into());
    }
    parse_geometry(bytes, None).map(|_| ())
}

/// The UVTT file to store for a map upload, its name and its bytes: a UVTT
/// file as it is, an image wrapped in a UVTT file with a grid of `grid_px`
/// pixels a square (default 70). Anything else is refused.
pub fn map_file(
    filename: &str,
    bytes: Vec<u8>,
    grid_px: Option<f64>,
) -> Result<(String, Vec<u8>), String> {
    let (stem, ext) = filename.rsplit_once('.').unwrap_or((filename, ""));
    match ext.to_lowercase().as_str() {
        "dd2vtt" | "uvtt" => check_uvtt(&bytes).map(|()| (filename.to_string(), bytes)),
        "json" => check_uvtt(&bytes).map(|()| (format!("{stem}.uvtt"), bytes)),
        "png" | "jpg" | "jpeg" | "webp" => {
            let file = uvtt_from_image(&bytes, grid_px.unwrap_or(70.0))?;
            Ok((format!("{stem}.uvtt"), file))
        }
        _ => Err("a map is a UVTT file (.dd2vtt, .uvtt) or an image (PNG, JPEG, WebP)".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_image_becomes_a_uvtt_map() {
        let mut png = Vec::new();
        image::RgbImage::new(140, 70)
            .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
            .unwrap();
        let uvtt = uvtt_from_image(&png, 70.0).unwrap();
        let g = parse_geometry(&uvtt, None).unwrap();
        assert_eq!((g.columns, g.rows, g.pixels_per_grid), (2.0, 1.0, 70.0));
        assert!(uvtt_from_image(b"not an image", 70.0).is_err());
        assert!(uvtt_from_image(&png, 2.0).is_err());
    }

    #[test]
    fn parses_walls_doors_and_lights() {
        let json = br#"{
            "format": 0.3,
            "resolution": {"map_origin": {"x": 0, "y": 0}, "map_size": {"x": 10, "y": 8}, "pixels_per_grid": 140},
            "line_of_sight": [[{"x": 0, "y": 0}, {"x": 10, "y": 0}], [{"x": 2, "y": 2}, {"x": 2, "y": 5}, {"x": 4, "y": 5}]],
            "portals": [{"position": {"x": 3, "y": 0}, "bounds": [{"x": 2.5, "y": 0}, {"x": 3.5, "y": 0}], "rotation": 0, "closed": false, "freestanding": false}],
            "lights": [{"position": {"x": 5, "y": 5}, "range": 6, "intensity": 1, "color": "ffeeaa88", "shadows": true}],
            "environment": {"baked_lighting": true, "ambient_light": "ff202020"},
            "image": "AAAA"
        }"#;
        let g = parse_geometry(json, Some(70.0)).unwrap();
        assert_eq!(g.pixels_per_grid, 70.0, "the scaled value wins");
        assert_eq!((g.columns, g.rows), (10.0, 8.0));
        assert_eq!(g.walls.len(), 2);
        assert_eq!(g.walls[1].len(), 3);
        assert_eq!(g.portals.len(), 1);
        assert!(!g.portals[0].closed);
        assert_eq!(g.lights[0].range, 6.0);
        assert_eq!(g.ambient_light.as_deref(), Some("ff202020"));
        assert!(g.baked_lighting);
    }

    #[test]
    fn missing_parts_have_defaults() {
        let g = parse_geometry(br#"{"resolution": {"pixels_per_grid": 100}}"#, None).unwrap();
        assert_eq!(g.pixels_per_grid, 100.0);
        assert_eq!((g.columns, g.rows), (25.0, 25.0));
        assert!(g.walls.is_empty() && g.portals.is_empty() && g.lights.is_empty());
        assert!(parse_geometry(b"not json", None).is_err());
    }

    #[test]
    fn uvtt_checks() {
        assert!(check_uvtt(b"not json").is_err());
        assert!(check_uvtt(br#"{"resolution":{}}"#).is_err(), "no image");
        assert!(check_uvtt(br#"{"image":"aGk="}"#).is_err(), "no grid");
        let ok = br#"{"format":1.0,"resolution":{"map_origin":{"x":0,"y":0},"map_size":{"x":2,"y":2},"pixels_per_grid":70},"line_of_sight":[],"portals":[],"lights":[],"image":"aGk="}"#;
        assert_eq!(check_uvtt(ok), Ok(()));
    }

    #[test]
    fn map_files() {
        assert!(map_file("cave.txt", b"x".to_vec(), None).is_err());
        assert!(map_file("cave", b"x".to_vec(), None).is_err());
        assert!(map_file("cave.uvtt", b"not a map".to_vec(), None).is_err());
        assert!(map_file("cave.png", b"not a png".to_vec(), None).is_err());
        let mut png = Vec::new();
        image::RgbImage::new(70, 70)
            .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
            .unwrap();
        let (name, out) = map_file("cave.PNG", png, Some(35.0)).unwrap();
        assert_eq!(name, "cave.uvtt");
        assert_eq!(check_uvtt(&out), Ok(()));
        assert_eq!(parse_geometry(&out, None).unwrap().columns, 2.0);
        // A UVTT file goes in as it is.
        assert_eq!(
            map_file("cave.dd2vtt", out.clone(), None),
            Ok(("cave.dd2vtt".to_string(), out))
        );
    }
}

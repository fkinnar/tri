//! Prototype : le nombre de couleurs des masses trouvé par fusion des couleurs proches
//! (idée de l'utilisateur, 06/12/2026). Pour chaque seuil, la photo réduite à `--k`
//! couleurs, mise en masses comme dans les couleurs en grand, puis les couleurs proches
//! fusionnées ([`tri::palette::merge_colours`]) : affiche le nombre trouvé et écrit l'image
//! en gris et en couleurs.
//!
//! `cargo run --release --example masses_auto -- <image> <dossier> [--k 8] [--side 800]
//! [--radius 0.05,0.08,0.1,0.12,0.15]`
//!
//! Une image plate (JPEG…) est lue telle quelle ; un RAW, par son aperçu embarqué.

use std::path::{Path, PathBuf};
use tri::bitmap::Bitmap;
use tri::palette::{self, PaletteSettings, Swatch};
use tri::raw::{RawFile, Thumbnail};

type AnyResult<T> = Result<T, Box<dyn std::error::Error>>;

/// Mêmes valeurs que `[gui.colours_view] masses_area` et `masses_smooth`.
const AREA: f32 = 0.005;
const SMOOTH: f32 = 0.004;

fn load(path: &Path) -> AnyResult<Bitmap> {
    if tri::media::kind_of(path) == Some(tri::media::MediaKind::Raw) {
        match RawFile::open(path)?.thumbnail()? {
            Thumbnail::Jpeg(bytes) => Ok(tri::jpeg::decode(&bytes, 0)?),
            Thumbnail::Bitmap(b) => Ok(b),
        }
    } else {
        Ok(tri::flat::decode(path)?)
    }
}

/// L'image en gris : chaque couleur à son niveau ([`palette::grey_levels`]).
fn grey(bitmap: &Bitmap, swatches: &[Swatch]) -> Bitmap {
    let map: std::collections::HashMap<[u8; 3], u8> = swatches
        .iter()
        .zip(palette::grey_levels(swatches))
        .map(|(s, l)| (s.working(), (l * 255.0).round() as u8))
        .collect();
    let mut out = bitmap.clone();
    for px in out.data.as_chunks_mut::<3>().0 {
        if let Some(&g) = map.get(px) {
            *px = [g, g, g];
        }
    }
    out
}

fn save(bitmap: &Bitmap, out: &Path) -> AnyResult<()> {
    image::save_buffer(
        out,
        &bitmap.data,
        bitmap.width,
        bitmap.height,
        image::ExtendedColorType::Rgb8,
    )?;
    Ok(())
}

fn hexes(swatches: &[Swatch]) -> String {
    swatches
        .iter()
        .map(|s| {
            let [r, g, b] = s.srgb();
            format!("#{r:02x}{g:02x}{b:02x} {:.0}%", s.share * 100.0)
        })
        .collect::<Vec<_>>()
        .join("  ")
}

fn main() -> AnyResult<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let usage = "masses_auto <image> <dossier> [--k 8] [--side 800] [--radius a,b,c]";
    let (Some(input), Some(dir)) = (args.first(), args.get(1)) else {
        return Err(usage.into());
    };
    let flag = |name: &str| {
        args.iter()
            .position(|a| a == name)
            .and_then(|i| args.get(i + 1))
    };
    let k: usize = flag("--k").map_or(Ok(8), |v| v.parse())?;
    let side: u32 = flag("--side").map_or(Ok(800), |v| v.parse())?;
    let radii: Vec<f32> = flag("--radius")
        .map_or("0.05,0.08,0.1,0.12,0.15", String::as_str)
        .split(',')
        .map(str::parse)
        .collect::<Result<_, _>>()?;
    let settle: Option<f32> = flag("--settle").map(|v| v.parse()).transpose()?;
    let input = PathBuf::from(input);
    let dir = PathBuf::from(dir);
    std::fs::create_dir_all(&dir)?;
    let stem = input.file_stem().unwrap_or_default().to_string_lossy();
    let image = load(&input)?.fit(side);
    save(&image, &dir.join(format!("{stem}-orig.png")))?;
    // `--compare 3,4,8` : la réduction manuelle (OKLab) face à celle d'« Auto » (ombres).
    if let Some(list) = flag("--compare") {
        let settings = PaletteSettings::default();
        for k in list.split(',').map(str::parse::<usize>) {
            let k = k?;
            let (a, sa) = palette::posterize(&image, k, &settings);
            let (b, sb) = palette::posterize_shaded(&image, k, &settings);
            println!("  k={k} OKLab  : {}", hexes(&sa));
            println!("  k={k} ombres : {}", hexes(&sb));
            save(&a, &dir.join(format!("{stem}-k{k}-oklab.png")))?;
            save(&b, &dir.join(format!("{stem}-k{k}-shade.png")))?;
        }
        return Ok(());
    }
    let settings = PaletteSettings::default();
    let (posterized, raw_swatches) = palette::posterize_shaded(&image, k, &settings);
    let (base, swatches) = palette::masses(&posterized, &raw_swatches, AREA, SMOOTH);
    println!(
        "{stem} : {k} couleurs demandées, {} en masses",
        swatches.len()
    );
    println!("  {}", hexes(&swatches));
    save(
        &grey(&base, &swatches),
        &dir.join(format!("{stem}-k{k}-grey.png")),
    )?;
    for radius in radii {
        // Comme dans l'interface : fusion sur la réduction, puis les masses.
        let (merged_image, merged) = palette::merge_colours(&posterized, &raw_swatches, radius);
        let (merged_image, merged) = match settle {
            Some(r) => palette::settle_ambiguous(&image, &merged_image, &merged, r),
            None => (merged_image, merged),
        };
        let (out, merged) = palette::masses(&merged_image, &merged, AREA, SMOOTH);
        println!(
            "  seuil {radius:.3} → {} couleurs : {}",
            merged.len(),
            hexes(&merged)
        );
        let name = format!("{stem}-r{:03}-{}", (radius * 1000.0).round(), merged.len());
        save(&grey(&out, &merged), &dir.join(format!("{name}-grey.png")))?;
        save(&out, &dir.join(format!("{name}-colour.png")))?;
    }
    Ok(())
}

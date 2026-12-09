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
    // `--linkage` : fusion « complète » (toutes les couleurs d'origine proches) face à la
    // fusion de moyenne à moyenne, et `--silhouette` : le nombre de couleurs aux groupes
    // les plus nets, de 2 à `k`, sans seuil.
    if args.iter().any(|a| a == "--linkage") {
        let settings = PaletteSettings::default();
        let (_, sw) = palette::posterize_shaded(&image, k, &settings);
        for radius in &radii {
            let groups = complete_linkage(&sw, *radius);
            println!(
                "  complète {radius:.3} → {} : {}",
                groups.len(),
                hexes(&groups)
            );
        }
    }
    if args.iter().any(|a| a == "--silhouette") {
        let settings = PaletteSettings::default();
        let pixels: Vec<[f32; 3]> = image
            .clone()
            .fit(160)
            .data
            .as_chunks::<3>()
            .0
            .iter()
            .map(|&p| palette::working_to_oklab(p))
            .collect();
        for kk in 2..=k {
            let (_, sw) = palette::posterize_shaded(&image, kk, &settings);
            let s = silhouette(&pixels, &sw);
            println!("  silhouette k={kk} : {s:.3}  {}", hexes(&sw));
        }
    }
    // `--borders` : pour chaque couple de couleurs qui se touchent, l'écart moyen des
    // vrais pixels de part et d'autre de la frontière, rapporté à l'écart des couleurs.
    if args.iter().any(|a| a == "--borders") {
        let settings = PaletteSettings::default();
        let (post, sw) = palette::posterize_shaded(&image, k, &settings);
        let index: std::collections::HashMap<[u8; 3], usize> = sw
            .iter()
            .enumerate()
            .map(|(i, s)| (s.working(), i))
            .collect();
        let (w, h) = (image.width as usize, image.height as usize);
        let label: Vec<usize> = post
            .data
            .as_chunks::<3>()
            .0
            .iter()
            .map(|p| index[p])
            .collect();
        let lab: Vec<[f32; 3]> = image
            .data
            .as_chunks::<3>()
            .0
            .iter()
            .map(|&p| palette::working_to_oklab(p))
            .collect();
        let m = sw.len();
        let mut count = vec![0usize; m * m];
        let mut sum = vec![0.0f64; m * m];
        for y in 0..h {
            for x in 0..w {
                let i = y * w + x;
                for j in [(x + 1 < w).then(|| i + 1), (y + 1 < h).then(|| i + w)]
                    .into_iter()
                    .flatten()
                {
                    let (a, b) = (label[i], label[j]);
                    if a != b {
                        let (a, b) = (a.min(b), a.max(b));
                        count[a * m + b] += 1;
                        let r = (w.max(h) / 50).max(2);
                        let step = if j == i + 1 { 1 } else { w };
                        let ok = if step == 1 {
                            x >= r && x + 1 + r < w
                        } else {
                            y >= r && y + 1 + r < h
                        };
                        if !ok {
                            count[a * m + b] -= 1;
                            continue;
                        }
                        sum[a * m + b] += f64::from(palette::shade_distance(
                            lab[i - r * step],
                            lab[j + r * step],
                        ));
                    }
                }
            }
        }
        for a in 0..m {
            for b in a + 1..m {
                let c = count[a * m + b];
                if c < 20 {
                    continue;
                }
                let d = palette::shade_distance(sw[a].oklab, sw[b].oklab);
                let step = sum[a * m + b] / c as f64;
                println!(
                    "  {} | {} : écart {d:.3}, bord {step:.3}, rapport {:.2}, {c} px",
                    hexes(&[sw[a]]),
                    hexes(&[sw[b]]),
                    step / f64::from(d)
                );
            }
        }
        return Ok(());
    }
    // `--perceived` : « Auto » sur les couleurs perçues.
    if args.iter().any(|a| a == "--perceived") {
        let settings = PaletteSettings::default();
        let (post, sw) = palette::posterize_with(&image, k, &settings, true);
        println!("  perçues k={k} : {}", hexes(&sw));
        for radius in &radii {
            let (_, merged) = palette::merge_colours(&post, &sw, *radius);
            println!(
                "  perçues {radius:.3} → {} : {}",
                merged.len(),
                hexes(&merged)
            );
        }
        return Ok(());
    }
    // `--elbow` : l'écart moyen (ombres) entre l'image et sa réduction, de 1 à `k` couleurs.
    if args.iter().any(|a| a == "--elbow") {
        let settings = PaletteSettings::default();
        let pixels: Vec<[f32; 3]> = image
            .clone()
            .fit(200)
            .data
            .as_chunks::<3>()
            .0
            .iter()
            .map(|&p| palette::working_to_oklab(p))
            .collect();
        let mut previous = None;
        for kk in 1..=k {
            let (_, sw) = palette::posterize_shaded(&image, kk, &settings);
            let sse: f64 = pixels
                .iter()
                .map(|&p| {
                    sw.iter()
                        .map(|s| f64::from(palette::shade_distance(p, s.oklab)).powi(2))
                        .fold(f64::INFINITY, f64::min)
                })
                .sum::<f64>()
                / pixels.len() as f64;
            let gain = previous.map_or(0.0, |p: f64| 1.0 - sse / p);
            println!(
                "  k={kk} : erreur {sse:.5}, gain {:.0} %  {}",
                gain * 100.0,
                hexes(&sw)
            );
            previous = Some(sse);
        }
        return Ok(());
    }
    // `--auto` : la règle d'« Auto » (coude puis dégradés), masses ensuite.
    if args.iter().any(|a| a == "--auto") {
        let settings = PaletteSettings::default();
        let (post, sw) = palette::auto_colours(&image, k, &settings, 0.4, 0.38, 200);
        let (post, sw) = palette::settle_ambiguous(&image, &post, &sw, 0.5, &settings);
        let started = std::time::Instant::now();
        let smooth = palette::auto_smooth(&post, &sw, 0.02, 1.25, 400, 8);
        let took = started.elapsed();
        let (out, sw) = palette::masses(&post, &sw, 1.25 * smooth, smooth);
        println!(
            "  auto → {} : {}  (lissage {smooth:.4}, cherché en {took:?})",
            sw.len(),
            hexes(&sw)
        );
        save(&out, &dir.join(format!("{stem}-auto-colour.png")))?;
        save(&grey(&out, &sw), &dir.join(format!("{stem}-auto-grey.png")))?;
        return Ok(());
    }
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
            Some(r) => palette::settle_ambiguous(&image, &merged_image, &merged, r, &settings),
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

/// Fusion « complète » : deux groupes ne fusionnent que si toutes leurs couleurs
/// d'origine sont à moins de `radius` les unes des autres.
fn complete_linkage(swatches: &[Swatch], radius: f32) -> Vec<Swatch> {
    let mut groups: Vec<Vec<usize>> = (0..swatches.len()).map(|i| vec![i]).collect();
    loop {
        let mut best: Option<(f32, usize, usize)> = None;
        for i in 0..groups.len() {
            for j in i + 1..groups.len() {
                let d = groups[i]
                    .iter()
                    .flat_map(|&a| groups[j].iter().map(move |&b| (a, b)))
                    .map(|(a, b)| palette::shade_distance(swatches[a].oklab, swatches[b].oklab))
                    .fold(0.0f32, f32::max);
                if d < radius && best.is_none_or(|b| d < b.0) {
                    best = Some((d, i, j));
                }
            }
        }
        let Some((_, i, j)) = best else { break };
        let g = groups.remove(j);
        groups[i].extend(g);
    }
    let mut out: Vec<Swatch> = groups
        .iter()
        .map(|g| {
            let share: f32 = g.iter().map(|&i| swatches[i].share).sum();
            Swatch {
                oklab: std::array::from_fn(|c| {
                    g.iter()
                        .map(|&i| swatches[i].oklab[c] * swatches[i].share)
                        .sum::<f32>()
                        / share
                }),
                share,
            }
        })
        .collect();
    out.sort_by(|a, b| b.share.total_cmp(&a.share));
    out
}

/// Silhouette simplifiée (aux centres) des pixels répartis entre `swatches`, en écarts
/// des ombres : 1 groupes nets, 0 confus.
fn silhouette(pixels: &[[f32; 3]], swatches: &[Swatch]) -> f32 {
    let mut total = 0.0;
    for &p in pixels {
        let mut d: Vec<f32> = swatches
            .iter()
            .map(|s| palette::shade_distance(p, s.oklab))
            .collect();
        d.sort_by(f32::total_cmp);
        let (a, b) = (d[0], d[1]);
        total += if a.max(b) > 0.0 {
            (b - a) / a.max(b)
        } else {
            0.0
        };
    }
    total / pixels.len() as f32
}

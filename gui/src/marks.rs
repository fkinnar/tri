//! Dessin des notes d'une image : étoiles, couleurs, drapeau accepté / rejeté.
//!
//! Tout est dessiné en formes, pas en texte : « ★ » ou « ✔ » manquent dans les polices
//! d'egui (comme les flèches, voir `actions::key_label`), et celles du système ne sont pas
//! garanties.

use std::f32::consts::{FRAC_PI_2, PI};

use eframe::egui::{
    self, Color32, CursorIcon, Mesh, Painter, Pos2, Rect, Response, Role, Sense, Shape, Stroke, Ui,
    WidgetInfo, pos2, vec2,
};
use tri::xmp::{Color, Flag, Notes};

use crate::actions::Action;
use crate::settings::{Colors, FocusMarker};

/// Couleur d'écran d'une couleur de notation.
pub fn color_of(colors: &Colors, color: Color) -> Color32 {
    match color {
        Color::Red => colors.red,
        Color::Yellow => colors.yellow,
        Color::Green => colors.green,
        Color::Blue => colors.blue,
        Color::Purple => colors.purple,
    }
    .into()
}

/// Étoile pleine à cinq branches, centrée en `center`, de rayon extérieur `radius`.
pub fn star(painter: &Painter, center: Pos2, radius: f32, color: Color32) {
    // Éventail de triangles depuis le centre : une étoile n'est pas convexe, mais tous ses
    // points sont visibles depuis son centre.
    let mut mesh = Mesh::default();
    mesh.colored_vertex(center, color);
    for p in star_points(center, radius) {
        mesh.colored_vertex(p, color);
    }
    for i in 0..10u32 {
        mesh.add_triangle(0, 1 + i, 1 + (i + 1) % 10);
    }
    painter.add(Shape::mesh(mesh));
}

/// Les dix sommets d'une étoile à cinq branches, en commençant en haut.
fn star_points(center: Pos2, radius: f32) -> Vec<Pos2> {
    (0..10)
        .map(|i| {
            let r = if i % 2 == 0 { radius } else { radius * 0.45 };
            let angle = -FRAC_PI_2 + i as f32 * PI / 5.0;
            center + vec2(angle.cos(), angle.sin()) * r
        })
        .collect()
}

/// Liseré sombre d'une étoile de vignette, de `width` points tout autour (un contour
/// tracé, pas une étoile plus grande : les pointes amincissaient le trait ; retour du
/// 31/10/2026).
fn star_rim(painter: &Painter, center: Pos2, radius: f32, width: f32, color: Color32) {
    painter.add(Shape::closed_line(
        star_points(center, radius),
        Stroke::new(width * 2.0, color),
    ));
}

/// Pastille du drapeau : coche verte (acceptée) ou croix rouge (rejetée).
pub fn flag(painter: &Painter, center: Pos2, radius: f32, flag: Flag, colors: &Colors) {
    let (fill, accepted) = match flag {
        Flag::None => return,
        Flag::Accepted => (Color32::from(colors.accepted), true),
        Flag::Rejected => (Color32::from(colors.rejected), false),
    };
    badge(painter, center, radius, accepted, fill);
}

/// Pastille coche (`accepted`) ou croix, de couleur `fill`.
fn badge(painter: &Painter, center: Pos2, radius: f32, accepted: bool, fill: Color32) {
    badge_with_glyph(painter, center, radius, accepted, fill, Color32::WHITE);
}

/// [`badge`] avec la couleur du signe `glyph` (estompée avec la pastille, bandeau de
/// notation : retour du 31/10/2026, les drapeaux non choisis en couleur fondue comme les
/// pastilles de couleur, plus en gris).
pub(crate) fn badge_with_glyph(
    painter: &Painter,
    center: Pos2,
    radius: f32,
    accepted: bool,
    fill: Color32,
    glyph: Color32,
) {
    painter.circle_filled(center, radius, fill);
    let stroke = Stroke::new((radius * 0.28).max(1.5), glyph);
    let r = radius * 0.5;
    if accepted {
        painter.line(
            vec![
                center + vec2(-r, 0.0),
                center + vec2(-r * 0.3, r * 0.7),
                center + vec2(r, -r * 0.6),
            ],
            stroke,
        );
    } else {
        painter.line_segment([center + vec2(-r, -r), center + vec2(r, r)], stroke);
        painter.line_segment([center + vec2(-r, r), center + vec2(r, -r)], stroke);
    }
}

/// Opacité d'un contrôle de notation non choisi (pastilles de couleur, drapeaux).
const FADED: f32 = 0.4;

/// Cercle vide du drapeau « neutre » (retour du 31/10/2026 : la même icône partout —
/// vignette, bandeau de notation, filtre), de la taille des pastilles coche / croix.
pub fn neutral_ring(painter: &Painter, center: Pos2, radius: f32, color: Color32) {
    // Un anneau paraît plus grand qu'un disque plein de même rayon (retour du
    // 31/10/2026) : un peu plus petit pour sembler de la même taille.
    let radius = radius * 0.88;
    let width = (radius * 0.28).max(1.5);
    painter.circle_stroke(center, radius - width / 2.0, Stroke::new(width, color));
}

/// Pastille de couleur d'un contrôle (bandeau de notation, sélecteur, barre des filtres) :
/// pleine quand elle est posée ou active, plus petite et fondue sinon (même effet
/// partout, retour du 31/10/2026).
pub fn color_dot(painter: &Painter, center: Pos2, size: f32, fill: Color32, active: bool) {
    if active {
        painter.circle_filled(center, size * 0.4, fill);
    } else {
        painter.circle_filled(center, size * 0.3, fill.gamma_multiply(FADED));
    }
}

/// Couleur du texte ou du signe posé sur un fond `fill` : blanc sur un fond sombre, noir
/// sur un fond clair.
pub fn on_color(fill: Color32) -> Color32 {
    let luminance =
        0.2126 * f32::from(fill.r()) + 0.7152 * f32::from(fill.g()) + 0.0722 * f32::from(fill.b());
    if luminance < 140.0 {
        Color32::WHITE
    } else {
        Color32::BLACK
    }
}

/// Couleur d'un contrôle non choisi ou d'un filtre éteint : la même, fondue.
pub fn faded(color: Color32) -> Color32 {
    color.gamma_multiply(FADED)
}

/// Bouton d'un drapeau dans la barre des filtres (31/10/2026 : trois boutons combinables,
/// acceptées / neutres / rejetées), dans `rect` : la pastille du drapeau, ou le cercle du
/// neutre, en couleur si `active`, fondu sinon.
pub fn flag_toggle(painter: &Painter, rect: Rect, flag: Flag, colors: &Colors, active: bool) {
    let (center, radius) = (rect.center(), rect.width() * 0.4);
    let fade = |c: Color32| if active { c } else { faded(c) };
    match flag {
        Flag::Accepted => badge_with_glyph(
            painter,
            center,
            radius,
            true,
            fade(Color32::from(colors.accepted)),
            fade(Color32::WHITE),
        ),
        Flag::Rejected => badge_with_glyph(
            painter,
            center,
            radius,
            false,
            fade(Color32::from(colors.rejected)),
            fade(Color32::WHITE),
        ),
        Flag::None => neutral_ring(painter, center, radius, fade(Color32::from_gray(230))),
    }
}

/// Contour de goutte, discret (photo jugée floue, sous la vignette ; retour du 21/10/2026 :
/// le mot « floue » en toutes lettres).
pub fn blur_drop_outline(painter: &Painter, rect: Rect, color: Color32) {
    let stroke = Stroke::new((rect.width() * 0.09).max(1.0), color);
    painter.add(Shape::closed_line(drop_points(rect), stroke));
}

/// Pourtour d'une goutte dans `rect`.
fn drop_points(rect: Rect) -> Vec<Pos2> {
    // Cercle en bas, pointe en haut : deux tangentes du sommet au cercle.
    let r = rect.width() * 0.28;
    let c = rect.center() + vec2(0.0, rect.height() * 0.12);
    let tip = pos2(rect.center().x, rect.top() + rect.height() * 0.08);
    let d = c.y - tip.y;
    // Angle des points de tangence, depuis la verticale.
    let a = (r / d).clamp(-1.0, 1.0).acos();
    let mut points = vec![tip];
    let steps = 24;
    for i in 0..=steps {
        // De la tangence droite à la tangence gauche, par le bas.
        let t = -FRAC_PI_2 + a + (2.0 * PI - 2.0 * a) * i as f32 / steps as f32;
        points.push(c + vec2(t.cos(), t.sin()) * r);
    }
    points
}

/// Icône « netteté » : un triangle pointe en bas, de la surface de la goutte (filtre
/// « sans les floues », retour du 21/10/2026 : la goutte barrée ne se comprenait pas).
pub fn sharp_triangle(painter: &Painter, rect: Rect, color: Color32) {
    let side = rect.width() * 0.74;
    let height = side * 3f32.sqrt() / 2.0;
    let c = rect.center();
    let top = c.y - height / 2.0;
    let points = vec![
        pos2(c.x - side / 2.0, top),
        pos2(c.x + side / 2.0, top),
        pos2(c.x, top + height),
    ];
    painter.add(Shape::convex_polygon(points, color, Stroke::NONE));
}

/// Fond sombre des marques posées sur une vignette : lisibles sur une photo claire comme
/// sombre.
const RIM: Color32 = Color32::from_black_alpha(170);

/// Notes posées sur une vignette de la grille, dans `area` (retour du 21/10/2026 : plus de
/// rectangle sombre, chaque marque cerclée de sombre comme les pastilles) : étoiles en bas
/// à gauche, drapeau en bas à droite, couleurs en haut à droite. `size` : taille d'une
/// marque.
pub fn thumbnail_notes(
    painter: &Painter,
    area: Rect,
    notes: &Notes,
    size: f32,
    colors: &Colors,
    placeholders: bool,
) {
    let radius = size / 2.0;
    let gap = size * 0.25;
    let inset = radius + 3.0;
    let star_fill = chip_star_color(painter.ctx(), colors);
    // Liseré de 2 points partout (retour du 31/10/2026 : il paraissait plus fin autour
    // des étoiles qu'autour des pastilles).
    let rim = mark_rim(radius);
    // Marques vides (`[gui.grid] empty_marks`, 31/10/2026) : là où rien n'est posé, un
    // contour sombre (`[gui.colors] empty_mark` ; gris clair d'abord, invisible sur la
    // case sélectionnée) montre où cliquer (une étoile, une pastille, le cercle du
    // neutre), et chaque vignette montre toutes ses informations.
    let placeholder = Color32::from(colors.empty_mark);
    let empty = Stroke::new(1.5, placeholder);
    let star_at = |k: u8| {
        pos2(
            area.min.x + inset + k as f32 * (size + gap),
            area.max.y - inset,
        )
    };
    for k in 0..notes.stars {
        let c = star_at(k);
        star_rim(painter, c, radius, rim, RIM);
        star(painter, c, radius, star_fill);
    }
    if notes.stars == 0 && placeholders {
        painter.add(Shape::closed_line(star_points(star_at(0), radius), empty));
    }
    let (first, outer) = colour_dot_geometry(area, size);
    let flag_at = pos2(area.max.x - inset, area.max.y - inset);
    if notes.flag != Flag::None {
        painter.circle_filled(flag_at, radius + rim, RIM);
        flag(painter, flag_at, radius, notes.flag, colors);
    } else if placeholders {
        // Même cercle que la pastille de couleur vide au-dessus (#394) : le cercle du
        // neutre des contrôles (`neutral_ring`) a un trait proportionnel au rayon, plus
        // épais à la taille d'une vignette.
        painter.circle_stroke(flag_at, outer - rim - empty.width / 2.0, empty);
    }
    let color_at = |k: usize| pos2(first.x - k as f32 * (size + gap), first.y);
    for (k, &color) in notes.colors.iter().enumerate() {
        let c = color_at(k);
        painter.circle_filled(c, outer, RIM);
        painter.circle_filled(c, outer - rim, color_of(colors, color));
    }
    if notes.colors.is_empty() && placeholders {
        // Le bord extérieur du contour sur le bord de la couleur (retour du 31/10/2026,
        // mesuré à l'écran : la pastille colorée paraissait 1 pixel plus petite).
        painter.circle_stroke(color_at(0), outer - rim - empty.width / 2.0, empty);
    }
}

/// Liseré sombre d'une marque de vignette de rayon `radius` : 2 points au moins.
fn mark_rim(radius: f32) -> f32 {
    (radius * 0.3).max(2.0)
}

/// Première pastille de couleur d'une vignette (en haut à droite de `area`, marques de
/// taille `size`) : son centre et son rayon, liseré compris. Partagé avec la bobine des
/// développements, dessinée juste dessous.
pub fn colour_dot_geometry(area: Rect, size: f32) -> (Pos2, f32) {
    let radius = size / 2.0;
    let inset = radius + 3.0;
    (
        pos2(area.max.x - inset, area.min.y + inset),
        radius * 0.8 + mark_rim(radius),
    )
}

/// Carré de la bobine des développements (`reel`) ou de l'icône « replier » d'une
/// vignette : sous la première pastille de couleur, centré sur elle, le cercle de la
/// bobine de son rayon (retour du 31/10/2026 : même taille apparente, centrées l'une sur
/// l'autre). La bobine dessine son cercle à 36 % du côté, décalé de 6 % vers la gauche
/// pour laisser place à la pellicule ([`film_reel`]) : son carré est poussé d'autant vers
/// la droite ; l'icône « replier », dessinée au centre, ne l'est pas (retour du même
/// soir, repris le 04/12/2026 : le commit était resté sur sa branche après la fusion).
pub fn development_mark_rect(area: Rect, size: f32, reel: bool) -> Rect {
    let (dot, outer) = colour_dot_geometry(area, size);
    let side = outer / 0.36;
    let gap = size * 0.25;
    let shift = if reel { side * 0.06 } else { 0.0 };
    Rect::from_center_size(
        pos2(dot.x + shift, dot.y + outer + gap + side / 2.0),
        vec2(side, side),
    )
}

/// Groupe de marques d'une vignette qu'un clic peut modifier (#257, 31/10/2026).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MarkKind {
    /// Les étoiles, en bas à gauche.
    Stars,
    /// Le drapeau, en bas à droite.
    Flag,
    /// Les couleurs, en haut à droite.
    Colors,
}

/// Zones cliquables des marques d'une vignette (même géométrie que
/// [`thumbnail_notes`]) : les cinq emplacements d'étoiles, qu'elles soient posées ou non,
/// le drapeau (posé ou cercle du neutre), les couleurs (au moins un emplacement).
pub fn thumbnail_mark_zones(area: Rect, notes: &Notes, size: f32) -> [(MarkKind, Rect); 3] {
    let radius = size / 2.0;
    let gap = size * 0.25;
    let inset = radius + 3.0;
    let slot = size + gap;
    let stars = Rect::from_min_max(
        pos2(area.min.x + inset - radius, area.max.y - inset - radius),
        pos2(
            area.min.x + inset + 4.0 * slot + radius,
            area.max.y - inset + radius,
        ),
    );
    let flag = Rect::from_center_size(
        pos2(area.max.x - inset, area.max.y - inset),
        vec2(size, size),
    );
    let n = notes.colors.len().max(1) as f32;
    let colors = Rect::from_min_max(
        pos2(
            area.max.x - inset - (n - 1.0) * slot - radius,
            area.min.y + inset - radius,
        ),
        pos2(area.max.x - inset + radius, area.min.y + inset + radius),
    );
    [
        (MarkKind::Stars, stars),
        (MarkKind::Flag, flag),
        (MarkKind::Colors, colors),
    ]
}

/// Badge d'écrêtage d'une vignette, dans le carré `rect` : un triangle rectangle (angle
/// droit en bas à droite) cerclé de sombre, moitié droite blanche et gauche noire pour une
/// photo brûlée (`over`), l'inverse pour une photo bouchée. Retour du 21/10/2026 : la
/// pastille magenta se confondait avec un libellé de couleur, puis un petit histogramme
/// ne se lisait pas.
pub fn clip_badge(painter: &Painter, rect: Rect, over: bool) {
    let r = rect.shrink(rect.width() * 0.08);
    let (a, b, c) = (r.left_bottom(), r.right_top(), r.right_bottom());
    let rim = Stroke::new((rect.width() * 0.12).max(1.5), RIM);
    painter.add(Shape::convex_polygon(vec![a, b, c], RIM, rim));
    // Coupé au milieu par une verticale : à gauche, le petit triangle ; à droite, le reste.
    let mid = r.center().x;
    let m_top = pos2(mid, r.center().y);
    let m_bottom = pos2(mid, r.bottom());
    let (left, right) = if over {
        (Color32::BLACK, Color32::WHITE)
    } else {
        (Color32::WHITE, Color32::BLACK)
    };
    painter.add(Shape::convex_polygon(
        vec![a, m_top, m_bottom],
        left,
        Stroke::NONE,
    ));
    painter.add(Shape::convex_polygon(
        vec![m_top, b, c, m_bottom],
        right,
        Stroke::NONE,
    ));
}

/// Icône des infos des vignettes : une vignette (cadre) et la ligne de texte dessous.
pub fn grid_info_icon(painter: &Painter, rect: Rect, color: Color32) {
    let (w, h) = (rect.width(), rect.height());
    let p = |x: f32, y: f32| pos2(rect.left() + x * w, rect.top() + y * h);
    let stroke = Stroke::new((w * 0.1).max(1.2), color);
    painter.rect_stroke(
        Rect::from_min_max(p(0.12, 0.08), p(0.88, 0.62)),
        2.0,
        stroke,
        egui::StrokeKind::Middle,
    );
    painter.line_segment([p(0.12, 0.86), p(0.62, 0.86)], stroke);
    painter.line_segment([p(0.74, 0.86), p(0.88, 0.86)], stroke);
}

/// Icône « bien exposées » : un petit soleil (disque et huit rayons).
pub fn sun(painter: &Painter, rect: Rect, color: Color32) {
    let s = rect.width().min(rect.height());
    let c = rect.center();
    painter.circle_filled(c, s * 0.2, color);
    let stroke = Stroke::new((s * 0.09).max(1.2), color);
    for k in 0..8 {
        let a = std::f32::consts::TAU * k as f32 / 8.0;
        let d = vec2(a.cos(), a.sin());
        painter.line_segment([c + d * s * 0.3, c + d * s * 0.44], stroke);
    }
}

/// Icône du filtre « développées » : une bobine de film (cercle, cinq trous autour de
/// l'axe), avec la pellicule qui en part vers la droite.
pub fn film_reel(painter: &Painter, rect: Rect, color: Color32) {
    let s = rect.width().min(rect.height());
    let c = rect.center() - vec2(s * 0.06, 0.0);
    let r = s * 0.36;
    // Trait fin (retour du 31/10/2026 : trop épais sur les vignettes).
    let stroke = Stroke::new((s * 0.055).max(1.0), color);
    painter.circle_stroke(c, r, stroke);
    painter.circle_filled(c, s * 0.055, color);
    for k in 0..5 {
        let a = -FRAC_PI_2 + std::f32::consts::TAU * k as f32 / 5.0;
        painter.circle_filled(c + vec2(a.cos(), a.sin()) * r * 0.55, s * 0.08, color);
    }
    // La pellicule, tangente au bas de la bobine.
    painter.line_segment([c + vec2(0.0, r), c + vec2(s * 0.5, r)], stroke);
}

/// Icône « inverser les filtres » : un cercle à moitié plein (◐).
pub fn invert_icon(painter: &Painter, rect: Rect, color: Color32) {
    let s = rect.width().min(rect.height());
    // Rayon d'une pastille de couleur de la barre des filtres, contour compris.
    let (c, r) = (rect.center(), s * 0.31);
    painter.circle_stroke(c, r, Stroke::new(1.2, color));
    // Moitié gauche pleine : demi-disque en éventail depuis le centre.
    let steps = 16;
    let mut points = vec![c + vec2(0.0, -r)];
    for i in 0..=steps {
        let a = -FRAC_PI_2 - PI * i as f32 / steps as f32;
        points.push(c + vec2(a.cos(), a.sin()) * r);
    }
    painter.add(Shape::convex_polygon(points, color, Stroke::NONE));
}

/// Icône « effacer les filtres » : un entonnoir barré.
pub fn funnel_cleared(painter: &Painter, rect: Rect, color: Color32) {
    let (w, h) = (rect.width(), rect.height());
    let p = |x: f32, y: f32| pos2(rect.left() + x * w, rect.top() + y * h);
    let stroke = Stroke::new((w * 0.1).max(1.2), color);
    painter.add(Shape::closed_line(
        vec![
            p(0.1, 0.12),
            p(0.9, 0.12),
            p(0.58, 0.5),
            p(0.58, 0.88),
            p(0.42, 0.78),
            p(0.42, 0.5),
        ],
        stroke,
    ));
    painter.line_segment([p(0.08, 0.92), p(0.92, 0.08)], stroke);
}

/// Icône « tout à l'écran » de la grille : neuf petites vignettes.
pub fn grid_fit_icon(painter: &Painter, rect: Rect, color: Color32) {
    let s = rect.width().min(rect.height());
    let cell = s * 0.26;
    let step = s * 0.37;
    let origin = rect.center() - vec2(step + cell / 2.0, step + cell / 2.0);
    for i in 0..3 {
        for j in 0..3 {
            let min = origin + vec2(i as f32 * step, j as f32 * step);
            painter.rect_filled(Rect::from_min_size(min, vec2(cell, cell)), 1.0, color);
        }
    }
}

/// Largeur occupée par [`row`] pour ces notes, à la taille `size`.
pub fn row_width(notes: &Notes, size: f32) -> f32 {
    let gap = size * 0.25;
    let items = notes.stars as usize + notes.colors.len() + usize::from(notes.flag != Flag::None);
    if items == 0 {
        0.0
    } else {
        items as f32 * size
            + (items - 1) as f32 * gap
            + if notes.stars > 0 && !notes.colors.is_empty() {
                gap
            } else {
                0.0
            }
    }
}

/// Une ligne de notes à partir de `left_center` (bord gauche, milieu vertical) : drapeau,
/// étoiles, puis pastilles de couleur. `size` : hauteur d'un élément. Renvoie le rectangle
/// occupé (vide si aucune note).
pub fn row(
    painter: &Painter,
    left_center: Pos2,
    notes: &Notes,
    size: f32,
    colors: &Colors,
) -> Rect {
    let gap = size * 0.25;
    let radius = size / 2.0;
    let mut x = left_center.x;
    let y = left_center.y;
    if notes.flag != Flag::None {
        flag(painter, pos2(x + radius, y), radius, notes.flag, colors);
        x += size + gap;
    }
    for _ in 0..notes.stars {
        star(
            painter,
            pos2(x + radius, y),
            radius,
            chip_star_color(painter.ctx(), colors),
        );
        x += size + gap;
    }
    if notes.stars > 0 && !notes.colors.is_empty() {
        x += gap; // séparer les étoiles des couleurs
    }
    for &c in &notes.colors {
        painter.circle_filled(pos2(x + radius, y), radius * 0.8, color_of(colors, c));
        x += size + gap;
    }
    Rect::from_min_max(
        pos2(left_center.x, y - radius),
        pos2((x - gap).max(left_center.x), y + radius),
    )
}

/// Case cliquable de côté `size` pour un symbole dessiné (étoile, pastille) : nom
/// accessible et bulle `tip`, et réaction au survol (pointeur en main, fond surligné), pour
/// qu'on voie que c'est cliquable. Le fond est peint avant le symbole, que l'appelant
/// dessine ensuite dans le rectangle renvoyé.
pub fn clickable(ui: &mut Ui, size: f32, tip: &str) -> (Rect, Response) {
    clickable_named(ui, size, tip, tip)
}

/// [`clickable`] dont le nom accessible (`label`) diffère de la bulle (`tip`, avec les
/// raccourcis par exemple).
pub fn clickable_named(ui: &mut Ui, size: f32, label: &str, tip: &str) -> (Rect, Response) {
    clickable_if(ui, size, label, tip, true)
}

/// [`clickable_named`], inactif si `enabled` est faux (grisé par l'appelant) : ni main ni
/// fond au survol, aucun clic, la bulle reste (retour du 28/11/2026 : les étoiles grisées
/// des « mieux notées de chaque dossier » montraient encore la main).
pub fn clickable_if(
    ui: &mut Ui,
    size: f32,
    label: &str,
    tip: &str,
    enabled: bool,
) -> (Rect, Response) {
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(vec2(size, size), sense);
    // Nom lisible pour l'accessibilité (et les tests d'interface).
    response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, label));
    let response = response.on_hover_text(tip);
    if !enabled {
        return (rect, response);
    }
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    if response.hovered() {
        let fill = ui.visuals().widgets.hovered.weak_bg_fill;
        ui.painter().rect_filled(rect.expand(2.0), 4.0, fill);
    }
    (rect, response)
}

/// Bouton carré de côté `size`, au fond de bouton du thème (survol, appui) : nom `label`
/// pour l'accessibilité et les tests, bulle `tip`. L'icône est dessinée ensuite par
/// l'appelant dans le rectangle renvoyé.
pub fn icon_button(ui: &mut Ui, size: f32, label: &str, tip: &str) -> (Rect, Response) {
    let (rect, response) = ui.allocate_exact_size(vec2(size, size), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, label));
    let response = response
        .on_hover_text(tip)
        .on_disabled_hover_text(tip)
        .on_hover_cursor(CursorIcon::PointingHand);
    // Fond au survol et au clic seulement, comme les autres icônes des barres (retour du
    // 07/11/2026 : au repos, le fond d'un bouton tranchait légèrement sur la barre).
    if response.hovered() || response.is_pointer_button_down_on() || response.has_focus() {
        let visuals = ui.style().interact(&response);
        ui.painter().rect(
            rect,
            visuals.corner_radius,
            visuals.weak_bg_fill,
            visuals.bg_stroke,
            egui::StrokeKind::Inside,
        );
    }
    (rect, response)
}

/// Icône « tout sélectionner » dans `rect` : un cadre et trois lignes pleines (les lignes
/// des métadonnées, toutes prises ; #384).
pub fn select_all(painter: &Painter, rect: Rect, color: Color32) {
    let (w, h) = (rect.width(), rect.height());
    let p = |x: f32, y: f32| pos2(rect.left() + x * w, rect.top() + y * h);
    painter.rect_stroke(
        rect,
        w * 0.12,
        Stroke::new((w * 0.08).max(1.2), color),
        egui::StrokeKind::Inside,
    );
    for y in [0.3, 0.5, 0.7] {
        painter.rect_filled(
            Rect::from_min_max(p(0.22, y - 0.05), p(0.78, y + 0.05)),
            0.5,
            color,
        );
    }
}

/// Flèche épaisse vers la gauche dans `rect` : prendre toute la ligne (boîte des conflits
/// de notes, issue n° 368).
pub fn take_row_arrow(painter: &Painter, rect: Rect, color: Color32) {
    let (w, h) = (rect.width(), rect.height());
    let p = |x: f32, y: f32| pos2(rect.left() + x * w, rect.top() + y * h);
    painter.add(Shape::convex_polygon(
        vec![p(0.02, 0.5), p(0.48, 0.08), p(0.48, 0.92)],
        color,
        Stroke::NONE,
    ));
    painter.rect_filled(Rect::from_min_max(p(0.44, 0.33), p(0.98, 0.67)), 1.0, color);
}

/// Icône du filtre « en conflit » : le triangle d'avertissement en contour, d'une seule
/// couleur `color` (grise ou à l'accent, comme les autres icônes de filtre).
pub fn conflict_outline(painter: &Painter, rect: Rect, color: Color32) {
    let (w, h) = (rect.width(), rect.height());
    let p = |x: f32, y: f32| pos2(rect.left() + x * w, rect.top() + y * h);
    let stroke = Stroke::new((w * 0.1).max(1.2), color);
    painter.add(Shape::closed_line(
        vec![p(0.5, 0.08), p(0.95, 0.9), p(0.05, 0.9)],
        stroke,
    ));
    painter.line_segment([p(0.5, 0.38), p(0.5, 0.62)], stroke);
    painter.circle_filled(p(0.5, 0.76), w * 0.06, color);
}

/// Signe « notes en désaccord » (issue n° 368) dans `rect` : un triangle d'avertissement
/// orange cerclé de sombre, avec son point d'exclamation.
pub fn conflict_sign(painter: &Painter, rect: Rect) {
    let (w, h) = (rect.width(), rect.height());
    let p = |x: f32, y: f32| pos2(rect.left() + x * w, rect.top() + y * h);
    let triangle = vec![p(0.5, 0.06), p(0.97, 0.92), p(0.03, 0.92)];
    painter.add(Shape::convex_polygon(
        triangle,
        Color32::from_rgb(235, 150, 40),
        Stroke::new(1.5, RIM),
    ));
    let stroke = Stroke::new((w * 0.12).max(1.5), Color32::from_gray(25));
    painter.line_segment([p(0.5, 0.36), p(0.5, 0.64)], stroke);
    painter.circle_filled(p(0.5, 0.78), w * 0.065, Color32::from_gray(25));
}

/// Icône d'une action sur un fichier dans `rect` : crayon (renommer), poubelle (corbeille),
/// dossier (afficher dans le gestionnaire de fichiers), flèche sortant d'un cadre (ouvrir
/// dans l'éditeur externe).
pub fn file_action(painter: &Painter, rect: Rect, action: Action, color: Color32) {
    let (w, h) = (rect.width(), rect.height());
    let p = |x: f32, y: f32| pos2(rect.left() + x * w, rect.top() + y * h);
    let stroke = Stroke::new((w * 0.09).max(1.5), color);
    match action {
        Action::FileRename => {
            // Crayon en diagonale : corps, pointe, et la ligne d'écriture.
            let body = vec![p(0.62, 0.08), p(0.92, 0.38), p(0.42, 0.88), p(0.12, 0.58)];
            painter.add(Shape::closed_line(body, stroke));
            painter.line_segment([p(0.12, 0.58), p(0.0, 1.0)], stroke);
            painter.line_segment([p(0.42, 0.88), p(0.0, 1.0)], stroke);
            painter.line_segment([p(0.52, 0.18), p(0.82, 0.48)], stroke);
        }
        Action::FileDelete => {
            // Poubelle : couvercle, poignée, corps et rainures.
            painter.line_segment([p(0.05, 0.2), p(0.95, 0.2)], stroke);
            painter.add(Shape::line(
                vec![p(0.35, 0.2), p(0.38, 0.05), p(0.62, 0.05), p(0.65, 0.2)],
                stroke,
            ));
            painter.add(Shape::closed_line(
                vec![p(0.15, 0.2), p(0.85, 0.2), p(0.77, 1.0), p(0.23, 1.0)],
                stroke,
            ));
            for x in [0.38, 0.62] {
                painter.line_segment([p(x, 0.38), p(x, 0.84)], stroke);
            }
        }
        Action::Sidecars => {
            // Générer les sidecars : une feuille au coin corné portant une étoile (les
            // notes), et un « + » (création) en bas à droite.
            painter.add(Shape::line(
                vec![
                    p(0.62, 0.62),
                    p(0.62, 0.22),
                    p(0.44, 0.04),
                    p(0.04, 0.04),
                    p(0.04, 0.96),
                    p(0.56, 0.96),
                ],
                stroke,
            ));
            painter.line_segment([p(0.44, 0.04), p(0.44, 0.22)], stroke);
            painter.line_segment([p(0.44, 0.22), p(0.62, 0.22)], stroke);
            star(painter, p(0.33, 0.52), w * 0.22, color);
            painter.line_segment([p(0.8, 0.62), p(0.8, 1.0)], stroke);
            painter.line_segment([p(0.61, 0.81), p(0.99, 0.81)], stroke);
        }
        Action::EmbedNotes | Action::ImportNotes => {
            // Notes dans l'image / relues de l'image : le même cadre (la photo) avec son
            // étoile, et une flèche qui y entre (inscrire) ou qui en sort (relire), pour
            // qu'on voie que l'une est l'inverse de l'autre.
            painter.add(Shape::closed_line(
                vec![p(0.0, 0.36), p(1.0, 0.36), p(1.0, 1.0), p(0.0, 1.0)],
                stroke,
            ));
            star(painter, p(0.5, 0.69), w * 0.25, color);
            painter.line_segment([p(0.5, 0.0), p(0.5, 0.28)], stroke);
            let (tip, back) = if action == Action::EmbedNotes {
                (0.28, 0.12)
            } else {
                (0.0, 0.16)
            };
            painter.line_segment([p(0.32, back), p(0.5, tip)], stroke);
            painter.line_segment([p(0.68, back), p(0.5, tip)], stroke);
        }
        Action::FileReveal => {
            // Dossier : onglet puis corps.
            painter.add(Shape::closed_line(
                vec![
                    p(0.0, 0.12),
                    p(0.38, 0.12),
                    p(0.48, 0.26),
                    p(1.0, 0.26),
                    p(1.0, 0.92),
                    p(0.0, 0.92),
                ],
                stroke,
            ));
            painter.line_segment([p(0.0, 0.4), p(1.0, 0.4)], stroke);
        }
        Action::FileShowInFolder => {
            // Son dossier (depuis « Toutes les photos ») : un dossier et, dedans, une cible
            // (« elle est là »).
            painter.add(Shape::closed_line(
                vec![
                    p(0.0, 0.12),
                    p(0.38, 0.12),
                    p(0.48, 0.26),
                    p(1.0, 0.26),
                    p(1.0, 0.92),
                    p(0.0, 0.92),
                ],
                stroke,
            ));
            let c = p(0.5, 0.6);
            painter.circle_stroke(c, w * 0.2, stroke);
            painter.circle_filled(c, w * 0.07, color);
        }
        Action::FileLocate => {
            // Retrouver son dossier : un dossier et une loupe.
            painter.add(Shape::closed_line(
                vec![
                    p(0.0, 0.12),
                    p(0.38, 0.12),
                    p(0.48, 0.26),
                    p(1.0, 0.26),
                    p(1.0, 0.92),
                    p(0.0, 0.92),
                ],
                stroke,
            ));
            let c = p(0.45, 0.55);
            painter.circle_stroke(c, w * 0.18, stroke);
            painter.line_segment([p(0.58, 0.68), p(0.78, 0.86)], stroke);
        }
        Action::FileCopy => {
            // Deux feuilles décalées : celle de derrière seulement en partie visible.
            painter.add(Shape::line(
                vec![
                    p(0.3, 0.3),
                    p(0.0, 0.3),
                    p(0.0, 1.0),
                    p(0.7, 1.0),
                    p(0.7, 0.7),
                ],
                stroke,
            ));
            painter.add(Shape::closed_line(
                vec![p(0.3, 0.0), p(1.0, 0.0), p(1.0, 0.7), p(0.3, 0.7)],
                stroke,
            ));
        }
        Action::FileMove => {
            // Dossier, et une flèche qui y entre par la gauche.
            painter.add(Shape::line(
                vec![
                    p(0.3, 0.42),
                    p(0.3, 0.12),
                    p(0.6, 0.12),
                    p(0.7, 0.26),
                    p(1.0, 0.26),
                    p(1.0, 0.92),
                    p(0.3, 0.92),
                    p(0.3, 0.72),
                ],
                stroke,
            ));
            painter.line_segment([p(0.0, 0.57), p(0.72, 0.57)], stroke);
            painter.add(Shape::line(
                vec![p(0.52, 0.4), p(0.72, 0.57), p(0.52, 0.74)],
                stroke,
            ));
        }
        Action::Send("plugin.photos.send") => {
            // Photothèque : deux tirages empilés, montagne et soleil sur celui de devant
            // (distinct du partage d'AirDrop).
            painter.add(Shape::line(
                vec![
                    p(0.2, 0.18),
                    p(0.2, 0.02),
                    p(0.98, 0.02),
                    p(0.98, 0.7),
                    p(0.82, 0.7),
                ],
                stroke,
            ));
            painter.add(Shape::closed_line(
                vec![p(0.02, 0.22), p(0.8, 0.22), p(0.8, 0.98), p(0.02, 0.98)],
                stroke,
            ));
            painter.add(Shape::line(
                vec![
                    p(0.08, 0.9),
                    p(0.32, 0.58),
                    p(0.5, 0.78),
                    p(0.6, 0.66),
                    p(0.76, 0.9),
                ],
                stroke,
            ));
            painter.circle_stroke(p(0.6, 0.4), w * 0.07, stroke);
        }
        Action::Send(_) => {
            // Partager (comme macOS) : boîte ouverte en haut, flèche qui en monte.
            painter.add(Shape::line(
                vec![
                    p(0.3, 0.38),
                    p(0.1, 0.38),
                    p(0.1, 0.98),
                    p(0.9, 0.98),
                    p(0.9, 0.38),
                    p(0.7, 0.38),
                ],
                stroke,
            ));
            painter.line_segment([p(0.5, 0.02), p(0.5, 0.68)], stroke);
            painter.add(Shape::line(
                vec![p(0.3, 0.22), p(0.5, 0.02), p(0.7, 0.22)],
                stroke,
            ));
        }
        _ => {
            // Ouvrir ailleurs : cadre ouvert en haut à droite, flèche qui en sort.
            painter.add(Shape::line(
                vec![
                    p(0.45, 0.12),
                    p(0.05, 0.12),
                    p(0.05, 0.95),
                    p(0.88, 0.95),
                    p(0.88, 0.55),
                ],
                stroke,
            ));
            painter.line_segment([p(0.42, 0.58), p(0.98, 0.02)], stroke);
            painter.add(Shape::line(
                vec![p(0.6, 0.02), p(0.98, 0.02), p(0.98, 0.4)],
                stroke,
            ));
        }
    }
}

/// Icône du bandeau de notation dans `rect`, toute en `color` (l'accent quand le bouton
/// est allumé) : flèche (image précédente / suivante), ou étoile suivie d'une flèche
/// (avance automatique).
pub fn bar_icon(painter: &Painter, rect: Rect, action: Action, color: Color32) {
    let (w, h) = (rect.width(), rect.height());
    let p = |x: f32, y: f32| pos2(rect.left() + x * w, rect.top() + y * h);
    let stroke = Stroke::new((w * 0.12).max(1.5), color);
    // Flèches moins hautes que leur case (retour du 18/10/2026 : elles dépassaient les
    // icônes voisines), même angle.
    let chevron = |tip: f32, back: f32| {
        painter.add(Shape::line(
            vec![p(back, 0.22), p(tip, 0.5), p(back, 0.78)],
            stroke,
        ));
    };
    match action {
        // L'image au cran choisi : un cadre et ses aplats (deux masses, l'une pleine,
        // l'autre à demi), séparées par une marche.
        Action::ColoursOnImage => {
            let thin = Stroke::new((w * 0.08).max(1.2), color);
            let frame = Rect::from_min_max(p(0.14, 0.2), p(0.86, 0.8));
            painter.rect_filled(Rect::from_min_max(p(0.14, 0.52), p(0.5, 0.8)), 0.0, color);
            painter.rect_filled(
                Rect::from_min_max(p(0.5, 0.36), p(0.86, 0.8)),
                0.0,
                color.gamma_multiply(0.45),
            );
            painter.rect_stroke(frame, 1.0, thin, egui::StrokeKind::Inside);
        }
        // Photo d'analyse : un cadre coupé en diagonale, « + » en haut, « − » en bas
        // (l'icône habituelle de l'exposition).
        Action::ToggleClipping => {
            let thin = Stroke::new((w * 0.08).max(1.2), color);
            let frame = Rect::from_min_max(p(0.14, 0.14), p(0.86, 0.86));
            painter.rect_stroke(frame, 1.0, thin, egui::StrokeKind::Inside);
            painter.line_segment([p(0.14, 0.86), p(0.86, 0.14)], thin);
            painter.line_segment([p(0.24, 0.34), p(0.44, 0.34)], thin);
            painter.line_segment([p(0.34, 0.24), p(0.34, 0.44)], thin);
            painter.line_segment([p(0.56, 0.66), p(0.76, 0.66)], thin);
        }
        // Carte de netteté : un cadre et des contours en dents de scie.
        Action::TogglePeaking => {
            let thin = Stroke::new((w * 0.08).max(1.2), color);
            let frame = Rect::from_min_max(p(0.14, 0.14), p(0.86, 0.86));
            painter.rect_stroke(frame, 1.0, thin, egui::StrokeKind::Inside);
            painter.add(Shape::line(
                vec![
                    p(0.22, 0.7),
                    p(0.34, 0.4),
                    p(0.46, 0.64),
                    p(0.58, 0.3),
                    p(0.7, 0.58),
                    p(0.78, 0.44),
                ],
                thin,
            ));
        }
        // Collimateur : quatre coins et un point au centre.
        Action::ToggleFocusPoint => {
            let thin = Stroke::new((w * 0.08).max(1.2), color);
            for (x, y, dx, dy) in [
                (0.14, 0.14, 1.0, 1.0),
                (0.86, 0.14, -1.0, 1.0),
                (0.14, 0.86, 1.0, -1.0),
                (0.86, 0.86, -1.0, -1.0),
            ] {
                painter.add(Shape::line(
                    vec![p(x, y + 0.22 * dy), p(x, y), p(x + 0.22 * dx, y)],
                    thin,
                ));
            }
            painter.circle_filled(p(0.5, 0.5), w * 0.08, color);
        }
        // Superposition : un cadre et sa grille des tiers.
        Action::OverlayNext => {
            let thin = Stroke::new((w * 0.06).max(1.0), color);
            let frame = Rect::from_min_max(p(0.14, 0.2), p(0.86, 0.8));
            painter.rect_stroke(frame, 1.0, thin, egui::StrokeKind::Inside);
            for t in [1.0 / 3.0, 2.0 / 3.0] {
                let x = 0.14 + 0.72 * t;
                let y = 0.2 + 0.6 * t;
                painter.line_segment([p(x, 0.2), p(x, 0.8)], thin);
                painter.line_segment([p(0.14, y), p(0.86, y)], thin);
            }
        }
        Action::NavPrev => chevron(0.32, 0.64),
        Action::NavNext => chevron(0.68, 0.36),
        Action::NavUp | Action::NavDown => {
            // Chevron vertical, même taille que ‹ ›.
            let (tip, back) = if action == Action::NavUp {
                (0.32, 0.64)
            } else {
                (0.68, 0.36)
            };
            painter.add(Shape::line(
                vec![p(0.22, back), p(0.5, tip), p(0.78, back)],
                stroke,
            ));
        }
        Action::StackEnterToggle => {
            // Entrer par la première photo : barre et chevron (« au début ») ; allumé
            // quand c'est le choix, éteint : la couverture.
            painter.line_segment([p(0.24, 0.22), p(0.24, 0.78)], stroke);
            chevron(0.5, 0.78);
        }
        Action::FilterRestart => {
            // Repartir du début après un filtre : un entonnoir, et à sa gauche une flèche
            // vers une barre (« ⇤ », au début).
            let thin = Stroke::new(stroke.width * 0.75, color);
            painter.line_segment([p(0.04, 0.3), p(0.04, 0.7)], thin);
            painter.line_segment([p(0.08, 0.5), p(0.4, 0.5)], thin);
            painter.add(Shape::line(
                vec![p(0.2, 0.36), p(0.08, 0.5), p(0.2, 0.64)],
                thin,
            ));
            painter.add(Shape::closed_line(
                vec![p(0.52, 0.22), p(0.98, 0.22), p(0.8, 0.5), p(0.7, 0.5)],
                thin,
            ));
            painter.line_segment([p(0.75, 0.5), p(0.75, 0.8)], thin);
        }
        Action::FilterLock => {
            // Verrouiller les filtres : un cadenas (corps et anse en arc).
            painter.add(Shape::closed_line(
                vec![p(0.22, 0.46), p(0.78, 0.46), p(0.78, 0.88), p(0.22, 0.88)],
                stroke,
            ));
            let arc: Vec<Pos2> = (0..=12)
                .map(|k| {
                    let a = PI * k as f32 / 12.0;
                    p(0.5 - 0.19 * a.cos(), 0.3 - 0.18 * a.sin())
                })
                .collect();
            let mut shackle = vec![p(0.31, 0.46)];
            shackle.extend(arc);
            shackle.push(p(0.69, 0.46));
            painter.add(Shape::line(shackle, stroke));
        }
        Action::DevPrev | Action::DevNext => {
            // Développement précédent / suivant : deux chevrons, comme ‹ › doublés.
            // Symétriques (#240) : chaque chevron large de 0,26, la paire centrée.
            let thin = Stroke::new(stroke.width * 0.8, color);
            let (xs, tip): ([f32; 2], f32) = if action == Action::DevNext {
                ([0.22, 0.52], 0.26)
            } else {
                ([0.78, 0.48], -0.26)
            };
            for x in xs {
                painter.add(Shape::line(
                    vec![p(x, 0.22), p(x + tip, 0.5), p(x, 0.78)],
                    thin,
                ));
            }
        }
        Action::StacksAll => {
            // Piles dépliées : trois feuilles côte à côte.
            for x in [0.0, 0.36, 0.72] {
                let r = Rect::from_min_max(p(x, 0.3), p(x + 0.28, 0.7));
                painter.rect_stroke(r, 1.5, stroke, egui::StrokeKind::Middle);
            }
        }
        Action::StackMode => {
            // Pile : trois feuilles décalées.
            let thin = Stroke::new(stroke.width * 0.7, color);
            for (k, o) in [(0, 0.0), (1, 0.12), (2, 0.24)] {
                let r = Rect::from_min_max(p(0.1 + o, 0.36 - o), p(0.66 + o, 0.9 - o));
                if k == 0 {
                    painter.rect_stroke(r, 2.0, stroke, egui::StrokeKind::Middle);
                } else {
                    painter.line_segment([r.left_top(), r.right_top()], thin);
                    painter.line_segment([r.right_top(), r.right_bottom()], thin);
                }
            }
        }
        Action::Develop => {
            // Développer : un petit diaphragme (cercle et lamelles en hélice).
            let c = rect.center();
            let r = rect.width().min(rect.height()) * 0.45;
            let stroke = Stroke::new((r * 0.16).max(1.2), color);
            painter.circle_stroke(c, r, stroke);
            for k in 0..6 {
                let phi = std::f32::consts::TAU * k as f32 / 6.0 + 0.3;
                let (n, t) = (vec2(phi.cos(), phi.sin()), vec2(-phi.sin(), phi.cos()));
                let base = c + n * r * 0.36;
                let length = (r * r - (r * 0.36).powi(2)).sqrt();
                painter.line_segment([base - t * r * 0.2, base + t * length], stroke);
            }
        }
        Action::ToggleImageInfo => info_icon(painter, rect, color),
        Action::ToggleZoom => {
            // « 1:1 » écrit : chiffres et deux-points sont dans toutes les polices.
            painter.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                "1:1",
                egui::FontId::proportional(h * 0.8),
                color,
            );
        }
        // Retour à la grille (issue n° 193) : la grille de neuf cases.
        Action::Back => grid_fit_icon(painter, rect.shrink(w * 0.05), color),
        Action::Compare => {
            // Comparer : deux cadres côte à côte.
            let thin = Stroke::new(stroke.width * 0.8, color);
            for x in [0.08, 0.54] {
                let frame = Rect::from_min_max(p(x, 0.22), p(x + 0.38, 0.78));
                painter.rect_stroke(frame, w * 0.04, thin, egui::StrokeKind::Middle);
            }
        }
        _ => {
            // Petite étoile à gauche, flèche à droite.
            // Toute l'icône d'une couleur, l'accent quand l'avance est active (retour du
            // 05/11/2026 : comme les interrupteurs de la barre des filtres).
            star(painter, p(0.26, 0.5), w * 0.32, color);
            painter.line_segment([p(0.58, 0.5), p(1.0, 0.5)], stroke);
            painter.add(Shape::line(
                vec![p(0.78, 0.26), p(1.0, 0.5), p(0.78, 0.74)],
                stroke,
            ));
        }
    }
}

/// Pile courante seulement (`f c`, barre des filtres) : une petite pile dans des coins de
/// cadrage, « rien que celle-ci ». Distincte de l'interrupteur des piles (retour du
/// 18/11/2026 : les deux icônes de piles se ressemblaient trop).
pub fn stack_only_icon(painter: &Painter, rect: Rect, color: Color32) {
    let s = rect.width().min(rect.height());
    let stroke = Stroke::new((s * 0.08).max(1.2), color);
    let r = Rect::from_center_size(rect.center(), vec2(s, s) * 0.96);
    let k = s * 0.24;
    for (corner, dx, dy) in [
        (r.left_top(), 1.0, 1.0),
        (r.right_top(), -1.0, 1.0),
        (r.right_bottom(), -1.0, -1.0),
        (r.left_bottom(), 1.0, -1.0),
    ] {
        painter.add(Shape::line(
            vec![
                corner + vec2(0.0, dy * k),
                corner,
                corner + vec2(dx * k, 0.0),
            ],
            stroke,
        ));
    }
    bar_icon(painter, r.shrink(s * 0.16), Action::StackMode, color);
}

/// Avertissement : triangle plein et point d'exclamation évidé (vignette impossible à
/// calculer). Dessiné, pas de glyphe « ⚠ » : la police de l'interface ne l'a pas.
pub fn warning(painter: &Painter, rect: Rect, color: Color32) {
    let s = rect.width().min(rect.height());
    let c = rect.center();
    let h = s * 0.85;
    let w = h * 1.1;
    let top = c + vec2(0.0, -h * 0.5);
    let triangle = vec![top, c + vec2(w * 0.5, h * 0.5), c + vec2(-w * 0.5, h * 0.5)];
    painter.add(Shape::convex_polygon(triangle, color, Stroke::NONE));
    // Point d'exclamation, de la couleur du fond (évidé).
    let hole = Color32::from_black_alpha(200);
    let bar = Stroke::new(h * 0.11, hole);
    painter.line_segment([c + vec2(0.0, -h * 0.17), c + vec2(0.0, h * 0.18)], bar);
    painter.circle_filled(c + vec2(0.0, h * 0.33), h * 0.065, hole);
}

/// Icône de recadrage : deux équerres croisées (badge des versions dans la grille).
pub fn crop_icon(painter: &Painter, rect: Rect, color: Color32) {
    let s = rect.width().min(rect.height());
    let stroke = Stroke::new((s * 0.13).max(1.2), color);
    let (min, max) = (rect.min, rect.max);
    let k = s * 0.22;
    // Équerre du haut à gauche, qui dépasse en haut et à gauche.
    painter.add(Shape::line(
        vec![
            pos2(min.x + k, min.y),
            pos2(min.x + k, max.y - k),
            pos2(max.x, max.y - k),
        ],
        stroke,
    ));
    // Équerre du bas à droite.
    painter.add(Shape::line(
        vec![
            pos2(min.x, min.y + k),
            pos2(max.x - k, min.y + k),
            pos2(max.x - k, max.y),
        ],
        stroke,
    ));
}

/// Disquette (enregistrer) dans `rect` : contour au coin haut droit coupé, volet en
/// haut, étiquette en bas.
pub fn floppy(painter: &Painter, rect: Rect, color: Color32) {
    let s = rect.width().min(rect.height());
    let rect = Rect::from_center_size(rect.center(), vec2(s, s));
    let stroke = Stroke::new((s * 0.11).max(1.2), color);
    let (min, max) = (rect.min, rect.max);
    let cut = s * 0.22;
    painter.add(Shape::closed_line(
        vec![
            min,
            pos2(max.x - cut, min.y),
            pos2(max.x, min.y + cut),
            max,
            pos2(min.x, max.y),
        ],
        stroke,
    ));
    // Volet métallique, en haut.
    painter.rect_filled(
        Rect::from_min_max(
            pos2(min.x + s * 0.25, min.y),
            pos2(max.x - s * 0.32, min.y + s * 0.3),
        ),
        0.0,
        color,
    );
    // Étiquette, en bas.
    painter.rect_stroke(
        Rect::from_min_max(
            pos2(min.x + s * 0.2, min.y + s * 0.55),
            pos2(max.x - s * 0.2, max.y),
        ),
        0.0,
        stroke,
        egui::StrokeKind::Inside,
    );
}

/// Sens de l'ordre : flèche vers le bas (décroissant) ou vers le haut (croissant), avec
/// trois traits de longueur croissante à côté (comme les icônes de tri habituelles).
pub fn sort_arrow(painter: &Painter, rect: Rect, descending: bool, color: Color32) {
    let s = rect.width().min(rect.height());
    let rect = Rect::from_center_size(rect.center(), vec2(s, s));
    let stroke = Stroke::new((s * 0.1).max(1.2), color);
    let x = rect.left() + s * 0.25;
    let (top, bottom) = (rect.top() + s * 0.12, rect.bottom() - s * 0.12);
    painter.line_segment([pos2(x, top), pos2(x, bottom)], stroke);
    let (tip, back) = if descending {
        (bottom, bottom - s * 0.22)
    } else {
        (top, top + s * 0.22)
    };
    painter.line_segment([pos2(x, tip), pos2(x - s * 0.18, back)], stroke);
    painter.line_segment([pos2(x, tip), pos2(x + s * 0.18, back)], stroke);
    // Traits : du plus court au plus long dans le sens de l'ordre.
    for i in 0..3 {
        let y = rect.top() + s * (0.25 + 0.25 * i as f32);
        let len = s * 0.18 * (if descending { 3 - i } else { i + 1 }) as f32;
        let left = rect.left() + s * 0.5;
        painter.line_segment([pos2(left, y), pos2(left + len, y)], stroke);
    }
}

/// Copier : deux feuilles décalées, celle de devant pleine du fond (`back`).
pub fn copy_icon(painter: &Painter, rect: Rect, color: Color32, back: Color32) {
    let s = rect.width().min(rect.height());
    let rect = Rect::from_center_size(rect.center(), vec2(s, s));
    let stroke = Stroke::new((s * 0.1).max(1.2), color);
    let sheet = vec2(s * 0.62, s * 0.72);
    let behind = Rect::from_min_size(rect.min, sheet);
    let front = Rect::from_min_size(rect.max - sheet, sheet);
    painter.rect_stroke(behind, s * 0.08, stroke, egui::StrokeKind::Inside);
    painter.rect_filled(front, s * 0.08, back);
    painter.rect_stroke(front, s * 0.08, stroke, egui::StrokeKind::Inside);
}

/// Couleur d'accent du thème (fond de sélection d'egui) : ce qui est allumé, choisi.
pub fn accent(ctx: &egui::Context) -> Color32 {
    ctx.global_style().visuals.selection.bg_fill
}

/// Accent bien visible sur le fond du thème (icône allumée sur l'histogramme, nombre de
/// résultats, cadre de dépôt) : l'accent lui-même s'il tranche (clair sur sombre, foncé
/// sur clair), sinon sa variante contrastée (le texte de la sélection).
pub fn accent_bright(visuals: &egui::Visuals) -> Color32 {
    let accent = visuals.selection.bg_fill;
    if visuals.dark_mode == crate::settings::is_light(accent) {
        accent
    } else {
        visuals.selection.stroke.color
    }
}

/// Accent pour un trait ou une petite forme sur le fond (étoiles, anneau d'une couleur
/// choisie) : en thème clair, le fond de sélection est trop pâle sur du blanc, on prend
/// sa variante foncée (le texte de la sélection d'egui). Un accent réglé foncé
/// (`accent_light`) se voit déjà sur du blanc : gardé tel quel.
pub fn accent_mark(ctx: &egui::Context) -> Color32 {
    let style = ctx.global_style();
    if style.visuals.dark_mode || !crate::settings::is_light(style.visuals.selection.bg_fill) {
        style.visuals.selection.bg_fill
    } else {
        style.visuals.selection.stroke.color
    }
}

/// Couleur des étoiles sur la pastille sombre des vignettes (tous thèmes) :
/// `[gui.colors] stars`, sinon l'accent éclairci, le bleu foncé de l'accent ne s'y
/// lisait pas.
pub fn chip_star_color(ctx: &egui::Context, colors: &Colors) -> Color32 {
    colors
        .stars
        .resolve(accent(ctx).lerp_to_gamma(Color32::WHITE, 0.4))
}

/// Couleur des étoiles : `[gui.colors] stars`, sinon l'accent du thème.
pub fn star_color(ctx: &egui::Context, colors: &Colors) -> Color32 {
    colors.stars.resolve(accent_mark(ctx))
}

/// Balai (effacer une liste) dans `rect` : manche en diagonale, ligature, puis brins en
/// éventail vers le bas à gauche.
pub fn broom(painter: &Painter, rect: Rect, color: Color32) {
    let s = rect.width().min(rect.height());
    let o = rect.center() - vec2(s, s) / 2.0;
    let p = |x: f32, y: f32| o + vec2(x * s, y * s);
    let stroke = Stroke::new((s * 0.11).max(1.2), color);
    painter.add(Shape::line_segment([p(0.95, 0.05), p(0.52, 0.48)], stroke));
    // Ligature, perpendiculaire au manche.
    painter.add(Shape::line_segment([p(0.36, 0.46), p(0.54, 0.64)], stroke));
    // Brins : de la ligature vers une base plus large.
    let thin = Stroke::new((s * 0.08).max(1.0), color);
    for i in 0..5 {
        let t = i as f32 / 4.0;
        let from = p(0.38 + 0.14 * t, 0.48 + 0.14 * t);
        let to = p(0.02 + 0.42 * t, 0.56 + 0.42 * t);
        painter.add(Shape::line_segment([from, to], thin));
    }
}

/// Combinaison des couleurs du filtre : ∧ (toutes, `all`) ou ∨ (l'une) ; dessinés en
/// traits (les polices d'egui n'ont pas ces signes ; 12/11/2026).
pub fn and_or(painter: &Painter, rect: Rect, all: bool, color: Color32) {
    // De la taille du « ≥ » devant les étoiles (retour du 12/11/2026 : d'abord la moitié
    // du bouton, trop grand à côté).
    let side = rect.width();
    let r = Rect::from_center_size(rect.center(), vec2(side * 0.28, side * 0.32));
    let stroke = Stroke::new((side * 0.06).max(1.0), color);
    let (top, bottom) = if all {
        (r.center_top(), [r.left_bottom(), r.right_bottom()])
    } else {
        (r.center_bottom(), [r.left_top(), r.right_top()])
    };
    painter.line_segment([bottom[0], top], stroke);
    painter.line_segment([top, bottom[1]], stroke);
}

/// Comparaison du filtre des étoiles (≥, =, ≤), dessinée en traits comme [`and_or`], à
/// sa taille (#447 : un bouton comme les autres de la barre des filtres).
pub fn stars_op(painter: &Painter, rect: Rect, op: tri::notes::StarsOp, color: Color32) {
    use tri::notes::StarsOp;
    let side = rect.width();
    let r = Rect::from_center_size(rect.center(), vec2(side * 0.28, side * 0.32));
    let stroke = Stroke::new((side * 0.06).max(1.0), color);
    let y = |t: f32| r.top() + r.height() * t;
    match op {
        StarsOp::Exactly => {
            for t in [0.3, 0.7] {
                painter.line_segment([pos2(r.left(), y(t)), pos2(r.right(), y(t))], stroke);
            }
        }
        StarsOp::AtLeast | StarsOp::AtMost => {
            // Chevron dans le haut, trait plein dessous.
            let (open, tip) = if op == StarsOp::AtLeast {
                (r.left(), r.right())
            } else {
                (r.right(), r.left())
            };
            painter.line_segment([pos2(open, y(0.0)), pos2(tip, y(0.35))], stroke);
            painter.line_segment([pos2(tip, y(0.35)), pos2(open, y(0.7))], stroke);
            painter.line_segment([pos2(r.left(), y(1.0)), pos2(r.right(), y(1.0))], stroke);
        }
    }
}

/// Flèche circulaire (actualiser) dans `rect` : arc de cercle ouvert en haut à droite,
/// pointe de flèche au bout.
pub fn refresh(painter: &Painter, rect: Rect, color: Color32) {
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.45;
    let stroke = Stroke::new((r * 0.24).max(1.5), color);
    // De -60° à 240° (sens horaire à l'écran : y vers le bas).
    let (start, end) = (-PI / 3.0, 4.0 * PI / 3.0);
    let steps = 28;
    let points: Vec<Pos2> = (0..=steps)
        .map(|i| {
            let t = start + (end - start) * i as f32 / steps as f32;
            c + vec2(t.cos(), t.sin()) * r
        })
        .collect();
    let tip = points[0];
    painter.add(Shape::line(points, stroke));
    // Pointe : tangente au début de l'arc, vers le haut.
    let dir = vec2(start.sin(), -start.cos());
    let side = vec2(-dir.y, dir.x);
    let h = r * 0.8;
    let head = vec![
        tip + dir * h * 0.35,
        tip - dir * h * 0.65 + side * h * 0.7,
        tip - dir * h * 0.65 - side * h * 0.7,
    ];
    painter.add(Shape::convex_polygon(head, color, Stroke::NONE));
}

/// Sous-dossiers dans `rect` : un dossier en haut, relié par une arborescence à trois
/// dossiers plus petits en dessous.
pub fn subfolders(painter: &Painter, rect: Rect, color: Color32) {
    let (w, h) = (rect.width(), rect.height());
    let p = |x: f32, y: f32| pos2(rect.left() + x * w, rect.top() + y * h);
    let stroke = Stroke::new((w * 0.07).max(1.0), color);
    // Un dossier plein (onglet et corps), coin haut gauche (x, y), largeur `s` et hauteur
    // `t` (en fraction de `rect`).
    let folder = |x: f32, y: f32, s: f32, t: f32| {
        painter.add(Shape::convex_polygon(
            vec![
                p(x, y),
                p(x + s * 0.4, y),
                p(x + s * 0.5, y + t * 0.2),
                p(x + s, y + t * 0.2),
                p(x + s, y + t),
                p(x, y + t),
            ],
            color,
            Stroke::NONE,
        ));
    };
    folder(0.25, 0.0, 0.5, 0.38);
    for x in [0.0, 0.36, 0.72] {
        folder(x, 0.74, 0.28, 0.26);
    }
    // Tige sous le parent, barre, et une descente vers chaque petit dossier.
    painter.line_segment([p(0.5, 0.38), p(0.5, 0.74)], stroke);
    painter.add(Shape::line(
        vec![p(0.14, 0.74), p(0.14, 0.56), p(0.86, 0.56), p(0.86, 0.74)],
        stroke,
    ));
}

/// Serveur réseau dans `rect` : deux tiroirs d'un boîtier, chacun avec son voyant.
pub fn server(painter: &Painter, rect: Rect, color: Color32) {
    let (w, h) = (rect.width(), rect.height());
    let stroke = Stroke::new((w * 0.08).max(1.2), color);
    for top in [0.08, 0.54] {
        let drawer = Rect::from_min_size(
            pos2(rect.left() + w * 0.05, rect.top() + h * top),
            vec2(w * 0.9, h * 0.38),
        );
        painter.rect_stroke(drawer, 2.0, stroke, egui::StrokeKind::Inside);
        painter.circle_filled(
            pos2(drawer.right() - w * 0.2, drawer.center().y),
            w * 0.07,
            color,
        );
    }
}

/// Triangle d'une branche d'arborescence, dans `rect` : vers le bas si `open`, sinon vers
/// la droite (dessiné : « ▶ » manque dans la police d'egui).
pub fn disclosure(painter: &Painter, rect: Rect, open: bool, color: Color32) {
    let c = rect.center();
    let r = rect.width() * 0.25;
    let points = if open {
        vec![
            c + vec2(-r, -r * 0.6),
            c + vec2(r, -r * 0.6),
            c + vec2(0.0, r * 0.7),
        ]
    } else {
        vec![
            c + vec2(-r * 0.6, -r),
            c + vec2(r * 0.7, 0.0),
            c + vec2(-r * 0.6, r),
        ]
    };
    painter.add(Shape::convex_polygon(points, color, Stroke::NONE));
}

/// Icône « replier » d'une pile de développements dépliée (31/10/2026) : un chevron vers
/// le haut au-dessus d'un trait, les vignettes qui remontent sous la couverture ; le
/// dessin seul, dans la couleur du texte (retour du même soir).
pub fn fold(painter: &Painter, rect: Rect, color: Color32) {
    let c = rect.center();
    let r = rect.width() * 0.28;
    // Trait fin, comme la bobine (retour du 31/10/2026 : trop gras).
    let stroke = Stroke::new((rect.width() * 0.06).max(1.0), color);
    painter.line_segment([c + vec2(-r, -r * 0.15), c + vec2(0.0, -r * 0.85)], stroke);
    painter.line_segment([c + vec2(0.0, -r * 0.85), c + vec2(r, -r * 0.15)], stroke);
    painter.line_segment([c + vec2(-r, r * 0.6), c + vec2(r, r * 0.6)], stroke);
}

/// Côté d'un panneau, pour [`panel`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// Gauche (dossiers).
    Left,
    /// Droite (métadonnées).
    Right,
    /// Haut (barre de filtres).
    Top,
    /// Bas (bandeau de notation).
    Bottom,
}

/// Icône d'un panneau dans `rect` : une fenêtre (cadre) et la bande du panneau, pleine s'il
/// est affiché, en contour sinon.
pub fn panel(painter: &Painter, rect: Rect, side: Side, shown: bool, color: Color32) {
    let frame = rect.shrink(rect.width() * 0.18);
    let stroke = Stroke::new(1.2, color);
    painter.rect_stroke(frame, 1.5, stroke, egui::StrokeKind::Inside);
    let band = match side {
        Side::Left => Rect::from_min_max(
            frame.min,
            pos2(frame.min.x + frame.width() * 0.32, frame.max.y),
        ),
        Side::Right => Rect::from_min_max(
            pos2(frame.max.x - frame.width() * 0.32, frame.min.y),
            frame.max,
        ),
        Side::Top => Rect::from_min_max(
            frame.min,
            pos2(frame.max.x, frame.min.y + frame.height() * 0.3),
        ),
        Side::Bottom => Rect::from_min_max(
            pos2(frame.min.x, frame.max.y - frame.height() * 0.3),
            frame.max,
        ),
    };
    if shown {
        painter.rect_filled(band, 1.0, color);
    } else {
        painter.rect_stroke(band, 1.0, stroke, egui::StrokeKind::Inside);
    }
}

/// Icône « décharger » dans `rect` : flèche vers le bas au-dessus d'un bac.
pub fn offload(painter: &Painter, rect: Rect, color: Color32) {
    let c = rect.center();
    let r = rect.width() * 0.3;
    let stroke = Stroke::new(1.6, color);
    painter.line_segment([c + vec2(0.0, -r), c + vec2(0.0, r * 0.35)], stroke);
    painter.add(Shape::convex_polygon(
        vec![
            c + vec2(-r * 0.45, r * 0.05),
            c + vec2(r * 0.45, r * 0.05),
            c + vec2(0.0, r * 0.55),
        ],
        color,
        Stroke::NONE,
    ));
    painter.line(
        vec![
            c + vec2(-r, r * 0.35),
            c + vec2(-r, r * 0.8),
            c + vec2(r, r * 0.8),
            c + vec2(r, r * 0.35),
        ],
        stroke,
    );
}

/// Icône « éjecter » dans `rect` : triangle pointe en haut sur une barre.
pub fn eject(painter: &Painter, rect: Rect, color: Color32) {
    let c = rect.center();
    let r = rect.width() * 0.3;
    painter.add(Shape::convex_polygon(
        vec![
            c + vec2(0.0, -r),
            c + vec2(r, r * 0.2),
            c + vec2(-r, r * 0.2),
        ],
        color,
        Stroke::NONE,
    ));
    painter.rect_filled(
        Rect::from_min_max(c + vec2(-r, r * 0.45), c + vec2(r, r * 0.75)),
        0.0,
        color,
    );
}

/// Contrôles de notation cliquables (bandeau de notation, menu du clic droit) : drapeaux,
/// étoiles, couleurs, actifs en couleur, les autres estompés. Renvoie l'action cliquée,
/// la même que celle du clavier, sauf l'étoile posée, qui recliquée remet à zéro (le
/// drapeau recliqué reste) ; une couleur s'ajoute ou se retire. Bulle de chaque contrôle :
/// `tip` (libellé et raccourcis, demandé le 22/10/2026).
pub fn controls(
    ui: &mut Ui,
    notes: &Notes,
    colors: &Colors,
    size: f32,
    tip: &dyn Fn(Action) -> String,
) -> Option<Action> {
    let mut clicked = flag_controls(ui, notes, colors, size, tip);
    ui.add_space(size * 0.5);
    // Une étoile / une couleur de moins et de plus de part et d'autre (25/11/2026), comme
    // `m h` / `m l` et `m j` / `m k`.
    clicked = step_control(ui, size, Action::StarsStep(false), tip).or(clicked);
    clicked = star_controls(ui, notes, colors, size, tip).or(clicked);
    clicked = step_control(ui, size, Action::StarsStep(true), tip).or(clicked);
    ui.add_space(size * 0.5);
    clicked = step_control(ui, size, Action::ColorStep(false), tip).or(clicked);
    clicked = color_controls(ui, notes, colors, size, tip).or(clicked);
    step_control(ui, size, Action::ColorStep(true), tip).or(clicked)
}

/// Chevron ‹ ou › d'un pas de note ([`Action::StarsStep`], [`Action::ColorStep`]) : un
/// demi-carré, pour ne pas allonger la barre.
fn step_control(
    ui: &mut Ui,
    size: f32,
    action: Action,
    tip: &dyn Fn(Action) -> String,
) -> Option<Action> {
    let up = matches!(action, Action::StarsStep(true) | Action::ColorStep(true));
    let (rect, response) = ui.allocate_exact_size(vec2(size * 0.55, size), Sense::click());
    let label = action.label();
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &label));
    let response = response
        .on_hover_text(tip(action))
        .on_hover_cursor(CursorIcon::PointingHand);
    if response.hovered() {
        let fill = ui.visuals().widgets.hovered.weak_bg_fill;
        ui.painter().rect_filled(rect.expand(2.0), 4.0, fill);
    }
    let color = ui.style().interact(&response).fg_stroke.color;
    chevron(ui.painter(), rect, up, color);
    response.clicked().then_some(action)
}

/// Chevron horizontal dans `rect` : vers la droite (`right`, ›) ou la gauche (‹).
pub fn chevron(painter: &Painter, rect: Rect, right: bool, color: Color32) {
    let (w, h) = (rect.width() * 0.32, rect.height() * 0.42);
    let c = rect.center();
    let (open, tip) = if right {
        (c.x - w / 2.0, c.x + w / 2.0)
    } else {
        (c.x + w / 2.0, c.x - w / 2.0)
    };
    let stroke = Stroke::new((rect.height() * 0.08).max(1.2), color);
    painter.line_segment([pos2(open, c.y - h / 2.0), pos2(tip, c.y)], stroke);
    painter.line_segment([pos2(tip, c.y), pos2(open, c.y + h / 2.0)], stroke);
}

/// « Au plus haut » ([`Action::FilterStarsTop`], [`Action::FilterColorTop`]) : une flèche
/// qui monte jusqu'à un trait, comme ⤒.
pub fn to_top(painter: &Painter, rect: Rect, color: Color32) {
    let side = rect.width();
    let stroke = Stroke::new((side * 0.07).max(1.2), color);
    let c = rect.center();
    let (top, bottom, half) = (c.y - side * 0.26, c.y + side * 0.28, side * 0.2);
    painter.line_segment([pos2(c.x - half, top), pos2(c.x + half, top)], stroke);
    let head = top + side * 0.1;
    painter.line_segment([pos2(c.x, head), pos2(c.x, bottom)], stroke);
    painter.line_segment(
        [pos2(c.x - half * 0.8, head + half * 0.8), pos2(c.x, head)],
        stroke,
    );
    painter.line_segment(
        [pos2(c.x + half * 0.8, head + half * 0.8), pos2(c.x, head)],
        stroke,
    );
}

/// Les mieux notées ([`Action::FilterStarsTop`]) ou la meilleure couleur
/// ([`Action::FilterColorTop`]), groupées avec le cadenas (retour du 13/12/2026) : la
/// flèche ⤒ à gauche, et en haut à droite une petite étoile ou une petite pastille (le
/// coin bas-droit reste au petit dossier, [`small_folder`]).
pub fn top_of(painter: &Painter, rect: Rect, stars: bool, color: Color32) {
    let side = rect.width();
    let arrow = Rect::from_center_size(
        pos2(rect.left() + side * 0.36, rect.center().y),
        vec2(side * 0.8, side * 0.8),
    );
    to_top(painter, arrow, color);
    let mark = pos2(rect.left() + side * 0.74, rect.top() + side * 0.3);
    if stars {
        star(painter, mark, side * 0.2, color);
    } else {
        painter.circle_filled(mark, side * 0.14, color);
    }
}

/// Un petit dossier dans le coin bas-droit de `rect` (« les mieux notées » de chaque
/// dossier, 28/11/2026).
pub fn small_folder(painter: &Painter, rect: Rect, color: Color32) {
    let side = rect.width() * 0.36;
    let body = Rect::from_min_size(
        pos2(rect.right() - side, rect.bottom() - side * 0.75),
        vec2(side, side * 0.75),
    );
    let tab = Rect::from_min_size(
        body.left_top() - vec2(0.0, side * 0.18),
        vec2(side * 0.45, side * 0.2),
    );
    painter.rect_filled(tab, 1.0, color);
    painter.rect_filled(body, 1.5, color);
}

/// Un contrôle de notation : son carré et vrai s'il est cliqué.
fn control_cell(
    ui: &mut Ui,
    size: f32,
    action: Action,
    tip: &dyn Fn(Action) -> String,
) -> (Rect, bool) {
    let (rect, response) = clickable_named(ui, size, &action.label(), &tip(action));
    (rect, response.clicked())
}

/// Les trois drapeaux ([`controls`], et le sélecteur d'une vignette : #257).
pub fn flag_controls(
    ui: &mut Ui,
    notes: &Notes,
    colors: &Colors,
    size: f32,
    tip: &dyn Fn(Action) -> String,
) -> Option<Action> {
    let strong = ui.visuals().strong_text_color();
    let mut clicked = None;
    let cell = |ui: &mut Ui, action: Action| control_cell(ui, size, action, tip);
    // Drapeau : trois contrôles, comme les touches Maj+P / Maj+X / Maj+U. Recliquer le
    // drapeau posé ne le retire pas (retour du 17/10/2026 : un double clic involontaire
    // effaçait une note).
    for (flag, color) in [
        (Flag::Accepted, colors.accepted),
        (Flag::Rejected, colors.rejected),
    ] {
        let action = Action::Flag(flag);
        let (rect, hit) = cell(ui, action);
        // Non choisi : la même couleur, fondue, comme les pastilles de couleur.
        let (fill, glyph) = if notes.flag == flag {
            (Color32::from(color), Color32::WHITE)
        } else {
            (
                Color32::from(color).gamma_multiply(FADED),
                Color32::WHITE.gamma_multiply(FADED),
            )
        };
        badge_with_glyph(
            ui.painter(),
            rect.center(),
            size * 0.45,
            flag == Flag::Accepted,
            fill,
            glyph,
        );
        if hit {
            clicked = Some(action);
        }
    }
    let action = Action::Flag(Flag::None);
    let (rect, hit) = cell(ui, action);
    let ring = if notes.flag == Flag::None {
        strong
    } else {
        strong.gamma_multiply(FADED)
    };
    // De la taille des deux pastilles (retour du 31/10/2026 : il paraissait plus grand).
    neutral_ring(ui.painter(), rect.center(), size * 0.45, ring);
    if hit {
        clicked = Some(action);
    }
    clicked
}

/// Les cinq étoiles ([`controls`], et le sélecteur d'une vignette : #257).
pub fn star_controls(
    ui: &mut Ui,
    notes: &Notes,
    colors: &Colors,
    size: f32,
    tip: &dyn Fn(Action) -> String,
) -> Option<Action> {
    let weak = ui.visuals().weak_text_color();
    let mut clicked = None;
    let cell = |ui: &mut Ui, action: Action| control_cell(ui, size, action, tip);
    // Étoiles : recliquer l'étoile posée remet à zéro, comme le filtre des étoiles
    // (retour du 21/10/2026 : à la souris, pas de double clic involontaire à craindre ;
    // le contrôle « ⊘ » est retiré). Au clavier, la touche 0 seule remet à zéro.
    for n in 1..=5u8 {
        let action = Action::Stars(n);
        let (rect, hit) = cell(ui, action);
        let action = if n == notes.stars {
            Action::Stars(0)
        } else {
            action
        };
        let fill = if n <= notes.stars {
            star_color(ui.ctx(), colors)
        } else {
            weak
        };
        star(ui.painter(), rect.center(), size / 2.0, fill);
        if hit {
            clicked = Some(action);
        }
    }
    clicked
}

/// Les cinq couleurs ([`controls`], et le sélecteur d'une vignette : #257).
pub fn color_controls(
    ui: &mut Ui,
    notes: &Notes,
    colors: &Colors,
    size: f32,
    tip: &dyn Fn(Action) -> String,
) -> Option<Action> {
    let mut clicked = None;
    let cell = |ui: &mut Ui, action: Action| control_cell(ui, size, action, tip);
    for color in Color::ALL {
        let action = Action::Color(color);
        let (rect, hit) = cell(ui, action);
        // Posée : pleine ; sinon plus petite et fondue. Plus de cercle d'accent autour de
        // la couleur posée (retour du 31/10/2026 : les étoiles et les drapeaux n'en ont
        // pas, le fondu suffit).
        color_dot(
            ui.painter(),
            rect.center(),
            size,
            color_of(colors, color),
            notes.has_color(color),
        );
        if hit {
            clicked = Some(action);
        }
    }
    clicked
}

/// Œil (dossier surveillé, #561) : une amande et sa pupille.
pub fn eye(painter: &Painter, rect: Rect, color: Color32) {
    let stroke = Stroke::new((rect.width() / 12.0).max(1.0), color);
    let (c, w, h) = (rect.center(), rect.width() * 0.48, rect.height() * 0.28);
    let arc = |up: f32| -> Vec<Pos2> {
        (0..=12)
            .map(|k| {
                let t = k as f32 / 12.0;
                let x = c.x - w + 2.0 * w * t;
                let y = c.y + up * h * (1.0 - (2.0 * t - 1.0).powi(2));
                pos2(x, y)
            })
            .collect()
    };
    painter.add(Shape::line(arc(-1.0), stroke));
    painter.add(Shape::line(arc(1.0), stroke));
    painter.circle_filled(c, rect.width() * 0.13, color);
}

/// Mode léger d'un dossier (#597) : une plume (deux courbes et la tige). `cut` : barrée,
/// le dossier sort du mode léger.
pub fn feather(painter: &Painter, rect: Rect, color: Color32, cut: bool) {
    let s = rect.width().min(rect.height());
    let p = |x: f32, y: f32| rect.center() + vec2((x - 0.5) * s, (y - 0.5) * s);
    let stroke = Stroke::new((s / 12.0).max(1.0), color);
    let (tip, base) = (p(0.84, 0.12), p(0.3, 0.66));
    let side = |bulge: f32| -> Vec<Pos2> {
        let ctrl = p(0.57 + bulge, 0.39 + bulge);
        (0..=12)
            .map(|k| {
                let t = k as f32 / 12.0;
                let a = base.lerp(ctrl, t);
                let b = ctrl.lerp(tip, t);
                a.lerp(b, t)
            })
            .collect()
    };
    painter.add(Shape::line(side(0.24), stroke));
    painter.add(Shape::line(side(-0.24), stroke));
    painter.line_segment([p(0.14, 0.86), tip], stroke);
    if cut {
        painter.line_segment([p(0.1, 0.1), p(0.9, 0.9)], stroke);
    }
}

/// Ciseaux (galerie de la carte, #600 : couper entre deux photos) : deux anneaux en bas à
/// gauche, deux lames croisées vers le haut à droite.
pub fn scissors(painter: &Painter, rect: Rect, color: Color32) {
    let s = rect.width().min(rect.height());
    let p = |x: f32, y: f32| rect.center() + vec2((x - 0.5) * s, (y - 0.5) * s);
    let stroke = Stroke::new((s / 11.0).max(1.2), color);
    let r = 0.11;
    // Les deux lames passent par le pivot, chacune depuis son anneau.
    let pivot = (0.52, 0.48);
    for ring in [(0.18, 0.64), (0.36, 0.82)] {
        painter.circle_stroke(p(ring.0, ring.1), r * s, stroke);
        let (dx, dy) = (pivot.0 - ring.0, pivot.1 - ring.1);
        let len = (dx * dx + dy * dy).sqrt();
        let start = (ring.0 + dx / len * r, ring.1 + dy / len * r);
        let tip = (pivot.0 + dx * 1.15, pivot.1 + dy * 1.15);
        painter.line_segment([p(start.0, start.1), p(tip.0, tip.1)], stroke);
    }
    painter.circle_filled(p(pivot.0, pivot.1), s * 0.05, color);
}

/// Tube de colle (galerie de la carte, #600 : recoller deux séances) : le tube couché, son
/// bec, une goutte dessous.
pub fn glue(painter: &Painter, rect: Rect, color: Color32) {
    let s = rect.width().min(rect.height());
    let p = |x: f32, y: f32| rect.center() + vec2((x - 0.5) * s, (y - 0.5) * s);
    let stroke = Stroke::new((s / 12.0).max(1.2), color);
    let body = Rect::from_min_max(p(0.14, 0.3), p(0.6, 0.56));
    painter.rect_stroke(body, s * 0.06, stroke, egui::StrokeKind::Middle);
    painter.line_segment([p(0.08, 0.27), p(0.08, 0.59)], stroke);
    painter.add(Shape::convex_polygon(
        vec![p(0.6, 0.35), p(0.74, 0.4), p(0.74, 0.46), p(0.6, 0.51)],
        Color32::TRANSPARENT,
        stroke,
    ));
    painter.line_segment([p(0.74, 0.43), p(0.88, 0.43)], stroke);
    painter.add(Shape::convex_polygon(
        vec![p(0.86, 0.56), p(0.92, 0.7), p(0.86, 0.76), p(0.8, 0.7)],
        color,
        Stroke::NONE,
    ));
}

/// ◐ : un dossier en partie dans « Toutes les photos » (des sous-dossiers pas vus,
/// 26/11/2026).
pub fn half_seen(painter: &Painter, rect: Rect, color: Color32) {
    let s = rect.width().min(rect.height());
    let (c, r) = (rect.center(), s * 0.3);
    painter.circle_stroke(c, r, Stroke::new((s / 11.0).max(1.2), color));
    let half: Vec<Pos2> = (0..=16)
        .map(|k| {
            let a = FRAC_PI_2 + PI * k as f32 / 16.0;
            c + vec2(a.cos(), -a.sin()) * r
        })
        .collect();
    painter.add(Shape::convex_polygon(half, color, Stroke::NONE));
}

/// Ensemble vide (∅) : un dossier sorti de « Toutes les photos » (idée de l'utilisateur,
/// 26/11/2026 : ni un œil barré, qui ferait « dossier caché », ni un ∀ barré, peu clair).
pub fn empty_set(painter: &Painter, rect: Rect, color: Color32) {
    let s = rect.width().min(rect.height());
    let p = |x: f32, y: f32| rect.center() + vec2((x - 0.5) * s, (y - 0.5) * s);
    let stroke = Stroke::new((s / 11.0).max(1.2), color);
    painter.circle_stroke(rect.center(), s * 0.3, stroke);
    painter.line_segment([p(0.2, 0.84), p(0.8, 0.16)], stroke);
}

/// Photo fendue (filtre « illisibles », 26/11/2026 : le triangle d'avertissement se
/// confondait avec celui de « En conflit ») : un cadre et sa montagne, coupés par une
/// fissure en zigzag.
pub fn broken_image(painter: &Painter, rect: Rect, color: Color32) {
    let s = rect.width().min(rect.height());
    let p = |x: f32, y: f32| rect.center() + vec2((x - 0.5) * s, (y - 0.5) * s);
    let stroke = Stroke::new((s / 10.0).max(1.2), color);
    // Les deux moitiés du cadre, écartées par la fissure.
    painter.add(egui::Shape::line(
        vec![p(0.46, 0.14), p(0.1, 0.14), p(0.1, 0.86), p(0.4, 0.86)],
        stroke,
    ));
    painter.add(egui::Shape::line(
        vec![p(0.62, 0.14), p(0.9, 0.14), p(0.9, 0.86), p(0.56, 0.86)],
        stroke,
    ));
    // La fissure, en zigzag du haut en bas.
    painter.add(egui::Shape::line(
        vec![p(0.54, 0.08), p(0.42, 0.4), p(0.6, 0.6), p(0.48, 0.92)],
        stroke,
    ));
    // Une montagne, pour dire « photo ».
    painter.add(egui::Shape::line(
        vec![p(0.1, 0.7), p(0.24, 0.5), p(0.38, 0.68)],
        stroke,
    ));
}

/// Filtre « analysées » (27/11/2026) : une photo (cadre et montagne) marquée d'une
/// coche, ses analyses faites ; distincte de la photo fendue des illisibles.
pub fn analysed(painter: &Painter, rect: Rect, color: Color32) {
    let s = rect.width().min(rect.height());
    let p = |x: f32, y: f32| rect.center() + vec2((x - 0.5) * s, (y - 0.5) * s);
    let stroke = Stroke::new((s / 10.0).max(1.2), color);
    // Le cadre, ouvert en bas à droite pour la coche.
    painter.add(egui::Shape::line(
        vec![
            p(0.52, 0.8),
            p(0.06, 0.8),
            p(0.06, 0.12),
            p(0.8, 0.12),
            p(0.8, 0.46),
        ],
        stroke,
    ));
    // Une montagne, pour dire « photo ».
    painter.add(egui::Shape::line(
        vec![p(0.06, 0.66), p(0.24, 0.42), p(0.42, 0.62)],
        stroke,
    ));
    // La coche, en bas à droite.
    painter.add(egui::Shape::line(
        vec![p(0.56, 0.74), p(0.7, 0.88), p(0.96, 0.56)],
        stroke,
    ));
}

/// Bouton « Analyser » du filtre « analysées » : une loupe (analyser) et un éclair de
/// calcul dedans, simple à reconnaître à petite taille.
pub fn analyse_button(painter: &Painter, rect: Rect, color: Color32) {
    let s = rect.width().min(rect.height());
    let p = |x: f32, y: f32| rect.center() + vec2((x - 0.5) * s, (y - 0.5) * s);
    let stroke = Stroke::new((s / 10.0).max(1.2), color);
    painter.circle_stroke(p(0.42, 0.42), s * 0.32, stroke);
    painter.line_segment([p(0.66, 0.66), p(0.94, 0.94)], stroke);
    painter.add(egui::Shape::line(
        vec![p(0.48, 0.22), p(0.34, 0.46), p(0.5, 0.46), p(0.36, 0.64)],
        Stroke::new((s / 14.0).max(1.0), color),
    ));
}

/// Couleurs mesurées (#492, en face de l'œil des couleurs perçues) : quatre pixels, les
/// valeurs du fichier telles quelles.
pub fn pixels(painter: &Painter, rect: Rect, color: Color32) {
    let r = rect.shrink(rect.width() * 0.16);
    let gap = (r.width() * 0.12).max(1.0);
    let side = (r.width() - gap) / 2.0;
    for (i, j) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
        let min = pos2(r.left() + i * (side + gap), r.top() + j * (side + gap));
        let cell = Rect::from_min_size(min, vec2(side, side));
        if i == j {
            painter.rect_filled(cell, 1.0, color);
        } else {
            let stroke = Stroke::new((rect.width() / 14.0).max(1.0), color);
            painter.rect_stroke(
                cell.shrink(stroke.width / 2.0),
                1.0,
                stroke,
                egui::StrokeKind::Inside,
            );
        }
    }
}

/// Jumelles (chercher des couleurs, #492) : deux oculaires et leur pont.
pub fn binoculars(painter: &Painter, rect: Rect, color: Color32) {
    let stroke = Stroke::new((rect.width() / 12.0).max(1.0), color);
    let (w, h) = (rect.width(), rect.height());
    let p = |x: f32, y: f32| pos2(rect.left() + x * w, rect.top() + y * h);
    let radius = w * 0.2;
    // Centrées en hauteur, comme l'œil à côté (retour du 24/11/2026).
    for x in [0.27, 0.73] {
        // Le tube, puis la lentille en bas.
        painter.line_segment([p(x - 0.08, 0.14), p(x - 0.17, 0.54)], stroke);
        painter.line_segment([p(x + 0.08, 0.14), p(x + 0.17, 0.54)], stroke);
        painter.circle_stroke(p(x, 0.6), radius, stroke);
    }
    painter.line_segment([p(0.35, 0.3), p(0.65, 0.3)], stroke);
}

/// Icône « disque externe » dans `rect` : boîtier arrondi et voyant.
pub fn drive(painter: &Painter, rect: Rect, color: Color32) {
    let body = Rect::from_center_size(
        rect.center(),
        vec2(rect.width() * 0.7, rect.height() * 0.42),
    );
    painter.rect_stroke(body, 2.0, Stroke::new(1.5, color), egui::StrokeKind::Inside);
    painter.circle_filled(
        pos2(body.max.x - body.height() * 0.4, body.center().y),
        body.height() * 0.15,
        color,
    );
}

/// Entrée de menu à cocher : le texte aligné sur les autres entrées (pas de case
/// devant), une coche au bord droit quand `on` (retour du 08/12/2026), dans la couleur du
/// texte (grisée avec lui).
pub fn checked_entry<'a>(ui: &Ui, text: impl egui::IntoAtoms<'a>, on: bool) -> egui::Button<'a> {
    let size = ui.text_style_height(&egui::TextStyle::Body);
    let check = egui::Atom::paint(vec2(size, size), move |ui, args| {
        if on {
            check(ui.painter(), args.rect, args.fallback_text_color);
        }
    });
    egui::Button::new(text).right_text(check)
}

/// Coche (✓) dans `rect`.
pub fn check(painter: &Painter, rect: Rect, color: Color32) {
    let r = rect.shrink(rect.height() * 0.2);
    painter.line(
        vec![
            pos2(r.left(), r.center().y),
            pos2(r.left() + r.width() * 0.38, r.bottom() - r.height() * 0.1),
            pos2(r.right(), r.top() + r.height() * 0.1),
        ],
        Stroke::new(1.6, color),
    );
}

/// Repère du collimateur de mise au point, centré en `center`, de côté `size`.
pub fn focus_marker(
    painter: &Painter,
    center: Pos2,
    size: f32,
    shape: FocusMarker,
    stroke: Stroke,
) {
    let half = size / 2.0;
    match shape {
        FocusMarker::Square => {
            painter.rect_stroke(
                Rect::from_center_size(center, vec2(size, size)),
                0.0,
                stroke,
                egui::StrokeKind::Middle,
            );
        }
        FocusMarker::Circle => {
            painter.circle_stroke(center, half, stroke);
        }
        FocusMarker::Cross => {
            painter.line_segment([center - vec2(half, 0.0), center + vec2(half, 0.0)], stroke);
            painter.line_segment([center - vec2(0.0, half), center + vec2(0.0, half)], stroke);
        }
        FocusMarker::Heart => {
            // Courbe classique du cœur : x = 16 sin³ t, y = 13 cos t − 5 cos 2t − 2 cos 3t −
            // cos 4t (y de −17 à 12, x de −16 à 16), ramenée à `size`.
            let points = (0..64)
                .map(|i| {
                    let t = i as f32 / 64.0 * 2.0 * PI;
                    let x = 16.0 * t.sin().powi(3);
                    let y = 13.0 * t.cos()
                        - 5.0 * (2.0 * t).cos()
                        - 2.0 * (3.0 * t).cos()
                        - (4.0 * t).cos();
                    center + vec2(x, -y - 2.5) * (size / 32.0)
                })
                .collect();
            painter.add(Shape::closed_line(points, stroke));
        }
    }
}

/// Croix (fermer, effacer) dans `rect`.
pub fn cross(painter: &Painter, rect: Rect, color: Color32) {
    let stroke = Stroke::new((rect.width() * 0.14).max(1.5), color);
    painter.line_segment([rect.left_top(), rect.right_bottom()], stroke);
    painter.line_segment([rect.right_top(), rect.left_bottom()], stroke);
}

/// Icône « infos sur l'image » : un cercle et un « i ».
pub fn info_icon(painter: &Painter, rect: Rect, color: Color32) {
    let s = rect.width().min(rect.height());
    let c = rect.center();
    let stroke = Stroke::new((s * 0.09).max(1.2), color);
    painter.circle_stroke(c, s * 0.38, stroke);
    painter.circle_filled(c + vec2(0.0, -s * 0.17), s * 0.06, color);
    painter.line_segment([c + vec2(0.0, -s * 0.04), c + vec2(0.0, s * 0.22)], stroke);
}

/// Loupe : un verre rond et son manche (grossissement de la loupe, barre du bas).
pub fn loupe_icon(painter: &Painter, rect: Rect, color: Color32) {
    let s = rect.width().min(rect.height());
    let c = rect.center() + vec2(-s * 0.08, -s * 0.08);
    let r = s * 0.28;
    let stroke = Stroke::new((s * 0.1).max(1.3), color);
    painter.circle_stroke(c, r, stroke);
    let d = std::f32::consts::FRAC_1_SQRT_2;
    painter.line_segment(
        [c + vec2(r * d, r * d), c + vec2(s * 0.42, s * 0.42)],
        Stroke::new((s * 0.14).max(1.6), color),
    );
}

/// Loupe carrée (réglage de la loupe de la barre du bas, 07/11/2026) : le pendant de
/// [`loupe_icon`] (le zoom), un verre carré et son manche. Un compte-fil, essayé d'abord,
/// ne se lisait pas à cette taille.
pub fn square_loupe_icon(painter: &Painter, rect: Rect, color: Color32) {
    let s = rect.width().min(rect.height());
    let c = rect.center() + vec2(-s * 0.08, -s * 0.08);
    let r = s * 0.27;
    let stroke = Stroke::new((s * 0.1).max(1.3), color);
    let glass = Rect::from_center_size(c, vec2(2.0 * r, 2.0 * r));
    painter.rect_stroke(glass, s * 0.06, stroke, egui::StrokeKind::Middle);
    painter.line_segment(
        [glass.right_bottom(), c + vec2(s * 0.44, s * 0.44)],
        Stroke::new((s * 0.14).max(1.6), color),
    );
}

/// Bouton carré à icône qui reste allumé (`selected`, fond d'accent) : pipette armée,
/// « avant ». Comme [`icon_button`] sinon.
pub fn icon_toggle(
    ui: &mut Ui,
    size: f32,
    label: &str,
    tip: &str,
    selected: bool,
) -> (Rect, Response) {
    let (rect, response) = ui.allocate_exact_size(vec2(size, size), Sense::click());
    response.widget_info(|| WidgetInfo::selected(Role::Button, ui.is_enabled(), selected, label));
    let response = response
        .on_hover_text(tip)
        .on_disabled_hover_text(tip)
        .on_hover_cursor(CursorIcon::PointingHand);
    let visuals = ui.style().interact_selectable(&response, selected);
    if selected || response.hovered() || response.has_focus() {
        ui.painter().rect(
            rect,
            visuals.corner_radius,
            visuals.weak_bg_fill,
            visuals.bg_stroke,
            egui::StrokeKind::Inside,
        );
    }
    (rect, response)
}

/// Exposition automatique : un « A » dans un cercle (le mode auto des boîtiers).
pub fn auto_exposure(painter: &Painter, rect: Rect, color: Color32) {
    let s = rect.width().min(rect.height());
    let (c, r) = (rect.center(), s * 0.4);
    let stroke = Stroke::new((s * 0.08).max(1.2), color);
    painter.circle_stroke(c, r, stroke);
    // Le A : deux jambages et une barre.
    let (top, left, right) = (
        c + vec2(0.0, -r * 0.62),
        c + vec2(-r * 0.5, r * 0.55),
        c + vec2(r * 0.5, r * 0.55),
    );
    painter.line_segment([left, top], stroke);
    painter.line_segment([top, right], stroke);
    painter.line_segment(
        [c + vec2(-r * 0.27, r * 0.12), c + vec2(r * 0.27, r * 0.12)],
        stroke,
    );
}

/// Pipette : un tube en biais, sa pointe en bas à gauche, la poire en haut à droite.
pub fn eyedropper(painter: &Painter, rect: Rect, color: Color32) {
    let s = rect.width().min(rect.height());
    let p = |x: f32, y: f32| rect.center() + vec2((x - 0.5) * s, (y - 0.5) * s);
    let stroke = Stroke::new((s * 0.09).max(1.2), color);
    // Tube : deux bords parallèles, de la pointe à la bague.
    painter.line_segment([p(0.14, 0.86), p(0.56, 0.44)], stroke);
    painter.line_segment([p(0.22, 0.86), p(0.56, 0.52)], stroke);
    painter.line_segment([p(0.14, 0.86), p(0.22, 0.86)], stroke);
    // Bague, perpendiculaire au tube.
    painter.line_segment([p(0.46, 0.40), p(0.64, 0.58)], stroke);
    // Poire.
    painter.circle_filled(p(0.70, 0.30), s * 0.17, color);
}

/// Coller : un presse-papiers (planche et pince).
pub fn paste_icon(painter: &Painter, rect: Rect, color: Color32) {
    let s = rect.width().min(rect.height());
    let stroke = Stroke::new((s * 0.09).max(1.2), color);
    let board = Rect::from_center_size(
        rect.center() + vec2(0.0, s * 0.05),
        vec2(s * 0.62, s * 0.74),
    );
    painter.rect_stroke(board, s * 0.08, stroke, egui::StrokeKind::Inside);
    let clip = Rect::from_center_size(pos2(board.center().x, board.top()), vec2(s * 0.3, s * 0.16));
    painter.rect_filled(clip, s * 0.04, color);
    // Deux lignes de texte sur la planche.
    for y in [0.52, 0.68] {
        let y = rect.top() + s * y;
        painter.line_segment(
            [
                pos2(board.left() + s * 0.14, y),
                pos2(board.right() - s * 0.14, y),
            ],
            Stroke::new((s * 0.06).max(1.0), color),
        );
    }
}

/// Harmoniser : trois barres de hauteurs différentes ramenées sur une même ligne
/// (pointillée) : les images alignées sur une référence.
pub fn harmonise_icon(painter: &Painter, rect: Rect, color: Color32) {
    let s = rect.width().min(rect.height());
    let base = rect.center().y + s * 0.38;
    let level = rect.center().y - s * 0.12;
    let w = s * 0.18;
    for (i, top) in [0.30f32, -0.05, 0.15].into_iter().enumerate() {
        let x = rect.center().x + (i as f32 - 1.0) * s * 0.28;
        let bar = Rect::from_min_max(
            pos2(x - w / 2.0, rect.center().y + top * s),
            pos2(x + w / 2.0, base),
        );
        painter.rect_filled(bar, 1.0, color);
    }
    // La ligne visée.
    let stroke = Stroke::new((s * 0.06).max(1.0), color);
    let (left, right) = (rect.center().x - s * 0.46, rect.center().x + s * 0.46);
    let dash = s * 0.1;
    let mut x = left;
    while x < right {
        painter.line_segment([pos2(x, level), pos2((x + dash).min(right), level)], stroke);
        x += dash * 1.8;
    }
}

/// Avant / après : un carré coupé en biais, une moitié pleine.
pub fn before_after(painter: &Painter, rect: Rect, color: Color32) {
    let s = rect.width().min(rect.height());
    let square = Rect::from_center_size(rect.center(), vec2(s * 0.72, s * 0.72));
    painter.rect_stroke(
        square,
        s * 0.06,
        Stroke::new((s * 0.08).max(1.2), color),
        egui::StrokeKind::Inside,
    );
    painter.add(Shape::convex_polygon(
        vec![square.left_top(), square.right_top(), square.left_bottom()],
        color,
        Stroke::NONE,
    ));
}

/// Réinitialiser : une flèche circulaire tournée vers l'arrière (comme « annuler »).
pub fn reset_icon(painter: &Painter, rect: Rect, color: Color32) {
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.38;
    let stroke = Stroke::new((r * 0.24).max(1.5), color);
    // De -120° à 180°, dans le sens inverse d'« actualiser ».
    let (start, end) = (-2.0 * PI / 3.0, PI);
    let steps = 28;
    let points: Vec<Pos2> = (0..=steps)
        .map(|i| {
            let t = start + (end - start) * i as f32 / steps as f32;
            c + vec2(t.cos(), t.sin()) * r
        })
        .collect();
    let tip = points[0];
    painter.add(Shape::line(points, stroke));
    // Pointe au début de l'arc, tangente, dans le sens du retour.
    let dir = -vec2(-start.sin(), start.cos());
    let side = vec2(-dir.y, dir.x);
    let h = r * 0.8;
    painter.add(Shape::convex_polygon(
        vec![
            tip + dir * h * 0.35,
            tip - dir * h * 0.65 + side * h * 0.7,
            tip - dir * h * 0.65 - side * h * 0.7,
        ],
        color,
        Stroke::NONE,
    ));
}

/// Icône « au premier niveau du menu » d'un sous-menu (issue n° 406) : une flèche vers
/// le coin haut-gauche, arrêtée par l'angle (⇱).
pub fn menu_inline(painter: &Painter, rect: Rect, color: Color32) {
    corner_arrow(painter, rect, -1.0, color);
}

/// Icône « replier en sous-menu » d'un groupe déplié (issue n° 406) : la flèche vers le
/// coin bas-droite (⇲).
pub fn menu_fold(painter: &Painter, rect: Rect, color: Color32) {
    corner_arrow(painter, rect, 1.0, color);
}

/// Flèche diagonale vers un coin (`dir` -1 : haut-gauche, 1 : bas-droite) et l'angle qui
/// l'arrête.
fn corner_arrow(painter: &Painter, rect: Rect, dir: f32, color: Color32) {
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.4;
    let stroke = Stroke::new((r * 0.18).max(1.0), color);
    let corner = c + vec2(r, r) * dir;
    // L'angle : deux traits depuis le coin.
    painter.line_segment([corner, corner - vec2(r * 1.4, 0.0) * dir], stroke);
    painter.line_segment([corner, corner - vec2(0.0, r * 1.4) * dir], stroke);
    // La flèche : du coin opposé vers l'angle, pointe comprise.
    let tip = c + vec2(r, r) * dir * 0.55;
    let tail = c - vec2(r, r) * dir * 0.7;
    painter.line_segment([tail, tip], stroke);
    painter.line_segment([tip, tip - vec2(r * 0.6, 0.0) * dir], stroke);
    painter.line_segment([tip, tip - vec2(0.0, r * 0.6) * dir], stroke);
}

/// Marque d'un dossier dont les paires RAW+JPEG sont regroupées (#392) : deux feuilles
/// décalées, l'une sur l'autre (deux fichiers, une photo).
pub fn pair_mark(painter: &Painter, rect: Rect, color: Color32) {
    let side = rect.width() * 0.45;
    let back = Rect::from_min_size(
        rect.center() - vec2(side * 0.75, side * 0.75),
        vec2(side, side),
    );
    let front = back.translate(vec2(side * 0.5, side * 0.5));
    painter.rect_stroke(back, 1.0, Stroke::new(1.0, color), egui::StrokeKind::Inside);
    painter.rect_filled(front, 1.0, color);
}

/// Signet de la couverture d'une photo (liste « Rendu affiché », 14/11/2026 : ni étoile
/// ni coche, déjà prises par les notes et le drapeau) : plein si `on`, en creux sinon.
pub fn cover_mark(painter: &Painter, rect: Rect, on: bool, color: Color32) {
    let r = Rect::from_center_size(rect.center(), vec2(rect.width() * 0.5, rect.height() * 0.7));
    let notch = pos2(r.center().x, r.bottom() - r.height() * 0.3);
    let top = pos2(r.center().x, r.top());
    if on {
        // Concave à l'encoche : deux moitiés convexes.
        for half in [
            vec![r.left_top(), top, notch, r.left_bottom()],
            vec![top, r.right_top(), r.right_bottom(), notch],
        ] {
            painter.add(egui::Shape::convex_polygon(half, color, Stroke::NONE));
        }
    } else {
        painter.add(egui::Shape::closed_line(
            vec![
                r.left_top(),
                r.right_top(),
                r.right_bottom(),
                notch,
                r.left_bottom(),
            ],
            Stroke::new(1.2, color),
        ));
    }
}

/// Icône « semblables » (retour du 22/11/2026) : deux cadres qui se chevauchent, une photo
/// et sa semblable.
pub fn similar_icon(painter: &egui::Painter, rect: Rect, color: Color32) {
    let stroke = Stroke::new((rect.width() * 0.09).max(1.2), color);
    let side = rect.width() * 0.62;
    let back = Rect::from_min_size(rect.min, vec2(side, side));
    let front = Rect::from_min_size(rect.max - vec2(side, side), vec2(side, side));
    painter.rect_stroke(back, side * 0.12, stroke, egui::StrokeKind::Inside);
    painter.rect_filled(front, side * 0.12, color.gamma_multiply(0.35));
    painter.rect_stroke(front, side * 0.12, stroke, egui::StrokeKind::Inside);
}

/// Icône « palettes proches » (#492) : une cible, trois anneaux et le centre.
pub fn target_icon(painter: &Painter, rect: Rect, color: Color32) {
    let c = rect.center();
    let r = rect.width().min(rect.height()) / 2.0;
    for k in [1.0, 0.66, 0.33] {
        painter.circle_stroke(c, r * k, Stroke::new(1.2, color));
    }
    painter.circle_filled(c, r * 0.12, color);
}

/// Icône « contient cette couleur » (#492) : une pipette en biais, la goutte au bout.
pub fn eyedropper_icon(painter: &Painter, rect: Rect, color: Color32) {
    let s = rect.width().min(rect.height());
    let at = |x: f32, y: f32| pos2(rect.min.x + x * s, rect.min.y + y * s);
    // Le corps, du coin haut droit vers le bas gauche.
    painter.line_segment([at(0.78, 0.22), at(0.3, 0.7)], Stroke::new(s * 0.14, color));
    // La poire en haut.
    painter.circle_filled(at(0.8, 0.2), s * 0.15, color);
    // La pointe, puis la goutte.
    painter.line_segment([at(0.3, 0.7), at(0.18, 0.82)], Stroke::new(s * 0.07, color));
    painter.circle_filled(at(0.13, 0.9), s * 0.06, color);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fold_icon_is_centred_on_the_colour_dot_the_reel_leaves_room_for_its_film() {
        // Retour du 31/10/2026, repris le 04/12/2026 : l'icône « replier », dessinée au
        // centre de son carré, héritait du décalage que la bobine réserve à sa pellicule.
        let area = Rect::from_min_size(pos2(0.0, 0.0), vec2(200.0, 150.0));
        let (dot, _) = colour_dot_geometry(area, 12.0);
        let fold = development_mark_rect(area, 12.0, false);
        let reel = development_mark_rect(area, 12.0, true);
        assert!((fold.center().x - dot.x).abs() < 1e-4, "{fold:?} / {dot:?}");
        assert!((reel.center().x - dot.x - reel.width() * 0.06).abs() < 1e-4);
        assert_eq!(fold.size(), reel.size());
        assert_eq!(fold.center().y, reel.center().y);
    }

    #[test]
    fn width_counts_every_mark() {
        let size = 10.0;
        assert_eq!(row_width(&Notes::default(), size), 0.0);
        let notes = Notes {
            stars: 2,
            flag: Flag::Accepted,
            colors: vec![Color::Red],
        };
        // 4 éléments, 3 espaces, plus l'espace qui sépare étoiles et couleurs.
        assert_eq!(row_width(&notes, size), 4.0 * 10.0 + 3.0 * 2.5 + 2.5);
    }

    /// Cercles dessinés par `thumbnail_notes` sur une vignette sans aucune note.
    fn empty_circles(size: f32) -> Vec<eframe::egui::epaint::CircleShape> {
        let ctx = eframe::egui::Context::default();
        let mut output = ctx.run_ui(Default::default(), |ui| {
            let area = Rect::from_min_size(pos2(0.0, 0.0), vec2(200.0, 150.0));
            thumbnail_notes(
                ui.painter(),
                area,
                &Notes::default(),
                size,
                &Colors::default(),
                true,
            );
        });
        output.textures_delta.clear();
        output
            .shapes
            .into_iter()
            .filter_map(|c| match c.shape {
                Shape::Circle(circle) => Some(circle),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn the_empty_flag_and_colour_circles_are_alike() {
        // #394 : le cercle du drapeau vide avait un trait plus épais que celui de la
        // pastille de couleur vide.
        for size in [10.0, 16.0, 24.0] {
            let circles = empty_circles(size);
            assert_eq!(circles.len(), 2, "{circles:?}");
            assert_eq!(circles[0].stroke, circles[1].stroke);
            assert_eq!(circles[0].radius, circles[1].radius);
        }
    }
}

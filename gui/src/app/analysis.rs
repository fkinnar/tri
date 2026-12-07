//! Photo d'analyse en grand (`w`, idée de l'utilisateur, 07/12/2026) : à la place des
//! zones colorées posées sur la photo, la photo d'analyse du grand histogramme
//! ([`histogram::analysis_image`]) à la taille de l'écran. La photo passe en gris,
//! saturé et bouché en `analysis_over` / `analysis_under`, du canal choisi
//! (`<leader> i c`) : même sans zone, on voit que le mode a changé.
//!
//! Sur un développement (darktable…), l'analyse du capteur ne correspond plus à l'image
//! (recadrage, tons changés) : la photo d'analyse est celle du rendu lui-même, ses
//! pixels saturés ou bouchés (idée de l'utilisateur, 07/12/2026 : « est-ce que mon
//! développement brûle ? »).
//!
//! Calculée en fond (lecture de l'aperçu et passage sur ses pixels), une à la fois, et
//! gardée pour quelques images (la comparaison en montre plusieurs).

use super::*;
use tri::adjust::Layers;

/// Ce qui fait une photo d'analyse : l'image, son aperçu, le canal, l'« après » des
/// réglages, la présence du masque (l'analyse peut arriver après la photo) et les
/// réglages appliqués.
pub(super) type AnalysisKey = (PathBuf, Level, Option<usize>, bool, bool, Option<Layers>);

impl TriApp {
    /// Aperçu d'où tirer la photo d'analyse de `file` : celui de la vue ajustée (le 1:1
    /// serait lourd pour un masque en cases), un développé compris (analysé lui-même).
    /// `None` aussi quand l'exposition est retirée (#564).
    pub(super) fn analysis_level(&self, index: usize, file: &MediaFile) -> Option<Level> {
        if crate::actions::removed(crate::actions::Tool::Exposure) {
            return None;
        }
        let source = self.source_for(file);
        let developed = self.developed_level(&file.path);
        view::pick(file.kind, source, false, developed, |l| {
            self.ready(index, l)
        })
        .filter(|l| *l != Level::Thumbnail)
    }

    /// La photo d'analyse de `file` (image `index`), tirée de l'aperçu `level` ; demandée
    /// en fond si elle manque. Rend aussi « en calcul ». En attendant : celle d'avant de
    /// la même image (autre canal), sinon rien (la photo reste, avec l'indication du
    /// calcul).
    pub(super) fn analysis_view(
        &mut self,
        ctx: &egui::Context,
        file: &MediaFile,
        index: usize,
        level: Level,
    ) -> (Option<TextureHandle>, bool) {
        if let Some((key, rx)) = &self.analysis_view_rx {
            match rx.try_recv() {
                Ok(Some(image)) => {
                    let name = format!("{}#analysis-view", key.0.display());
                    let texture = ctx.load_texture(name, image, TextureOptions::LINEAR);
                    let key = key.clone();
                    self.analysis_views.retain(|(k, _)| *k != key);
                    self.analysis_views.push((key, texture));
                    let over = self
                        .analysis_views
                        .len()
                        .saturating_sub(self.gui.compare.max.max(1));
                    self.analysis_views.drain(..over);
                    self.analysis_view_rx = None;
                }
                Ok(None) | Err(mpsc::TryRecvError::Disconnected) => self.analysis_view_rx = None,
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        let exposure = self.shown_exposure(index);
        let after = exposure.as_ref().is_some_and(|(_, real)| real.is_some());
        // Un développé : son masque vient de ses propres pixels (plus bas), pas du capteur.
        let developed = matches!(level, Level::Developed(_));
        let mask = exposure.filter(|_| !developed).map(|(e, _)| e.mask.clone());
        let layers = crate::adjust_view::layers_for(&self.adjust_map, &file.path, level)
            .filter(|l| !l.is_none());
        let wanted: AnalysisKey = (
            file.path.clone(),
            level,
            self.histogram_channel,
            after,
            mask.is_some(),
            layers,
        );
        if let Some((_, t)) = self.analysis_views.iter().find(|(k, _)| *k == wanted) {
            return (Some(t.clone()), false);
        }
        // Un seul calcul à la fois : le suivant part quand celui-ci est arrivé.
        if self.analysis_view_rx.is_none()
            && let Some(engine) = &self.engine
        {
            let (cache, preview) = (engine.cache.clone(), engine.preview);
            let map = self.adjust_map.clone();
            let c = &self.gui.colors;
            let (over, under) = (c.analysis_over.into(), c.analysis_under.into());
            let channel = self.histogram_channel;
            let settings = self.settings.exposure;
            let file = file.clone();
            let (tx, rx) = mpsc::channel();
            let repaint = ctx.clone();
            std::thread::spawn(move || {
                let image = preview::key(&file, level, &preview)
                    .ok()
                    .and_then(|key| cache.get(&key))
                    .map(|mut bitmap| {
                        crate::adjust_view::apply(&map, &file.path, file.kind, level, &mut bitmap);
                        let mask = if developed {
                            None
                        } else {
                            Some(mask.unwrap_or_default())
                        };
                        analysis_of(&bitmap, mask, &settings, channel, over, under)
                    });
                let _ = tx.send(image);
                repaint.request_repaint();
            });
            self.analysis_view_rx = Some((wanted.clone(), rx));
        }
        let before = self
            .analysis_views
            .iter()
            .rev()
            .find(|(k, _)| k.0 == wanted.0 && k.1 == wanted.1)
            .map(|(_, t)| t.clone());
        (before, true)
    }
}

/// La photo d'analyse de `bitmap` : avec le masque du capteur `mask`, sinon (un
/// développement) celui de ses propres pixels.
fn analysis_of(
    bitmap: &tri::bitmap::Bitmap,
    mask: Option<tri::exposure::Mask>,
    settings: &tri::exposure::ExposureSettings,
    channel: Option<usize>,
    over: egui::Color32,
    under: egui::Color32,
) -> egui::ColorImage {
    let mask = mask.unwrap_or_else(|| tri::exposure::Exposure::from_bitmap(bitmap, settings).mask);
    histogram::analysis_image(bitmap, &mask, channel, over, under)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_development_is_analysed_from_its_own_pixels() {
        // Retour du 07/12/2026 : sur un développé, la photo d'analyse est celle du rendu.
        let (over, under) = (egui::Color32::RED, egui::Color32::BLUE);
        let settings = tri::exposure::ExposureSettings::default();
        let bitmap = |value: u8| tri::bitmap::Bitmap {
            width: 16,
            height: 16,
            data: vec![value; 16 * 16 * 3],
        };
        let white = analysis_of(&bitmap(255), None, &settings, None, over, under);
        assert!(white.pixels.iter().all(|&p| p == over), "rendu brûlé");
        let black = analysis_of(&bitmap(0), None, &settings, None, over, under);
        assert!(black.pixels.iter().all(|&p| p == under), "rendu bouché");
        // Avec le masque du capteur (rien d'écrêté), le rendu blanc reste en gris.
        let sensor = Some(tri::exposure::Mask::default());
        let grey = analysis_of(&bitmap(255), sensor, &settings, None, over, under);
        assert!(
            grey.pixels
                .iter()
                .all(|&p| p == egui::Color32::from_gray(255))
        );
    }
}

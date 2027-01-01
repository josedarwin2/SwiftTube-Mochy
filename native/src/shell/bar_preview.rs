// SwiftTube: la vista previa de las barritas del panel de volumen, en Ajustes → Volumen. Se ven quietas y la que
// tiene el cursor encima se mueve. Fuera de esa sección no queda nada en memoria.
use crate::gfx::{Gpu, ImageId, Renderer};
use crate::volume_bar;
use std::time::Instant;

#[derive(Default)]
pub(crate) struct BarPreview {
    still: [Option<ImageId>; 4],
    live: Option<ImageId>,
    // Ajustes lo marca en cada cuadro en que se ven las vistas
    seen: bool,
    hover: Option<usize>,
    playing: Option<(usize, Instant)>,
    rgba: Vec<u8>,
}

impl BarPreview {
    pub(crate) fn show(&mut self, hover: Option<usize>) {
        self.seen = true;
        self.hover = hover;
    }

    pub(crate) fn image(&self, index: usize) -> Option<ImageId> {
        match (self.playing, self.live) {
            (Some((i, _)), Some(live)) if i == index => Some(live),
            _ => self.still[index],
        }
    }

    // se llama en cada cuadro
    pub(crate) fn pump(&mut self, gpu: &Gpu, renderer: &mut Renderer) {
        if !std::mem::take(&mut self.seen) {
            for id in self.still.iter_mut().filter_map(Option::take).chain(self.live.take()) {
                renderer.remove_image(id);
            }
            self.playing = None;
            self.hover = None;
            self.rgba = Vec::new();
            return;
        }
        for i in 0..self.still.len() {
            if self.still[i].is_none() {
                let (w, h) = volume_bar::preview(i as u32 + 1, 0.0, false, &mut self.rgba);
                self.still[i] = Some(renderer.upload_image_premul(gpu, w, h, &self.rgba));
            }
        }
        let Some(index) = self.hover.take() else {
            self.playing = None;
            return;
        };
        if self.playing.map(|p| p.0) != Some(index) {
            self.playing = Some((index, Instant::now()));
        }
        let Some((_, start)) = self.playing else { return };
        let (w, h) = volume_bar::preview(index as u32 + 1, start.elapsed().as_secs_f32(), true, &mut self.rgba);
        match self.live {
            Some(id) => {
                renderer.update_image_premul(gpu, id, w, h, &self.rgba);
            }
            None => self.live = Some(renderer.upload_image_premul(gpu, w, h, &self.rgba)),
        }
    }
}

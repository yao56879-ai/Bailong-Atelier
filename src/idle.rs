//! Lossless, bounded cache of the two recurring idle animations. Transparent runs take no pixel storage.
use crate::{model::Clip, motion::fitted};
use std::collections::HashMap;
use tiny_skia::{Pixmap, PremultipliedColorU8};
struct Packed {
    n: u32,
    spans: Box<[(u32, u32)]>,
    pixels: Box<[PremultipliedColorU8]>,
}
impl Packed {
    fn pack(image: &Pixmap) -> Self {
        let all = image.pixels();
        let mut pixels = Vec::with_capacity(all.len() / 2);
        let mut spans = vec![];
        let mut i = 0;
        while i < all.len() {
            if all[i].alpha() == 0 {
                i += 1;
                continue;
            }
            let start = i;
            while i < all.len() && all[i].alpha() != 0 {
                i += 1
            }
            pixels.extend_from_slice(&all[start..i]);
            spans.push((start as u32, (i - start) as u32));
        }
        Self {
            n: image.width(),
            spans: spans.into_boxed_slice(),
            pixels: pixels.into_boxed_slice(),
        }
    }
    fn bytes(&self) -> usize {
        size_of_val(&*self.spans) + size_of_val(&*self.pixels)
    }
    fn unpack(&self) -> Pixmap {
        let mut frame = Pixmap::new(self.n, self.n).unwrap();
        let dst = frame.pixels_mut();
        let mut src = &self.pixels[..];
        for &(start, count) in &self.spans {
            let (i, len) = (start as usize, count as usize);
            dst[i..i + len].copy_from_slice(&src[..len]);
            src = &src[len..];
        }
        frame
    }
}
#[derive(Default)]
pub struct IdleCache {
    images: HashMap<(usize, usize), Packed>,
    bytes: usize,
}
impl IdleCache {
    pub fn get(&self, key: (usize, usize), c: &Clip, n: i32) -> Option<Pixmap> {
        let frame = self.images.get(&key)?.unpack();
        Some(if n > 512 { fitted(&frame, c, n) } else { frame })
    }
    pub fn put(&mut self, key: (usize, usize), source: &Pixmap, final_image: &Pixmap) {
        // Never cache an upscaled copy larger than the original 512px frame.
        let max = 96 * 1024 * 1024;
        if self.bytes >= max {
            return;
        }
        let frame = Packed::pack(if final_image.width() > 512 {
            source
        } else {
            final_image
        });
        self.bytes += frame.bytes();
        self.images.insert(key, frame);
    }
    pub fn clear(&mut self) {
        self.images.clear();
        self.bytes = 0;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Catalog;
    #[test]
    #[ignore = "local art required"]
    fn both_idle_loops() -> anyhow::Result<()> {
        let c = Catalog::read()?;
        let mut r = crate::render::Renderer::new(crate::model::assets(std::path::Path::new("."))?)?;
        let mut cache = IdleCache::default();
        let started = std::time::Instant::now();
        for key in ["idle", "idle2"] {
            let id = c.id(key);
            let clip = &c.clips[id];
            for i in 0..clip.frames {
                let frame = r.frame(&c, id, i, 1)?;
                let f = fitted(&frame, clip, 384);
                cache.put((id, i), &frame, &f);
                let v = cache.get((id, i), clip, 384).unwrap();
                assert!(v.data() == f.data());
            }
        }
        let build = started.elapsed();
        let start = std::time::Instant::now();
        for &(id, i) in cache.images.keys() {
            std::hint::black_box(cache.get((id, i), &c.clips[id], 384).unwrap());
        }
        println!(
            "{} frames, {:.2} MiB, first {:?}, reuse {:?}",
            cache.images.len(),
            cache.bytes as f64 / 1048576.,
            build,
            start.elapsed()
        );
        assert_eq!(cache.images.len(), 192);
        Ok(())
    }
    #[test]
    fn exactly_preserves_transparent_runs() {
        let mut p = Pixmap::new(512, 512).unwrap();
        for (i, px) in p.pixels_mut().iter_mut().enumerate() {
            if i % 15 >= 2 && i % 15 < 9 {
                *px = PremultipliedColorU8::from_rgba(1, 4, 12, 54).unwrap()
            }
        }
        let clip = &Catalog::read().unwrap().clips[20];
        let mut cache = IdleCache::default();
        for size in [128, 256, 384, 512, 768] {
            let image = fitted(&p, clip, size);
            cache.put((20, 0), &p, &image);
            let copy = cache.get((20, 0), clip, size).unwrap();
            assert!(image.data() == copy.data());
            cache.clear();
        }
        assert_eq!(cache.bytes, 0);
    }
}

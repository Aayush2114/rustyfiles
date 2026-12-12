use std::path::Path;
use std::sync::Arc;
use std::time::Duration;
use gpui_kit::RenderImage;
use image::AnimationDecoder;
pub struct GifWallpaper {
    pub frames: Vec<Arc<RenderImage>>,
    pub delays: Vec<Duration>,
}
impl GifWallpaper {
    pub fn load(path: &Path) -> Result<Self, String> {
        let file = std::fs::File::open(path)
            .map_err(|e| e.to_string())?;
        let reader = std::io::BufReader::new(file);
        let decoder = image::codecs::gif::GifDecoder::new(reader)
            .map_err(|e| e.to_string())?;
        let decoded = decoder
            .into_frames()
            .collect_frames()
            .map_err(|e| e.to_string())?;
        let mut frames = Vec::with_capacity(decoded.len());
        let mut delays = Vec::with_capacity(decoded.len());
        for frame in decoded {
            let (numerator, denominator) =
                frame.delay().numer_denom_ms();
            let milliseconds = if denominator == 0 {
                50
            } else {
                (numerator as u64 / denominator as u64).max(34)
            };
            delays.push(Duration::from_millis(milliseconds));
            let image = RenderImage::new(vec![
                image::Frame::new(frame.into_buffer())
            ]);
            frames.push(Arc::new(image));
        }
        if frames.is_empty() {
            return Err("GIF contains no frames".into());
        }
        Ok(Self { frames, delays })
    }
}

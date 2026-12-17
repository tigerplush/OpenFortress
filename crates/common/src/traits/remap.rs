use std::ops::Range;

pub trait Remap {
    fn remap(&self, from: Range<Self>, to: Range<Self>) -> Self
    where
        Self: Sized;
}

impl Remap for u32 {
    fn remap(&self, from: Range<Self>, to: Range<Self>) -> Self
    where
        Self: Sized,
    {
        let factor = (*self - from.start) as f32 / (from.end - from.start) as f32;
        let new_value = (to.end - to.start) as f32 * factor;
        new_value as u32 + to.start
    }
}

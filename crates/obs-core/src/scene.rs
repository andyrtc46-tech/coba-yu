//! Scenes, scene items, and transforms.

use crate::filters::{brightness_contrast, chroma_key, crop};
use crate::source::VideoSource;
use crate::video::{Color, RgbaFrame};

/// Video filter applied to a `SceneItem` during compositing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum VideoFilter {
    Crop {
        x: u32,
        y: u32,
        width: u32,
        height: u32,
    },
    BrightnessContrast {
        brightness: f32,
        contrast: f32,
    },
    ChromaKey {
        key: Color,
        threshold: u8,
    },
}

impl VideoFilter {
    pub fn apply(&self, mut frame: RgbaFrame) -> RgbaFrame {
        match *self {
            VideoFilter::Crop {
                x,
                y,
                width,
                height,
            } => crop(&frame, x, y, width, height),
            VideoFilter::BrightnessContrast {
                brightness,
                contrast,
            } => {
                brightness_contrast(&mut frame, brightness, contrast);
                frame
            }
            VideoFilter::ChromaKey { key, threshold } => {
                chroma_key(&mut frame, key, threshold);
                frame
            }
        }
    }
}

/// 2D transform for placing a source on a scene canvas.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Transform {
    pub x: i32,
    pub y: i32,
    pub opacity: f32,
    pub z_order: i32,
}

impl Default for Transform {
    fn default() -> Self {
        Self {
            x: 0,
            y: 0,
            opacity: 1.0,
            z_order: 0,
        }
    }
}

/// A single source placed inside a scene.
pub struct SceneItem {
    pub id: u64,
    pub source: Box<dyn VideoSource>,
    pub transform: Transform,
    pub visible: bool,
    pub filters: Vec<VideoFilter>,
}

/// Collection of ordered video sources composing a scene.
pub struct Scene {
    pub name: String,
    next_id: u64,
    items: Vec<SceneItem>,
}

impl Scene {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            next_id: 1,
            items: Vec::new(),
        }
    }

    pub fn add_source(&mut self, source: Box<dyn VideoSource>, transform: Transform) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        self.items.push(SceneItem {
            id,
            source,
            transform,
            visible: true,
            filters: Vec::new(),
        });
        id
    }

    pub fn add_filter(&mut self, id: u64, filter: VideoFilter) -> bool {
        if let Some(item) = self.items.iter_mut().find(|i| i.id == id) {
            item.filters.push(filter);
            true
        } else {
            false
        }
    }

    pub fn set_visibility(&mut self, id: u64, visible: bool) -> bool {
        if let Some(item) = self.items.iter_mut().find(|i| i.id == id) {
            item.visible = visible;
            true
        } else {
            false
        }
    }

    pub fn items_sorted(&self) -> Vec<&SceneItem> {
        let mut refs: Vec<&SceneItem> = self.items.iter().collect();
        refs.sort_by_key(|i| (i.transform.z_order, i.id));
        refs
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

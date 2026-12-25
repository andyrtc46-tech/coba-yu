//! Scenes, scene items, and transforms.

use crate::source::VideoSource;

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
        });
        id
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

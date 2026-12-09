mod object;
mod transform;

pub use object::SceneObject;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Scene {
    objects: Vec<SceneObject>,
}

impl Scene {
    pub fn new() -> Self {
        Self::default()
        // Self {
        //     objects: Vec::new(),
        // }
    }

    pub fn objects(&self) -> &[SceneObject] {
        &self.objects
    }

    pub fn add_object(&mut self, object: SceneObject) {
        self.objects.push(object);
    }

    pub fn clear(&mut self) {
        self.objects.clear();
    }
}

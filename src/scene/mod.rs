//! Scene management and .rbxl file loading

use anyhow::Result;
use rbxl::{Instance, Tree};
use std::path::Path;

pub struct Scene {
    tree: Tree,
    root: Instance,
}

impl Scene {
    pub fn load_rbxl(path: &Path) -> Result<Self> {
        let tree = rbxl::from_file(path)
            .with_context(|| format!("Failed to load .rbxl file: {:?}", path))?;

        let root = tree.root().clone();

        Ok(Self { tree, root })
    }

    pub fn load_rbxl_binary(data: &[u8]) -> Result<Self> {
        let tree = rbxl::from_binary(data)
            .with_context(|| "Failed to parse binary .rbxl data")?;

        let root = tree.root().clone();

        Ok(Self { tree, root })
    }

    pub fn root(&self) -> &Instance {
        &self.root
    }

    pub fn tree(&self) -> &Tree {
        &self.tree
    }

    /// Find all parts in the workspace
    pub fn find_parts(&self) -> Vec<&Instance> {
        self.tree
            .descendants()
            .filter(|inst| inst.class_name() == "Part" || inst.class_name() == "MeshPart")
            .collect()
    }

    /// Find all lights
    pub fn find_lights(&self) -> Vec<&Instance> {
        self.tree
            .descendants()
            .filter(|inst| {
                matches!(
                    inst.class_name(),
                    "PointLight" | "SpotLight" | "SurfaceLight" | "Ambient" | "DirectionalLight"
                )
            })
            .collect()
    }

    /// Find camera
    pub fn find_camera(&self) -> Option<&Instance> {
        self.tree
            .descendants()
            .find(|inst| inst.class_name() == "Camera")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_scene_creation() {
        // Test with a minimal place file would go here
    }
}
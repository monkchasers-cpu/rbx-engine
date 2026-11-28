//! Asset loading and management for textures, meshes, and other game assets

use anyhow::{Result, Context};
use std::path::Path;
use std::collections::HashMap;
use parking_lot::RwLock;
use std::sync::Arc;

pub struct AssetManager {
    textures: RwLock<HashMap<String, Texture>>,
    meshes: RwLock<HashMap<String, Mesh>>,
}

#[derive(Debug, Clone)]
pub struct Texture {
    pub width: u32,
    pub height: u32,
    pub format: TextureFormat,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextureFormat {
    R8G8B8A8Unorm,
    B8G8R8A8Unorm,
    R8Unorm,
}

#[derive(Debug, Clone)]
pub struct Mesh {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    pub submeshes: Vec<Submesh>,
}

#[derive(Debug, Clone, Copy)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub texcoord: [f32; 2],
    pub color: [f32; 4],
}

#[derive(Debug, Clone)]
pub struct Submesh {
    pub index_start: u32,
    pub index_count: u32,
    pub material_id: Option<String>,
}

impl AssetManager {
    pub fn new() -> Self {
        Self {
            textures: RwLock::new(HashMap::new()),
            meshes: RwLock::new(HashMap::new()),
        }
    }

    pub fn load_texture(&self, path: &Path) -> Result<Arc<Texture>> {
        let path_str = path.to_string_lossy().to_string();

        // Check cache first
        if let Some(texture) = self.textures.read().get(&path_str) {
            return Ok(Arc::new(texture.clone()));
        }

        // Load image
        let img = image::open(path)
            .with_context(|| format!("Failed to load texture: {:?}", path))?;

        let rgba = img.to_rgba8();
        let (width, height) = rgba.dimensions();

        let texture = Texture {
            width,
            height,
            format: TextureFormat::R8G8B8A8Unorm,
            data: rgba.into_raw(),
        };

        let texture_arc = Arc::new(texture);
        self.textures.write().insert(path_str, texture_arc.clone().as_ref().clone());

        Ok(texture_arc)
    }

    pub fn load_mesh(&self, path: &Path) -> Result<Arc<Mesh>> {
        let path_str = path.to_string_lossy().to_string();

        // Check cache first
        if let Some(mesh) = self.meshes.read().get(&path_str) {
            return Ok(Arc::new(mesh.clone()));
        }

        // Load based on extension
        let extension = path.extension()
            .and_then(|e| e.to_str())
            .unwrap_or("");

        let mesh = match extension.to_lowercase().as_str() {
            "gltf" | "glb" => self.load_gltf_mesh(path)?,
            "obj" => self.load_obj_mesh(path)?,
            _ => anyhow::bail!("Unsupported mesh format: {}", extension),
        };

        let mesh_arc = Arc::new(mesh);
        self.meshes.write().insert(path_str, mesh_arc.clone().as_ref().clone());

        Ok(mesh_arc)
    }

    fn load_gltf_mesh(&self, path: &Path) -> Result<Mesh> {
        let (gltf, buffers, _) = gltf::import(path)?;
        let mut vertices = Vec::new();
        let mut indices = Vec::new();
        let mut submeshes = Vec::new();

        for mesh in gltf.meshes() {
            for primitive in mesh.primitives() {
                let reader = primitive.reader(|buffer| Some(&buffers[buffer.index()]));

                let index_start = indices.len() as u32;

                // Read positions
                let positions: Vec<[f32; 3]> = reader.read_positions()
                    .map(|iter| iter.collect())
                    .unwrap_or_default();

                // Read normals
                let normals: Vec<[f32; 3]> = reader.read_normals()
                    .map(|iter| iter.collect())
                    .unwrap_or_else(|| vec![[0.0, 1.0, 0.0]; positions.len()]);

                // Read texcoords
                let texcoords: Vec<[f32; 2]> = reader.read_tex_coords(0)
                    .map(|iter| iter.into_f32().collect())
                    .unwrap_or_else(|| vec![[0.0, 0.0]; positions.len()]);

                // Read colors
                let colors: Vec<[f32; 4]> = reader.read_colors(0)
                    .map(|iter| iter.into_rgba_f32().collect())
                    .unwrap_or_else(|| vec![[1.0, 1.0, 1.0, 1.0]; positions.len()]);

                // Build vertices
                for i in 0..positions.len() {
                    vertices.push(Vertex {
                        position: positions[i],
                        normal: normals.get(i).copied().unwrap_or([0.0, 1.0, 0.0]),
                        texcoord: texcoords.get(i).copied().unwrap_or([0.0, 0.0]),
                        color: colors.get(i).copied().unwrap_or([1.0, 1.0, 1.0, 1.0]),
                    });
                }

                // Read indices
                if let Some(iter) = reader.read_indices() {
                    match iter {
                        gltf::accessor::Indices::U8(iter) => {
                            indices.extend(iter.map(|i| i as u32));
                        }
                        gltf::accessor::Indices::U16(iter) => {
                            indices.extend(iter.map(|i| i as u32));
                        }
                        gltf::accessor::Indices::U32(iter) => {
                            indices.extend(iter);
                        }
                    }
                } else {
                    // Generate indices if not present
                    let base = vertices.len() - positions.len();
                    for i in 0..positions.len() {
                        indices.push((base + i) as u32);
                    }
                }

                let index_count = (indices.len() - index_start as usize) as u32;
                submeshes.push(Submesh {
                    index_start,
                    index_count,
                    material_id: primitive.material().name().map(String::from),
                });
            }
        }

        Ok(Mesh {
            vertices,
            indices,
            submeshes,
        })
    }

    fn load_obj_mesh(&self, path: &Path) -> Result<Mesh> {
        // Simple OBJ loader - in practice, use a proper library like `obj-rs`
        let data = std::fs::read_to_string(path)?;
        let mut vertices = Vec::new();
        let mut indices = Vec::new();
        let mut positions = Vec::new();
        let mut normals = Vec::new();
        let mut texcoords = Vec::new();

        for line in data.lines() {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.is_empty() { continue; }

            match parts[0] {
                "v" if parts.len() >= 4 => {
                    positions.push([
                        parts[1].parse()?,
                        parts[2].parse()?,
                        parts[3].parse()?,
                    ]);
                }
                "vn" if parts.len() >= 4 => {
                    normals.push([
                        parts[1].parse()?,
                        parts[2].parse()?,
                        parts[3].parse()?,
                    ]);
                }
                "vt" if parts.len() >= 3 => {
                    texcoords.push([
                        parts[1].parse()?,
                        parts[2].parse()?,
                    ]);
                }
                "f" => {
                    // Parse face indices (supports v/vt/vn format)
                    let base = vertices.len() as u32;
                    for part in &parts[1..] {
                        let indices_str: Vec<&str> = part.split('/').collect();
                        let v_idx = indices_str[0].parse::<u32>()? - 1;
                        let vt_idx = indices_str.get(1).and_then(|s| s.parse().ok()).unwrap_or(0) - 1;
                        let vn_idx = indices_str.get(2).and_then(|s| s.parse().ok()).unwrap_or(0) - 1;

                        vertices.push(Vertex {
                            position: *positions.get(v_idx as usize).unwrap_or(&[0.0, 0.0, 0.0]),
                            normal: *normals.get(vn_idx as usize).unwrap_or(&[0.0, 1.0, 0.0]),
                            texcoord: *texcoords.get(vt_idx as usize).unwrap_or(&[0.0, 0.0]),
                            color: [1.0, 1.0, 1.0, 1.0],
                        });
                    }
                    // Triangulate face
                    let count = parts.len() - 1;
                    for i in 1..count - 1 {
                        indices.push(base);
                        indices.push(base + i as u32);
                        indices.push(base + i as u32 + 1);
                    }
                }
                _ => {}
            }
        }

        let index_count = indices.len() as u32;
        Ok(Mesh {
            vertices,
            indices,
            submeshes: vec![Submesh {
                index_start: 0,
                index_count,
                material_id: None,
            }],
        })
    }

    pub fn get_texture(&self, name: &str) -> Option<Arc<Texture>> {
        self.textures.read().get(name).cloned().map(Arc::new)
    }

    pub fn get_mesh(&self, name: &str) -> Option<Arc<Mesh>> {
        self.meshes.read().get(name).cloned().map(Arc::new)
    }
}

impl Default for AssetManager {
    fn default() -> Self {
        Self::new()
    }
}
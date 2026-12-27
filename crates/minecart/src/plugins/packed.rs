//! Meshes put away small, without losing anything: what waits in memory until it is drawn.
//!
//! Everything here is flat-shaded: a drawn mesh says every corner of every face by itself, with
//! the face's normal and colour three times, 120 bytes a face. Put away, a corner that faces
//! share is there once and a face has one normal and one colour: some 40 bytes a face for the
//! rock, whose corners are shared by six faces each.

use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{PrimitiveTopology, VertexAttributeValues};
use bevy::prelude::*;

/// Corners by their bits; a hasher that is quick with three small numbers.
#[derive(Default)]
struct Mix(u64);

impl Hasher for Mix {
    fn finish(&self) -> u64 {
        self.0 ^ (self.0 >> 29)
    }
    fn write(&mut self, bytes: &[u8]) {
        for b in bytes {
            self.write_u32(u32::from(*b));
        }
    }
    fn write_u32(&mut self, v: u32) {
        self.0 = (self.0.rotate_left(5) ^ u64::from(v)).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    }
}

/// Which corner each corner of each face is.
#[derive(Clone)]
enum Which {
    Few(Vec<u16>),
    Many(Vec<u32>),
}

impl Default for Which {
    fn default() -> Self {
        Self::Few(Vec::new())
    }
}

/// The corners of faces, three each, every spot once.
#[derive(Clone, Default)]
pub struct Corners {
    spots: Vec<[f32; 3]>,
    which: Which,
}

impl Corners {
    pub fn of(all: &[[f32; 3]]) -> Self {
        let mut known: HashMap<(u32, u32, u32), u32, BuildHasherDefault<Mix>> = HashMap::default();
        let mut spots = Vec::new();
        let which: Vec<u32> = (all.iter())
            .map(|p| {
                let key = (p[0].to_bits(), p[1].to_bits(), p[2].to_bits());
                *known.entry(key).or_insert_with(|| {
                    spots.push(*p);
                    spots.len() as u32 - 1
                })
            })
            .collect();
        spots.shrink_to_fit();
        let which = match spots.len() <= 1 << 16 {
            true => Which::Few(which.iter().map(|&i| i as u16).collect()),
            false => Which::Many(which),
        };
        Self { spots, which }
    }

    pub fn all(&self) -> Vec<[f32; 3]> {
        match &self.which {
            Which::Few(w) => w.iter().map(|&i| self.spots[i as usize]).collect(),
            Which::Many(w) => w.iter().map(|&i| self.spots[i as usize]).collect(),
        }
    }

    /// What it holds in memory, bytes.
    #[cfg(test)]
    pub fn weighs(&self) -> usize {
        let which = match &self.which {
            Which::Few(w) => 2 * w.len(),
            Which::Many(w) => 4 * w.len(),
        };
        12 * self.spots.len() + which
    }
}

/// A flat-shaded mesh put away; by default none.
#[derive(Clone, Default)]
pub struct Packed {
    corners: Corners,
    /// Each face's normal and colour.
    faces: Vec<([f32; 3], [f32; 4])>,
    /// The mesh as it was, if it is no such mesh. (None of ours is.)
    other: Option<Box<Mesh>>,
}

impl Packed {
    pub fn of(mesh: &Mesh) -> Self {
        Self::flat(mesh).unwrap_or_else(|| Self {
            other: Some(Box::new(mesh.clone())),
            ..default()
        })
    }

    /// Of a mesh that is nothing but faces with a normal and a colour each.
    fn flat(mesh: &Mesh) -> Option<Self> {
        let ours = mesh.primitive_topology() == PrimitiveTopology::TriangleList
            && mesh.indices().is_none()
            && mesh.asset_usage == RenderAssetUsages::RENDER_WORLD
            && mesh.attributes().count() == 3;
        if !ours {
            return None;
        }
        let spots = mesh.attribute(Mesh::ATTRIBUTE_POSITION)?.as_float3()?;
        let normals = mesh.attribute(Mesh::ATTRIBUTE_NORMAL)?.as_float3()?;
        let VertexAttributeValues::Float32x4(colors) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)?
        else {
            return None;
        };
        let faces = normals.chunks(3).zip(colors.chunks(3)).map(|(n, c)| {
            let same = n.iter().all(|x| x == &n[0]) && c.iter().all(|x| x == &c[0]);
            (same && n.len() == 3 && c.len() == 3).then_some((n[0], c[0]))
        });
        Some(Self {
            faces: faces.collect::<Option<_>>()?,
            corners: Corners::of(spots),
            other: None,
        })
    }

    /// The mesh as it was.
    pub fn mesh(&self) -> Mesh {
        if let Some(mesh) = &self.other {
            return (**mesh).clone();
        }
        let normals: Vec<[f32; 3]> = self.faces.iter().flat_map(|f| [f.0; 3]).collect();
        let colors: Vec<[f32; 4]> = self.faces.iter().flat_map(|f| [f.1; 3]).collect();
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.corners.all())
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    }

    /// Its triangles.
    pub fn faces(&self) -> u32 {
        match &self.other {
            Some(mesh) => super::place::triangles(mesh),
            None => self.faces.len() as u32,
        }
    }

    /// What it holds in memory, bytes.
    #[cfg(test)]
    pub fn weighs(&self) -> usize {
        assert!(self.other.is_none(), "a mesh that is not flat");
        self.corners.weighs() + 28 * self.faces.len()
    }
}

#[cfg(test)]
mod tests {
    use super::super::meshes::FlatMesh;
    use super::*;

    /// Bit for bit what was put away comes out again.
    #[test]
    fn a_mesh_comes_out_as_it_went_in() {
        let mut m = FlatMesh::new();
        for i in 0..9000 {
            let at = Vec3::new(
                (i % 97) as f32 * 0.37,
                (i / 97) as f32 * -0.41,
                0.1 * i as f32,
            );
            let (x, y, z) = (Vec3::X * 0.3, Vec3::Y * 0.2, Vec3::Z * 0.7);
            m.obb(at, x, y, z, Color::srgb(0.1, i as f32 / 9000.0, 0.3));
        }
        // (More corners than a small number can say, and fewer.)
        let mut few = FlatMesh::new();
        few.obb(Vec3::ONE, Vec3::X, Vec3::Y, Vec3::Z, Color::WHITE);
        for (m, most) in [
            (m.build(), 60),
            (few.build(), 60),
            (FlatMesh::new().build(), 0),
        ] {
            let put = Packed::of(&m);
            let out = put.mesh();
            for a in [
                Mesh::ATTRIBUTE_POSITION,
                Mesh::ATTRIBUTE_NORMAL,
                Mesh::ATTRIBUTE_COLOR,
            ] {
                assert_eq!(m.attribute(a.id), out.attribute(a.id), "{}", a.name);
            }
            assert_eq!(out.asset_usage, m.asset_usage);
            assert_eq!(put.faces() as usize * 3, m.count_vertices());
            assert!(put.weighs() <= most * put.faces() as usize);
        }
    }
}

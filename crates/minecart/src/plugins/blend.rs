//! How one size of a thing gives way to the next without a flicker: the material of rails and
//! timber, drawn finer near by and coarser far off (`VisibilityRange`; rock never changes).
//! `blend.wesl` shares out the samples of each pixel between the two sizes, `blend_shadow.wesl`
//! keeps them from throwing shadows on each other meanwhile.

use bevy::asset::embedded_asset;
use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{
    ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline,
};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError,
};
use bevy::shader::{ShaderDefVal, ShaderRef};

/// The game's own materials, blended. Only for things that have a `VisibilityRange`.
pub type Blended = ExtendedMaterial<StandardMaterial, Blend>;

pub fn blended(base: StandardMaterial) -> Blended {
    Blended {
        base,
        extension: Blend {},
    }
}

#[derive(Asset, AsBindGroup, Reflect, Clone, Debug, Default)]
pub struct Blend {}

impl MaterialExtension for Blend {
    fn fragment_shader() -> ShaderRef {
        "embedded://minecart/plugins/blend.wesl".into()
    }

    fn prepass_vertex_shader() -> ShaderRef {
        "embedded://minecart/plugins/blend_shadow.wesl".into()
    }

    fn specialize(
        _: &MaterialExtensionPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        key: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let samples = ShaderDefVal::UInt("SAMPLES".into(), key.mesh_key.msaa_samples());
        if let Some(fragment) = &mut descriptor.fragment {
            fragment.shader_defs.push(samples);
        }
        // The engine does not tell the shadow pass which things are changing size.
        let fades = ShaderDefVal::from("VISIBILITY_RANGE_DITHER");
        if !descriptor.vertex.shader_defs.contains(&fades) {
            descriptor.vertex.shader_defs.push(fades);
        }
        Ok(())
    }
}

pub struct BlendPlugin;

impl Plugin for BlendPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "blend.wesl");
        embedded_asset!(app, "blend_shadow.wesl");
        app.add_plugins(MaterialPlugin::<Blended>::default());
    }
}

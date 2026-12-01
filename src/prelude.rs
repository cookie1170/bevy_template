//! common imports for this project, such as preludes from dependencies
#![allow(unused_imports)]

pub type Gizmos<'w, 's, T = crate::dev_tools::DebugGizmos> = bevy::prelude::Gizmos<'w, 's, T>;

pub use avian2d::prelude::*;
pub use bevy::{
    app::PluginGroupBuilder,
    core_pipeline::prepass::DepthPrepass,
    ecs::{
        lifecycle::HookContext,
        query::{QueryData, QueryFilter},
        system::SystemParam,
        world::DeferredWorld,
    },
    image::{ImageFilterMode, ImageSamplerDescriptor},
    input::common_conditions::*,
    log,
    post_process::bloom::Bloom,
    prelude::*,
    render::render_resource::*,
    shader::ShaderRef,
    tasks::{AsyncComputeTaskPool, ComputeTaskPool, IoTaskPool, block_on},
    time::Stopwatch,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};
pub use std::{collections::HashMap, marker::PhantomData, time::Duration};
pub use tiny_bail::prelude::*;

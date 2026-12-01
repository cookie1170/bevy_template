//! includes some development tools:
//! - toggles for gizmos via F1
//! - toggle for the world inspector via `

#[cfg(feature = "dev")]
#[derive(Resource, Reflect, PartialEq, Debug, Clone)]
#[reflect(Resource)]
pub struct InspectorEnabled(pub bool);

#[derive(Resource, Reflect, PartialEq, Debug, Default, Clone)]
#[reflect(Resource)]
pub struct GizmosEnabled(pub bool);

#[derive(GizmoConfigGroup, Reflect, PartialEq, Debug, Default, Clone)]
pub struct DebugGizmos;

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<InspectorEnabled>();
    app.init_resource::<GizmosEnabled>();

    app.insert_gizmo_config(
        PhysicsGizmos::default(),
        GizmoConfig {
            enabled: false,
            ..default()
        },
    );
    app.insert_gizmo_config(
        DebugGizmos::default(),
        GizmoConfig {
            enabled: false,
            ..default()
        },
    );

    #[cfg(feature = "dev")]
    {
        app.add_plugins(PhysicsDebugPlugin);

        app.add_systems(
            Update,
            (|mut enabled: ResMut<GizmosEnabled>| enabled.0.toggle())
                .run_if(input_just_pressed(KeyCode::F1)),
        );
        app.add_systems(
            Update,
            (|enabled: Res<GizmosEnabled>, mut config_store: ResMut<GizmoConfigStore>| {
                let (config, _) = r!(config_store.get_config_mut::<PhysicsGizmos>());
                config.enabled = enabled.0;
                let (config, _) = r!(config_store.get_config_mut::<DebugGizmos>());
                config.enabled = enabled.0;
            })
            .run_if(resource_changed::<GizmosEnabled>),
        );
    }

    #[cfg(feature = "dev")]
    {
        app.add_systems(
            Update,
            (|mut enabled: ResMut<InspectorEnabled>| enabled.0.toggle())
                .run_if(input_just_pressed(KeyCode::Backquote)),
        );

        app.add_plugins((
            bevy_inspector_egui::bevy_egui::EguiPlugin::default(),
            bevy_inspector_egui::quick::WorldInspectorPlugin::new()
                .run_if(|enabled: Res<InspectorEnabled>| enabled.0),
        ));

        // workaround for <https://github.com/jakobhellermann/bevy-inspector-egui/issues/286>
        app.insert_resource(bevy_inspector_egui::bevy_egui::EguiGlobalSettings {
            auto_create_primary_context: false,
            ..default()
        })
        .add_observer(|ev: On<Add<Camera>>, mut cmd: Commands| {
            cmd.entity(ev.entity)
                .insert(bevy_inspector_egui::bevy_egui::PrimaryEguiContext);
        });
    }
}

use crate::prelude::*;

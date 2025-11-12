use bevy::diagnostic::DiagnosticsStore;
use bevy::diagnostic::FrameTimeDiagnosticsPlugin;

pub fn setup_fps_counter(mut commands: Commands, assets: Res<AssetServer>) {
    info!("Setup fps counter started");
    // Text with multiple sections
    commands
        .spawn((
            // Create a Text with multiple child spans.
            Text::new("FPS: "),
            TextFont {
                // This font is loaded and will be used instead of the default font.
                font: assets.load("fira_mono.ttf"),
                font_size: 25.0,
                ..default()
            },
            TextColor(Color::BLACK),
        ))
        .with_child((
            TextSpan::default(),
            (
                TextFont {
                    font_size: 25.0,
                    font: assets.load("fira_mono.ttf"),
                    // If no font is specified, the default font (a minimal subset of FiraMono) will be used.
                    ..default()
                },
                TextColor(Color::BLACK),
            ),
            FpsText,
        ));
}

pub fn fps_text_update_system(
    diagnostics: Res<DiagnosticsStore>,
    mut query: Query<&mut TextSpan, With<FpsText>>,
) {
    for mut span in &mut query {
        if let Some(fps) = diagnostics.get(&FrameTimeDiagnosticsPlugin::FPS)
            && let Some(value) = fps.smoothed()
        {
            // Update the value of the second section
            **span = format!("{value:.2}");
        }
    }
}

// /// Toggle the FPS counter when pressing F12 fn fps_counter_showhide(
//     mut q: Query<&mut Visibility, With<FpsRoot>>,
//     kbd: Res<ButtonInput<KeyCode>>,
// ) {
//     if kbd.just_pressed(KeyCode::F12) {
//         let mut vis = q.single_mut();
//         *vis = match *vis {
//             Visibility::Hidden => Visibility::Visible,
//             _ => Visibility::Hidden,
//         };
//     }
// }

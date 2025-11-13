use bevy::prelude::*;

pub fn spawn_crosshair(mut commands: Commands) {
    // Constants
    const LINE_THICKNESS: f32 = 2.0;
    const LINE_LENGTH: f32 = 10.0;
    const GAP: f32 = 7.0; // Hole size in the middle

    let color = BackgroundColor(Color::WHITE);

    // Vertical top line
    commands.spawn((
        Node {
            width: Val::Px(LINE_THICKNESS),
            height: Val::Px(LINE_LENGTH),
            position_type: PositionType::Absolute,
            left: Val::Percent(50.0),
            top: Val::Percent(50.0),
            margin: UiRect {
                left: Val::Px(-LINE_THICKNESS / 2.0),
                top: Val::Px(-(LINE_LENGTH + GAP / 2.0)),
                ..default()
            },
            ..default()
        },
        color,
    ));

    // Vertical bottom line
    commands.spawn((
        Node {
            width: Val::Px(LINE_THICKNESS),
            height: Val::Px(LINE_LENGTH),
            position_type: PositionType::Absolute,
            left: Val::Percent(50.0),
            top: Val::Percent(50.0),
            margin: UiRect {
                left: Val::Px(-LINE_THICKNESS / 2.0),
                top: Val::Px(GAP / 2.0),
                ..default()
            },
            ..default()
        },
        color,
    ));

    // Horizontal left line
    commands.spawn((
        Node {
            width: Val::Px(LINE_LENGTH),
            height: Val::Px(LINE_THICKNESS),
            position_type: PositionType::Absolute,
            left: Val::Percent(50.0),
            top: Val::Percent(50.0),
            margin: UiRect {
                left: Val::Px(-(LINE_LENGTH + GAP / 2.0)),
                top: Val::Px(-LINE_THICKNESS / 2.0),
                ..default()
            },
            ..default()
        },
        color,
    ));

    // Horizontal right line
    commands.spawn((
        Node {
            width: Val::Px(LINE_LENGTH),
            height: Val::Px(LINE_THICKNESS),
            position_type: PositionType::Absolute,
            left: Val::Percent(50.0),
            top: Val::Percent(50.0),
            margin: UiRect {
                left: Val::Px(GAP / 2.0),
                top: Val::Px(-LINE_THICKNESS / 2.0),
                ..default()
            },
            ..default()
        },
        color,
    ));
}

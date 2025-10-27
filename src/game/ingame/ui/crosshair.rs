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
    // let color = BackgroundColor(Color::WHITE);
    //
    // // Parent node at screen center
    // let parent = commands
    //     .spawn((
    //         Node {
    //             width: Val::Px(0.0),
    //             height: Val::Px(0.0),
    //             position_type: PositionType::Absolute,
    //             left: Val::Percent(50.0),
    //             top: Val::Percent(50.0),
    //             ..default()
    //         },
    //         UiTransform::default(),
    //         BackgroundColor(Color::NONE), // Transparent center
    //     ))
    //     .id();
    //
    // // Spawn each line as a child of the parent
    // commands.entity(parent).with_children(|parent| {
    //     // Top vertical line
    //     parent.spawn((
    //         Node {
    //             width: Val::Px(LINE_THICKNESS),
    //             height: Val::Px(LINE_LENGTH),
    //             position_type: PositionType::Relative,
    //             left: Val::Px(-LINE_THICKNESS / 2.0),
    //             top: Val::Px(-(LINE_LENGTH + GAP) / 2.0),
    //             ..default()
    //         },
    //         UiTransform::default(),
    //         color,
    //     ));
    //
    //     // Bottom vertical line
    //     parent.spawn((
    //         Node {
    //             width: Val::Px(LINE_THICKNESS),
    //             height: Val::Px(LINE_LENGTH),
    //             position_type: PositionType::Relative,
    //             left: Val::Px(-LINE_THICKNESS / 2.0),
    //             top: Val::Px(GAP / 2.0),
    //             ..default()
    //         },
    //         UiTransform::default(),
    //         color,
    //     ));
    //
    //     // Left horizontal line
    //     parent.spawn((
    //         Node {
    //             width: Val::Px(LINE_LENGTH),
    //             height: Val::Px(LINE_THICKNESS),
    //             position_type: PositionType::Relative,
    //             left: Val::Px(-(LINE_LENGTH + GAP) / 2.0),
    //             top: Val::Px(-LINE_THICKNESS / 2.0),
    //             ..default()
    //         },
    //         UiTransform::default(),
    //         color,
    //     ));
    //
    //     // Right horizontal line
    //     parent.spawn((
    //         Node {
    //             width: Val::Px(LINE_LENGTH),
    //             height: Val::Px(LINE_THICKNESS),
    //             position_type: PositionType::Relative,
    //             left: Val::Px(GAP / 2.0),
    //             top: Val::Px(-LINE_THICKNESS / 2.0),
    //             ..default()
    //         },
    //         UiTransform::default(),
    //         color,
    //     ));
    // });
    // commands
    //     .spawn(Node {
    //         width: Val::Percent(100.),
    //         height: Val::Percent(100.),
    //         ..default()
    //     })
    //     .with_children(|parent| {
    //         parent.spawn(ImageNode {
    //             image: UiImage::solid_color(Color::srgb(0., 1., 0.)),
    //             width: Val::Px(crosshair_size),
    //             height: Val::Px(crosshair_size),
    //             left: Val::Px(window.width() / 2. - (crosshair_size / 2.)),
    //             top: Val::Px(window.height() / 2. - (crosshair_size / 2.)),
    //             ..default()
    //         });
    //     });
}

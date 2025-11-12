use bevy::prelude::*;
/// Marker to find the container entity so we can show/hide the FPS counter
#[derive(Component)]
pub struct FpsRoot;

/// Marker to find the text entity so we can update it
#[derive(Component)]
pub struct FpsText;

// Marker struct to help identify the color-changing Text component
#[derive(Component)]
pub struct AnimatedText;

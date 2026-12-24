use crate::logic::Descent;
use bevy::prelude::*;

#[derive(Component, Clone, Copy)]
pub(super) enum Meter {
    Time,
    Depth,
}

pub(super) fn spawn(mut commands: Commands, mut fonts: ResMut<Assets<Font>>) {
    let font = fonts.add(Font::try_from_bytes(include_bytes!("../font.ttf").to_vec()).unwrap());
    controls(&mut commands, font.clone());
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(22.),
                left: Val::Px(22.),
                column_gap: Val::Px(21.),
                padding: UiRect::axes(Val::Px(18.), Val::Px(12.)),
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.026, 0.07, 0.095, 0.91)),
            BorderRadius::all(Val::Px(12.)),
        ))
        .with_children(|panel| {
            for (meter, label) in [(Meter::Time, "ВРЕМЯ"), (Meter::Depth, "ГЛУБИНА")] {
                if matches!(meter, Meter::Depth) {
                    panel.spawn((
                        Node {
                            width: Val::Px(1.),
                            height: Val::Px(36.),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(1., 1., 1., 0.22)),
                    ));
                }
                panel
                    .spawn(Node {
                        flex_direction: FlexDirection::Column,
                        min_width: Val::Px(94.),
                        ..default()
                    })
                    .with_children(|column| {
                        column.spawn((
                            Text::new(label),
                            TextFont {
                                font: font.clone(),
                                font_size: 13.,
                                ..default()
                            },
                            TextColor(Color::srgb_u8(253, 192, 109)),
                        ));
                        column.spawn((
                            meter,
                            Text::default(),
                            TextFont {
                                font: font.clone(),
                                font_size: 24.,
                                ..default()
                            },
                            TextColor(Color::srgb_u8(255, 249, 230)),
                        ));
                    });
            }
        });
}

pub(super) fn update(ride: Res<Descent>, mut labels: Query<(&Meter, &mut Text)>) {
    let time = ride.seconds();
    for (meter, mut text) in &mut labels {
        let label = match meter {
            Meter::Time => format!("{:02}:{:02}:{:02}", time / 3600, time / 60 % 60, time % 60),
            Meter::Depth => format!("{:.1} м", ride.depth()).replace('.', ","),
        };
        if text.0 != label {
            text.0 = label;
        }
    }
}

#[derive(Component, Clone, Copy)]
pub enum Action {
    Go,
    Back,
    Ask,
    Turn,
}

#[derive(Component)]
pub(super) struct Notice;

fn controls(commands: &mut Commands, font: Handle<Font>) {
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.),
            right: Val::Px(0.),
            bottom: Val::Px(20.),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: Val::Px(10.),
            ..default()
        })
        .with_children(|column| {
            column.spawn((
                Notice,
                Text::default(),
                TextFont {
                    font: font.clone(),
                    font_size: 18.,
                    ..default()
                },
                TextColor(Color::WHITE),
                BackgroundColor(DARK),
                BorderRadius::all(Val::Px(7.)),
                Visibility::Hidden,
            ));
            column
                .spawn(Node {
                    flex_wrap: FlexWrap::Wrap,
                    justify_content: JustifyContent::Center,
                    max_width: Val::Percent(98.),
                    row_gap: Val::Px(6.),
                    column_gap: Val::Px(6.),
                    ..default()
                })
                .with_children(|row| {
                    for (action, key, label) in [
                        (Action::Go, "W", "Вперёд"),
                        (Action::Back, "S", "Назад"),
                        (Action::Ask, "E", "Попросить уступить"),
                        (Action::Turn, "Q", "Обернуться"),
                    ] {
                        let primary = matches!(action, Action::Ask);
                        row.spawn((
                            Button,
                            action,
                            Node {
                                align_items: AlignItems::Center,
                                padding: UiRect::axes(Val::Px(12.), Val::Px(10.)),
                                column_gap: Val::Px(8.),
                                ..default()
                            },
                            BackgroundColor(if primary { GOLD } else { DARK }),
                            BorderRadius::all(Val::Px(10.)),
                        ))
                        .with_children(|button| {
                            button.spawn((
                                Text::new(key),
                                TextFont {
                                    font: font.clone(),
                                    font_size: 15.,
                                    ..default()
                                },
                                TextColor(if primary {
                                    Color::srgb_u8(116, 66, 21)
                                } else {
                                    GOLD
                                }),
                            ));
                            button.spawn((
                                Text::new(label),
                                TextFont {
                                    font: font.clone(),
                                    font_size: 18.,
                                    ..default()
                                },
                                TextColor(if primary {
                                    Color::srgb_u8(18, 30, 38)
                                } else {
                                    Color::WHITE
                                }),
                            ));
                        });
                    }
                });
        });
}

const DARK: Color = Color::srgba(0.026, 0.07, 0.095, 0.93);
const GOLD: Color = Color::srgb_u8(255, 195, 99);

pub(super) fn feedback(
    ride: Res<Descent>,
    mut notice: Single<(&mut Text, &mut Visibility), With<Notice>>,
    mut buttons: Query<(&Action, &Interaction, &mut BackgroundColor), Changed<Interaction>>,
) {
    let message = ride.message();
    if message.is_empty() {
        *notice.1 = Visibility::Hidden;
    } else {
        *notice.1 = Visibility::Inherited;
        if notice.0.0.trim() != message {
            notice.0.0 = format!("  {message}  ");
        }
    }
    for (action, interaction, mut color) in &mut buttons {
        color.0 = match (action, interaction) {
            (Action::Ask, Interaction::Pressed) => Color::srgb_u8(229, 155, 64),
            (Action::Ask, Interaction::Hovered) => Color::srgb_u8(255, 217, 141),
            (Action::Ask, _) => GOLD,
            (_, Interaction::Pressed) => Color::srgb_u8(33, 103, 109),
            (_, Interaction::Hovered) => Color::srgb_u8(44, 72, 86),
            _ => DARK,
        };
    }
}

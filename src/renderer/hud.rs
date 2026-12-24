use crate::logic::{Game, Panel};
use bevy::prelude::*;
#[derive(Component, PartialEq, Clone, Copy)]
pub(super) enum OverlayPart {
    Badge,
    ClockFace,
    Title,
    Sub,
    Start,
    Hint,
    Line,
    Phone,
}

impl OverlayPart {
    fn font_size(self) -> f32 {
        use OverlayPart::*;
        match self {
            Title => 75.,
            Sub => 24.,
            Start => 23.,
            Line | Phone => 21.,
            Hint => 17.,
            _ => 19.,
        }
    }
}

pub(super) fn spawn(mut commands: Commands, mut fonts: ResMut<Assets<Font>>) {
    let font = fonts.add(Font::try_from_bytes(include_bytes!("../font.ttf").to_vec()).unwrap());
    use OverlayPart::*;
    for (part, top_percent, caption) in [
        (Badge, 5., "7    ВЫХИНО   /   В ЦЕНТР"),
        (ClockFace, 5., ""),
        (Title, 52., "ВЫХИНО"),
        (Sub, 65., "Симулятор ожидания метро"),
        (Start, 75., ""),
        (Hint, 92., ""),
        (Line, 78., ""),
        (Phone, 17., ""),
    ] {
        let background = match part {
            Badge => Color::srgb_u8(132, 53, 169),
            Start => Color::srgb_u8(255, 195, 69),
            Title | Sub => Color::srgba(0.028, 0.047, 0.094, 0.88),
            _ => Color::srgba(0.028, 0.047, 0.094, 0.93),
        };
        let mut node = Node {
            position_type: PositionType::Absolute,
            top: Val::Percent(top_percent),
            max_width: Val::Percent(92.),
            padding: UiRect::axes(Val::Px(14.), Val::Px(if part == Start { 12. } else { 5. })),
            ..default()
        };
        if matches!(part, ClockFace | Phone) {
            node.right = Val::Percent(4.)
        } else {
            node.left = Val::Percent(4.)
        }
        commands
            .spawn((
                node,
                BackgroundColor(background),
                BorderRadius::all(Val::Px(5.)),
            ))
            .with_child((
                part,
                Text::new(caption),
                TextFont {
                    font: font.clone(),
                    font_size: part.font_size(),
                    ..default()
                },
                TextColor(if part == Start {
                    Color::srgb_u8(21, 24, 39)
                } else {
                    Color::WHITE
                }),
            ));
    }
}

fn clock(seconds: u32) -> String {
    format!(
        "{:02}:{:02}:{:02}",
        seconds / 3600,
        seconds / 60 % 60,
        seconds % 60
    )
}
pub(super) fn update(
    game: Res<Game>,
    window: Single<&Window>,
    mut panels: Query<&mut Visibility>,
    mut labels: Query<(&OverlayPart, &mut Text, &ChildOf, &mut TextFont)>,
) {
    let seconds = game.seconds();
    let now = clock(game.time_of_day());
    let scale = (window.height() / 800.)
        .min(window.width() / 950.)
        .clamp(0.65, 1.35);

    let message = game.message();
    let phone = game.panel() == Some(Panel::Phone);
    let awards = game.panel() == Some(Panel::Awards);
    use OverlayPart::*;
    for (part, mut text, parent, mut font) in &mut labels {
        let mut visibility = panels
            .get_mut(parent.parent())
            .expect("HUD label must have a panel");
        let show = match part {
            Badge | ClockFace => true,
            Title | Sub | Start => !game.active() && !awards,
            Hint => true,
            Line => game.active() && !phone && !awards && !message.is_empty(),
            Phone => phone || awards,
        };
        let vis = if show {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *visibility != vis {
            *visibility = vis;
        }
        if !show {
            continue;
        }
        let size = part.font_size() * scale;
        if font.font_size != size {
            font.font_size = size;
        }
        let label = match part {
            ClockFace => format!("{}     −14 °C", now),
            Start => {
                if seconds > 0 {
                    format!("Продолжить ожидание   ·   {}", clock(seconds))
                } else {
                    "Начать ожидание    »".into()
                }
            }
            Hint if awards => "H   Закрыть достижения".into(),
            Hint if phone => "E   Убрать телефон".into(),
            Hint if !game.active() => {
                "Enter   Играть       H   Достижения       R   Сбросить время".into()
            }
            Hint => format!(
                "{}    /    WASD   Шаг     Мышь + ЛКМ   Обзор     F   Вдаль     E   Телефон     H   Награды     Esc   Меню",
                clock(seconds)
            ),
            Line => message.into(),
            Phone if awards => {
                let mut summary = String::from("ДОСТИЖЕНИЯ\n");

                for (threshold, title, earned) in game.achievements() {
                    summary += &format!(
                        "\n{}   {}    ·    {} с",
                        if earned { "+" } else { "−" },
                        title,
                        threshold
                    );
                }
                summary + "\n−   Уехать    ·    никогда\n"
            }
            Phone => format!(
                "{}       ПН      87%\n\nТРАНСПОРТ\nВыхино  »  Рязанский проспект\nБлижайший поезд          1 мин\n\nРАБОЧИЙ ЧАТ\n{}\n\nЖду  {}\nНа платформе  {} чел.\nЛичное пространство  {} см²\n",
                now,
                game.chat(),
                clock(seconds),
                game.population(),
                game.space()
            ),
            _ => continue,
        };
        if text.0 != label {
            text.0 = label;
        }
    }
}

#[test]
fn formats_hours_minutes_and_seconds() {
    assert_eq!(clock(3601), "01:00:01");
}
